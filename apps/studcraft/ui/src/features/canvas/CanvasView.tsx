// The canvas: the engine's picture, FigCraft's overlays on top, and the input that goes to the
// engine's pointer tools and keymap. Wheel scrolls, Ctrl/Cmd+wheel (and pinch) zooms about the
// pointer, middle drag or Space+drag pans, as in FigCraft's canvas (crates/ui-egui/src/canvas/input.rs).

import { useEffect, useRef, useState, type CSSProperties } from "react"

import type { Keys, LabelBox, Overlay } from "@/bridge"
import { CanvasOverlay, labelBox } from "./CanvasOverlay"
import { CursorGlyph, cursorCss, glyphOf } from "./cursor"
import { drawFrame } from "./draw"
import type { Loop } from "@/app/loop"
import { openContextMenu, setCanvasBox } from "@/features/context-menu"
import { TextInput } from "@/features/text-edit"

const keysOf = (e: { shiftKey: boolean; altKey: boolean; ctrlKey: boolean; metaKey: boolean }): Keys => ({
  shift: e.shiftKey,
  alt: e.altKey,
  ctrl: e.ctrlKey,
  meta: e.metaKey,
})

const MODIFIERS = new Set(["Shift", "Alt", "Control", "Meta"])
const sameKeys = (a: Keys, b: Keys) => a.shift === b.shift && a.alt === b.alt && a.ctrl === b.ctrl && a.meta === b.meta

/** Wheel distance in pixels whatever unit the browser reports. */
const wheelPx = (d: number, mode: number) => (mode === 1 ? d * 40 : mode === 2 ? d * 800 : d)

interface Props {
  loop: Loop
  background: string
  accent: string
}

export function CanvasView({ loop, background, accent }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const [overlay, setOverlay] = useState<Overlay | null>(null)
  const [panning, setPanning] = useState(false)
  const pan = useRef<{ x: number; y: number } | null>(null)
  const space = useRef(false)
  const dragging = useRef(false)
  /** The pointer is over the canvas (or dragging from it): modifier keys count there. */
  const inside = useRef(false)
  const keys = useRef<Keys>({ shift: false, alt: false, ctrl: false, meta: false })
  /** The drawn cursor, moved with the pointer without re-rendering the canvas. */
  const glyphAt = useRef<SVGGElement>(null)
  /** The picture and what is drawn on it, moved at once by a pan or zoom the engine hasn't drawn yet. */
  const moving = useRef<HTMLDivElement>(null)
  useEffect(
    () =>
      loop.follow((css) => {
        if (moving.current) moving.current.style.transform = css
      }),
    [loop]
  )

  // Draw every reply; the overlay re-renders only when it changed. The frame labels' boxes as
  // drawn go back to the engine, so a press on a label is on its frame (as in FigCraft).
  // The right-click menu turns window points into canvas points with the canvas's box.
  useEffect(() => setCanvasBox(() => box.current?.getBoundingClientRect() ?? null), [])

  const lastOverlay = useRef("")
  const lastLabels = useRef("")
  useEffect(
    () =>
      loop.listen((t) => {
        const c = canvas.current
        const b = box.current
        if (t.frame && c && b) drawFrame(c, t.frame, window.devicePixelRatio || 1, b.getBoundingClientRect())
        const text = JSON.stringify(t.overlay)
        if (text !== lastOverlay.current) {
          lastOverlay.current = text
          setOverlay(t.overlay)
          const boxes: LabelBox[] = t.overlay.labels.map((l) => ({ id: l.id, q: labelBox(l) }))
          const sent = JSON.stringify(boxes)
          if (sent !== lastLabels.current) {
            lastLabels.current = sent
            loop.push({ t: "labels", boxes })
          }
        }
      }),
    [loop]
  )

  // Shift, Alt, Ctrl pressed or let go with the pointer still count at once (Shift keeps a drag on
  // one axis, Alt measures), as FigCraft's canvas passes the keys held with every frame.
  useEffect(() => {
    const change = (e: KeyboardEvent) => {
      if (!MODIFIERS.has(e.key)) return
      const now = keysOf(e)
      // Alt alone would move the focus to the window menu.
      if (e.key === "Alt" && inside.current) e.preventDefault()
      if (sameKeys(now, keys.current)) return
      keys.current = now
      if (inside.current || dragging.current) loop.push({ t: "mods", keys: now })
    }
    const clear = () => {
      const none = { shift: false, alt: false, ctrl: false, meta: false }
      if (sameKeys(none, keys.current)) return
      keys.current = none
      if (inside.current || dragging.current) loop.push({ t: "mods", keys: none })
    }
    window.addEventListener("keydown", change, true)
    window.addEventListener("keyup", change, true)
    window.addEventListener("blur", clear)
    return () => {
      window.removeEventListener("keydown", change, true)
      window.removeEventListener("keyup", change, true)
      window.removeEventListener("blur", clear)
    }
  }, [loop])

  // A field that lets the keyboard go (Enter, Escape) leaves it with nothing: the canvas takes it
  // back, as keys no field holds are the canvas's in FigCraft (and, while a text is typed in, the
  // typing box's).
  useEffect(() => {
    const out = (e: FocusEvent) => {
      if (e.relatedTarget !== null) return
      requestAnimationFrame(() => {
        const a = document.activeElement
        if (a === null || a === document.body) box.current?.focus({ preventScroll: true })
      })
    }
    document.addEventListener("focusout", out)
    return () => document.removeEventListener("focusout", out)
  }, [])

  // The viewport's size, in logical pixels, and the screen's pixel ratio. A new canvas holds no
  // picture yet: the next one comes whole.
  useEffect(() => {
    const b = box.current
    if (!b) return
    loop.push({ t: "reset" })
    const send = () => {
      const r = b.getBoundingClientRect()
      loop.push({ t: "resize", w: r.width, h: r.height, dpr: window.devicePixelRatio || 1 })
      loop.kick()
    }
    const ro = new ResizeObserver(send)
    ro.observe(b)
    send()
    return () => ro.disconnect()
  }, [loop])

  // Wheel needs a non-passive listener to stop the page from scrolling.
  useEffect(() => {
    const b = box.current
    if (!b) return
    const wheel = (e: WheelEvent) => {
      e.preventDefault()
      const r = b.getBoundingClientRect()
      const dx = wheelPx(e.deltaX, e.deltaMode)
      const dy = wheelPx(e.deltaY, e.deltaMode)
      if (e.ctrlKey || e.metaKey) {
        loop.push({ t: "zoom", f: Math.exp(-dy * 0.002), x: e.clientX - r.left, y: e.clientY - r.top })
      } else if (e.shiftKey && dx === 0) {
        loop.push({ t: "pan", dx: -dy, dy: 0 })
      } else {
        loop.push({ t: "pan", dx: -dx, dy: -dy })
      }
    }
    b.addEventListener("wheel", wheel, { passive: false })
    return () => b.removeEventListener("wheel", wheel)
  }, [loop])

  const at = (e: React.PointerEvent | React.MouseEvent) => {
    const r = box.current?.getBoundingClientRect()
    return r ? { x: e.clientX - r.left, y: e.clientY - r.top } : { x: 0, y: 0 }
  }

  const style = { background, "--canvas-accent": accent, cursor: cursorCss(overlay?.cursor, panning) } as CSSProperties
  const glyph = panning ? null : glyphOf(overlay?.cursor)
  const follow = (x: number, y: number) => glyphAt.current?.setAttribute("transform", `translate(${x} ${y})`)

  return (
    <div
      ref={box}
      tabIndex={0}
      role="application"
      aria-label="Canvas"
      className="relative size-full touch-none overflow-hidden outline-none select-none"
      style={style}
      onPointerDown={(e) => {
        box.current?.focus()
        e.currentTarget.setPointerCapture(e.pointerId)
        const p = at(e)
        if (e.button === 1 || (e.button === 0 && space.current)) {
          e.preventDefault()
          pan.current = { x: e.clientX, y: e.clientY }
          setPanning(true)
          return
        }
        if (e.button !== 0) return
        dragging.current = true
        loop.push({ t: "pointer", kind: "down", x: p.x, y: p.y, keys: keysOf(e) }, e.timeStamp)
      }}
      onPointerMove={(e) => {
        if (pan.current) {
          loop.push({ t: "pan", dx: e.clientX - pan.current.x, dy: e.clientY - pan.current.y })
          pan.current = { x: e.clientX, y: e.clientY }
          return
        }
        const p = at(e)
        inside.current = true
        keys.current = keysOf(e)
        follow(p.x, p.y)
        const kind = dragging.current ? "move" : "hover"
        loop.push({ t: "pointer", kind, x: p.x, y: p.y, keys: keysOf(e) }, e.timeStamp, dragging.current)
      }}
      onPointerUp={(e) => {
        if (pan.current) {
          pan.current = null
          setPanning(false)
          return
        }
        if (!dragging.current) return
        dragging.current = false
        const p = at(e)
        loop.push({ t: "pointer", kind: "up", x: p.x, y: p.y, keys: keysOf(e) }, e.timeStamp)
      }}
      onPointerEnter={() => {
        inside.current = true
      }}
      onPointerLeave={() => {
        inside.current = false
        if (!dragging.current && !pan.current) loop.push({ t: "pointer", kind: "leave", x: 0, y: 0, keys: keysOf({ shiftKey: false, altKey: false, ctrlKey: false, metaKey: false }) })
      }}
      onDoubleClick={(e) => {
        const p = at(e)
        loop.push({ t: "pointer", kind: "double", x: p.x, y: p.y, keys: keysOf(e) })
      }}
      onContextMenu={(e) => {
        // A right-click opens FigCraft's menu (Ctrl: on the nested layer). From the keyboard
        // (Shift+F10, the Menu key) the engine's `view.contextMenu` opens it instead.
        e.preventDefault()
        if (e.button !== 2) return
        const p = at(e)
        void openContextMenu({ from: "canvas", x: p.x, y: p.y, deep: e.ctrlKey || e.metaKey }, { x: e.clientX, y: e.clientY })
      }}
      onClick={(e) => {
        // A third quick click means what a double does, unless text or a vector is being edited.
        if (e.detail !== 3) return
        const p = at(e)
        loop.push({ t: "pointer", kind: "triple", x: p.x, y: p.y, keys: keysOf(e) })
      }}
      onKeyDown={(e) => {
        // The canvas's keys are the engine's (FigCraft's keymap), not the page's.
        e.stopPropagation()
        if (!e.key.startsWith("F")) e.preventDefault()
        if (e.key === " ") {
          space.current = true
          return
        }
        if (MODIFIERS.has(e.key)) return
        loop.push({ t: "key", key: e.key, code: e.code, keys: keysOf(e), repeat: e.repeat })
      }}
      onKeyUp={(e) => {
        e.stopPropagation()
        if (e.key === " ") space.current = false
      }}
    >
      <div ref={moving} className="absolute inset-0 origin-top-left will-change-transform">
        <canvas ref={canvas} className="absolute top-0 left-0" />
        <CanvasOverlay o={overlay} />
      </div>
      {/* While a text is typed in, the keyboard is the typing box's. */}
      <TextInput loop={loop} text={overlay?.text ?? null} canvas={box} />
      <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
        <g ref={glyphAt}>{glyph && <CursorGlyph glyph={glyph} />}</g>
      </svg>
    </div>
  )
}
