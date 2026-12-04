// Put a tick's picture on the canvas: move the held image by `shift` (a pan), then copy in the
// changed areas. The pixels are the engine's own render (straight-alpha sRGB); nothing is drawn here.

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
  const fx = box.left * dpr - Math.round(box.left * dpr)
  const fy = box.top * dpr - Math.round(box.top * dpr)
  const ox = (Math.round(f.offset[0]) - fx) / dpr
  const oy = (Math.round(f.offset[1]) - fy) / dpr
  canvas.style.width = `${f.width / dpr}px`
  canvas.style.height = `${f.height / dpr}px`
  canvas.style.transform = `translate(${ox}px, ${oy}px)`
}
