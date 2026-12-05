// Put a tick's picture on the canvas: move the held image by `shift` (a pan), then copy in the
// changed areas. The pixels are the engine's own render (straight-alpha sRGB); nothing is drawn here.
// A draft drawn while zooming has fewer pixels (`density` under the screen's ratio): it is
// stretched to the canvas's size until the sharp frame replaces it.

import type { Frame } from "@/bridge"

export function drawFrame(canvas: HTMLCanvasElement, f: Frame, dpr: number, box: DOMRect) {
  const ctx = canvas.getContext("2d")
  if (!ctx) return
  if (canvas.width !== f.width || canvas.height !== f.height) {
    canvas.width = f.width
    canvas.height = f.height
  }
  if (!f.whole && (f.shift[0] !== 0 || f.shift[1] !== 0)) {
    ctx.save()
    ctx.globalCompositeOperation = "copy"
    ctx.drawImage(canvas, f.shift[0], f.shift[1])
    ctx.restore()
  }
  let at = 0
  for (const [x, y, w, h] of f.areas) {
    const n = w * h * 4
    if (w > 0 && h > 0) ctx.putImageData(new ImageData(f.rgba.subarray(at, at + n), w, h), x, y)
    at += n
  }
  // One image pixel on one screen pixel: the canvas sits on whole device pixels (a part of a
  // pixel would blur it), so its place is rounded; the overlay is off by under half a pixel.
  const d = f.density > 0 ? f.density : dpr
  const fx = box.left * d - Math.round(box.left * d)
  const fy = box.top * d - Math.round(box.top * d)
  const ox = (Math.round(f.offset[0]) - fx) / d
  const oy = (Math.round(f.offset[1]) - fy) / d
  canvas.style.width = `${f.width / d}px`
  canvas.style.height = `${f.height / d}px`
  canvas.style.transform = `translate(${ox}px, ${oy}px)`
}
