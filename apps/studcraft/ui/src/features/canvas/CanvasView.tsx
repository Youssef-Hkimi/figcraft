// The canvas: the engine's picture, FigCraft's overlays on top, and the input that goes to the
// engine's pointer tools and keymap. Wheel scrolls, Ctrl/Cmd+wheel (and pinch) zooms about the
// pointer, middle drag or Space+drag pans, as in FigCraft's canvas (crates/ui-egui/src/canvas/input.rs).

import { useEffect, useRef, useState, type CSSProperties } from "react"

import type { Keys, Overlay } from "@/bridge"
import { CanvasOverlay } from "./CanvasOverlay"
import { drawFrame } from "./draw"
import type { Loop } from "@/app/loop"

const keysOf = (e: { shiftKey: boolean; altKey: boolean; ctrlKey: boolean; metaKey: boolean }): Keys => ({
  shift: e.shiftKey,
  alt: e.altKey,
  ctrl: e.ctrlKey,
  meta: e.metaKey,
})

/** The engine's cursor hint as a CSS cursor. */
function cursorCss(c: unknown, panning: boolean): string {
  if (panning) return "grabbing"
  if (typeof c === "string") {
    const map: Record<string, string> = {
      Default: "default",
      Crosshair: "crosshair",
      Move: "move",
      Grab: "grab",
      Grabbing: "grabbing",
      Text: "text",
      Copy: "copy",
      Pointer: "pointer",
      NotAllowed: "not-allowed",
      Eyedropper: "crosshair",
      Comment: "crosshair",
      Ink: "crosshair",
    }
    return map[c] ?? "default"
  }
  if (c && typeof c === "object") {
    const [kind, value] = Object.entries(c)[0] ?? []
    if (kind === "Resize" && typeof value === "number") {
      const a = ((value % 180) + 180) % 180
      return a < 22.5 || a >= 157.5 ? "ew-resize" : a < 67.5 ? "nwse-resize" : a < 112.5 ? "ns-resize" : "nesw-resize"
    }
    if (kind === "Rotate") return "alias"
    if (kind === "Pen") return "crosshair"
  }
  return "default"
}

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

  // Draw every reply; the overlay re-renders only when it changed.
  const lastOverlay = useRef("")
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
        }
      }),
    [loop]
  )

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
      onPointerLeave={() => {
        if (!dragging.current && !pan.current) loop.push({ t: "pointer", kind: "leave", x: 0, y: 0, keys: keysOf({ shiftKey: false, altKey: false, ctrlKey: false, metaKey: false }) })
      }}
      onDoubleClick={(e) => {
        const p = at(e)
        loop.push({ t: "pointer", kind: "double", x: p.x, y: p.y, keys: keysOf(e) })
      }}
      onKeyDown={(e) => {
        // The canvas's keys are the engine's (FigCraft's keymap), not the page's.
        e.stopPropagation()
        if (!e.key.startsWith("F")) e.preventDefault()
        if (e.key === " ") {
          space.current = true
          return
        }
        loop.push({ t: "key", key: e.key, keys: keysOf(e) })
      }}
      onKeyUp={(e) => {
        e.stopPropagation()
        if (e.key === " ") space.current = false
      }}
    >
      <canvas ref={canvas} className="absolute top-0 left-0" />
      <CanvasOverlay o={overlay} />
    </div>
  )
}
