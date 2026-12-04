// Where the smart guides' distance labels go: FigCraft's `place_labels`
// (crates/ui-egui/src/canvas/measure_overlay.rs), ported as is. It stays in the interface because
// it needs the labels' sizes, which only the interface can measure (docs/decisions.md).

/** A box in screen pixels. */
export interface Box {
  x: number
  y: number
  w: number
  h: number
}

/** Space between a label and the line it labels (or another label). */
const GAP = 4

const meets = (a: Box, b: Box, grow: number) =>
  a.x - grow <= b.x + b.w && b.x <= a.x + a.w + grow && a.y - grow <= b.y + b.h && b.y <= a.y + a.h + grow

/** Label boxes for lines `[a, b, size]`: centred on the line when it is long enough to show
 * around the label, else (or when that spot is taken) slid along it, then beside it (below a
 * horizontal line, right of a vertical one, then the other side, further out each time) until it
 * clears `avoid` and every label placed before it. */
export function placeLabels(lines: [[number, number], [number, number], [number, number]][], avoid: Box[]): Box[] {
  const placed: Box[] = [...avoid]
  for (const [a, b, [sw, sh]] of lines) {
    const mid: [number, number] = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
    const dx = b[0] - a[0]
    const dy = b[1] - a[1]
    const horizontal = Math.abs(dx) >= Math.abs(dy)
    const dir = horizontal ? [1, 0] : [0, 1]
    const out = horizontal ? [0, 1] : [1, 0]
    const along = horizontal ? sw : sh
    const across = horizontal ? sh : sw
    const room = (Math.hypot(dx, dy) - along) / 2 - GAP
    const centres: [number, number][] = []
    if (room >= 0) {
      centres.push(mid)
      // Slid along the line, both ways, while it still lies on the line.
      for (let n = 1; n * (along + GAP) <= room && centres.length < 32; n++) {
        const d = n * (along + GAP)
        centres.push([mid[0] + dir[0] * d, mid[1] + dir[1] * d], [mid[0] - dir[0] * d, mid[1] - dir[1] * d])
      }
    }
    for (let n = 0; n < 32; n++) {
      const off = across / 2 + GAP + n * (across + GAP)
      centres.push([mid[0] + out[0] * off, mid[1] + out[1] * off], [mid[0] - out[0] * off, mid[1] - out[1] * off])
    }
    const at = (c: [number, number]): Box => ({ x: c[0] - sw / 2, y: c[1] - sh / 2, w: sw, h: sh })
    const free = (r: Box) => !placed.some((p) => meets(p, r, GAP / 2))
    let r = centres.map(at).find(free)
    // Past every candidate (dozens of labels on one spot): stack below everything placed.
    if (!r) {
      const bottom = placed.reduce((m, p) => Math.max(m, p.y + p.h), mid[1])
      r = { x: mid[0] - sw / 2, y: bottom + GAP, w: sw, h: sh }
    }
    placed.push(r)
  }
  return placed.slice(avoid.length)
}
