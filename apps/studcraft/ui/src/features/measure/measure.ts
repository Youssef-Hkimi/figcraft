// The step 1 measurement, the same for both ways: pan, zoom, drag a layer and type corner radii
// with scripted input, one input per screen refresh, and record what the loop saw.

import type { Engine } from "@/bridge"
import type { Loop } from "@/features/canvas/loop"

const frame = () => new Promise<number>((r) => requestAnimationFrame(r))
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms))
const keys = { shift: false, alt: false, ctrl: false, meta: false }

const avg = (xs: number[]) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : 0)
const pct = (xs: number[], p: number) => {
  if (!xs.length) return 0
  const s = [...xs].sort((a, b) => a - b)
  return s[Math.min(s.length - 1, Math.floor((p / 100) * s.length))]
}
const r1 = (v: number) => Math.round(v * 10) / 10

function summary(done: ReturnType<Loop["record"]>) {
  const r = done()
  return {
    seconds: r1(r.seconds),
    fps: r1(r.frames / r.seconds),
    ticks_per_s: r1(r.ticks / r.seconds),
    engine_ms: r1(avg(r.engine)),
    round_ms: r1(avg(r.round)),
    round_p95_ms: r1(pct(r.round, 95)),
    mb_per_s: r1(r.bytes / 1e6 / r.seconds),
    drag_ms: r1(avg(r.drags)),
    drag_p95_ms: r1(pct(r.drags, 95)),
    drag_max_ms: r1(r.drags.length ? Math.max(...r.drags) : 0),
  }
}

/** Run every test on the open file; `w`, `h`: the canvas's size. */
export async function measure(engine: Engine, loop: Loop, w: number, h: number) {
  await wait(600)
  // Pan: 3 s back and forth, 6 px across and 3 px down a refresh.
  let done = loop.record()
  for (let i = 0; i < 180; i++) {
    const dir = Math.floor(i / 45) % 2 === 0 ? 1 : -1
    loop.push({ t: "pan", dx: 6 * dir, dy: 3 * dir })
    await frame()
  }
  const pan = summary(done)
  await wait(300)

  // Zoom: in and out about the middle, 2 % a refresh.
  done = loop.record()
  for (let i = 0; i < 120; i++) {
    loop.push({ t: "zoom", f: i < 60 ? 1.02 : 1 / 1.02, x: w / 2, y: h / 2 })
    await frame()
  }
  const zoom = summary(done)
  await wait(300)

  // Drag: press inside the first frame on screen and move 2 px a refresh for 1.5 s, then undo.
  const label = loop.last?.overlay.labels.find((l) => l.corner[0] > 0 && l.corner[1] > 0 && l.corner[0] < w - 80 && l.corner[1] < h - 80)
  let drag = null
  if (label) {
    const [x0, y0] = [label.corner[0] + 30, label.corner[1] + 30]
    done = loop.record()
    loop.push({ t: "pointer", kind: "down", x: x0, y: y0, keys }, performance.now())
    await frame()
    for (let i = 1; i <= 90; i++) {
      loop.push({ t: "pointer", kind: "move", x: x0 + i * 2, y: y0 + i, keys }, performance.now(), true)
      await frame()
    }
    loop.push({ t: "pointer", kind: "up", x: x0 + 180, y: y0 + 90, keys }, performance.now())
    await frame()
    drag = summary(done)
    await wait(300)
    await engine.run("edit.undo", {})
    loop.kick()
  }
  await wait(300)

  // Corner radius: type 1..12 into the selection, one value at a time; time to the frame showing it.
  const radius: number[] = []
  const sel = loop.last?.selection ?? []
  if (sel.length) {
    for (let r = 1; r <= 12; r++) {
      const t0 = performance.now()
      await engine.run("node.set", { ids: sel, props: { cornerRadius: r } })
      loop.kick(t0)
      await wait(120)
      radius.push(loop.stats().editMs)
    }
    for (let r = 1; r <= 12; r++) await engine.run("edit.undo", {})
    loop.kick()
  }
  return { pan, zoom, drag, radius_ms: r1(avg(radius)), radius_max_ms: r1(radius.length ? Math.max(...radius) : 0) }
}
