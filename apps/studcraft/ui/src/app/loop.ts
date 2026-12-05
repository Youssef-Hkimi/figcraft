// The canvas's refresh loop: input collected between screen refreshes goes to the engine in one
// tick; the reply (changed pixels + what to draw on top) goes to whoever draws. It also keeps the
// numbers the meter shows. Engine work happens only in the engine (bridge.ts).

import type { Engine, Input, Tick } from "@/bridge"

/** Rolling numbers for the meter, over the last second. */
export interface Stats {
  /** Canvas pictures drawn per second. */
  fps: number
  /** Ticks sent per second. */
  ticks: number
  /** Pointer event to the frame showing it, while dragging (ms): average and worst. */
  dragMs: number
  dragMaxMs: number
  /** Engine time per tick (ms, average). */
  engineMs: number
  /** Send to reply, per tick (ms, average). */
  roundMs: number
  /** An edit (a typed corner radius) to the frame showing it (ms, last one). */
  editMs: number
  /** Pixels sent per second (MB). */
  mbps: number
}

interface Sample {
  at: number
  drew: boolean
  engineMs: number
  roundMs: number
  drag?: number
  bytes: number
}

/** How often an idle canvas still asks for changes made elsewhere (an agent over MCP). */
const IDLE_MS = 150

/** A view change the picture doesn't show yet: a point p goes to s·p + (x, y), in canvas pixels. */
interface Move {
  s: number
  x: number
  y: number
}
const STILL: Move = { s: 1, x: 0, y: 0 }
/** `a`, then `b`. */
const then = (a: Move, b: Move): Move => ({ s: a.s * b.s, x: b.s * a.x + b.x, y: b.s * a.y + b.y })

export class Loop {
  engine: Engine | null = null
  /** Called with every reply, in the order they started listening (the canvas draws first). */
  private listeners = new Set<(t: Tick) => void>()
  /** Pans and zooms not drawn yet: queued, and sent in the tick on its way. The picture and what
   * is drawn on it move by them at once (a CSS transform), so a pan or zoom follows the hand at
   * the screen's rate while the engine draws; its frame then takes their place. */
  private queued: Move = STILL
  private sent: Move = STILL
  private movers = new Set<(css: string) => void>()
  /** The latest reply. */
  last: Tick | null = null
  private pending: Input[] = []
  /** Timestamps of drag moves waiting for their frame. */
  private dragStamps: number[] = []
  private editStamp: number | null = null
  private busy = false
  private dirty = true
  private lastTick = 0
  private samples: Sample[] = []
  private recording: Sample[] | null = null
  private lastEditMs = 0
  private raf = 0
  private stopped = false

  /** Follow every reply; returns the function that stops it. */
  listen(fn: (t: Tick) => void): () => void {
    this.listeners.add(fn)
    return () => {
      this.listeners.delete(fn)
    }
  }

  /** Follow the view change not drawn yet, as a CSS transform about the canvas's top-left ("" for
   * none); returns the function that stops it. */
  follow(fn: (css: string) => void): () => void {
    this.movers.add(fn)
    return () => {
      this.movers.delete(fn)
    }
  }

  private moved() {
    const m = then(this.sent, this.queued)
    const css = m.s === 1 && m.x === 0 && m.y === 0 ? "" : `translate(${m.x}px, ${m.y}px) scale(${m.s})`
    for (const fn of this.movers) fn(css)
  }

  start() {
    this.stopped = false
    const step = () => {
      if (this.stopped) return
      this.raf = requestAnimationFrame(step)
      this.maybeTick()
    }
    this.raf = requestAnimationFrame(step)
  }

  stop() {
    this.stopped = true
    cancelAnimationFrame(this.raf)
  }

  /** Queue an input. Pointer moves replace the previous unsent move (only the latest counts). */
  push(input: Input, stamp?: number, dragging = false) {
    const last = this.pending[this.pending.length - 1]
    const isMove = input.t === "pointer" && (input.kind === "move" || input.kind === "hover")
    if (isMove && last?.t === "pointer" && last.kind === input.kind) {
      this.pending[this.pending.length - 1] = input
    } else if ((input.t === "labels" && last?.t === "labels") || (input.t === "mods" && last?.t === "mods") || (input.t === "preedit" && last?.t === "preedit")) {
      this.pending[this.pending.length - 1] = input
    } else if (input.t === "pan" && last?.t === "pan") {
      this.pending[this.pending.length - 1] = { t: "pan", dx: last.dx + input.dx, dy: last.dy + input.dy }
    } else {
      this.pending.push(input)
    }
    if (dragging && stamp !== undefined) this.dragStamps.push(stamp)
    if (input.t === "pan") {
      this.queued = then(this.queued, { s: 1, x: input.dx, y: input.dy })
      this.moved()
    } else if (input.t === "zoom") {
      this.queued = then(this.queued, { s: input.f, x: input.x * (1 - input.f), y: input.y * (1 - input.f) })
      this.moved()
    } else if (input.t === "fit" || input.t === "reset") {
      // Where the view goes isn't known here: the picture waits for the engine's.
      this.queued = STILL
      this.moved()
    }
  }

  /** Something changed outside the input (an edit command): tick on the next refresh. */
  kick(editStamp?: number) {
    this.dirty = true
    if (editStamp !== undefined) this.editStamp = editStamp
  }

  private maybeTick() {
    const engine = this.engine
    if (!engine || this.busy) return
    const now = performance.now()
    if (!this.pending.length && !this.dirty && now - this.lastTick < IDLE_MS) return
    const inputs = this.pending
    const drags = this.dragStamps
    const edit = this.editStamp
    this.pending = []
    this.sent = then(this.sent, this.queued)
    this.queued = STILL
    this.dragStamps = []
    this.editStamp = null
    this.dirty = false
    this.busy = true
    this.lastTick = now
    const sent = performance.now()
    engine
      .tick(inputs)
      .then((t) => {
        const round = performance.now() - sent
        this.last = t
        if (t.again) this.dirty = true
        for (const fn of this.listeners) fn(t)
        // The reply's picture shows the sent pans and zooms (the engine may have stopped one at the
        // zoom limit: its picture is the truth).
        this.sent = STILL
        this.moved()
        const sample: Sample = { at: performance.now(), drew: !!t.frame, engineMs: t.ms, roundMs: round, bytes: t.frame?.rgba.byteLength ?? 0 }
        this.samples.push(sample)
        this.recording?.push(sample)
        // The picture shows at the next screen refresh: measure delays to then.
        if (t.frame && (drags.length || edit !== null)) {
          requestAnimationFrame(() => {
            const shown = performance.now()
            if (drags.length) sample.drag = shown - Math.min(...drags)
            if (edit !== null) this.lastEditMs = shown - edit
          })
        }
        for (const e of t.errors) console.warn("engine:", e)
      })
      .catch((e) => {
        console.error("tick failed:", e)
        this.sent = STILL
        this.moved()
      })
      .finally(() => {
        this.busy = false
      })
  }

  stats(): Stats {
    const now = performance.now()
    this.samples = this.samples.filter((s) => now - s.at < 1000)
    const s = this.samples
    const avg = (xs: number[]) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : 0)
    const drags = s.flatMap((x) => (x.drag === undefined ? [] : [x.drag]))
    return {
      fps: s.filter((x) => x.drew).length,
      ticks: s.length,
      dragMs: avg(drags),
      dragMaxMs: drags.length ? Math.max(...drags) : 0,
      engineMs: avg(s.map((x) => x.engineMs)),
      roundMs: avg(s.map((x) => x.roundMs)),
      editMs: this.lastEditMs,
      mbps: s.reduce((a, x) => a + x.bytes, 0) / 1e6,
    }
  }

  /** Every drag delay and frame time from now on, for a scripted measurement. */
  record(): () => { frames: number; ticks: number; drags: number[]; engine: number[]; round: number[]; bytes: number; seconds: number } {
    const from = performance.now()
    const all: Sample[] = []
    this.recording = all
    return () => {
      this.recording = null
      const seconds = (performance.now() - from) / 1000
      return {
        frames: all.filter((x) => x.drew).length,
        ticks: all.length,
        drags: all.flatMap((x) => (x.drag === undefined ? [] : [x.drag])),
        engine: all.map((x) => x.engineMs),
        round: all.map((x) => x.roundMs),
        bytes: all.reduce((a, x) => a + x.bytes, 0),
        seconds,
      }
    }
  }
}
