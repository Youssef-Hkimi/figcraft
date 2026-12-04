// Text measuring for the canvas overlay's labels, in the interface's own font.

let ctx: CanvasRenderingContext2D | null = null

function font(size: number, weight: number) {
  const family = getComputedStyle(document.body).fontFamily || "sans-serif"
  return `${weight} ${size}px ${family}`
}

export function textWidth(text: string, size: number, weight = 400): number {
  ctx ??= document.createElement("canvas").getContext("2d")
  if (!ctx) return text.length * size * 0.56
  ctx.font = font(size, weight)
  return ctx.measureText(text).width
}

/** `text` cut with an ellipsis to fit `max` pixels (FigCraft cuts long frame names the same way). */
export function fitText(text: string, max: number, size: number, weight = 400): string {
  if (textWidth(text, size, weight) <= max) return text
  let lo = 0
  let hi = text.length
  while (lo < hi) {
    const mid = Math.ceil((lo + hi) / 2)
    if (textWidth(`${text.slice(0, mid)}…`, size, weight) <= max) lo = mid
    else hi = mid - 1
  }
  return `${text.slice(0, lo)}…`
}
