// The engine's cursor hint on the canvas (crates/ui-egui/src/canvas/cursors.rs): a system cursor
// where one fits, or a cursor FigCraft draws itself (the rotate arrows turned to the corner, the
// crosshair open at its centre), drawn here at the pointer with the system cursor hidden.

/** A cursor drawn on the canvas, or null for a system one. */
export type Glyph = { kind: "rotate"; deg: number } | { kind: "crosshair" } | null

export function glyphOf(c: unknown): Glyph {
  if (c === "Crosshair") return { kind: "crosshair" }
  if (c && typeof c === "object") {
    const [kind, value] = Object.entries(c)[0] ?? []
    if (kind === "Rotate" && typeof value === "number") return { kind: "rotate", deg: Number.isFinite(value) ? ((value % 360) + 360) % 360 : 0 }
  }
  return null
}

/** The engine's cursor hint as a CSS cursor ("none" where the cursor is drawn). */
export function cursorCss(c: unknown, panning: boolean): string {
  if (panning) return "grabbing"
  if (glyphOf(c)) return "none"
  if (typeof c === "string") {
    const map: Record<string, string> = {
      Default: "default",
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
    if (kind === "Pen") return "crosshair"
  }
  return "default"
}

type P = [number, number]
const line = (ps: P[]) => ps.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(2)} ${y.toFixed(2)}`).join("")

/** The glyph's lines, around the hot spot at 0, 0. */
function paths(g: NonNullable<Glyph>): string[] {
  if (g.kind === "crosshair") {
    // A plus open at the centre, so the pixel under it stays visible.
    return [line([[-8, 0], [-2, 0]]), line([[2, 0], [8, 0]]), line([[0, -8], [0, -2]]), line([[0, 2], [0, 8]])]
  }
  // An arc bulging away from the box, through the pointer, with an arrowhead at each end.
  const dir = (g.deg * Math.PI) / 180
  const r = 11
  const half = 0.8
  const c: P = [-Math.cos(dir) * r, -Math.sin(dir) * r]
  const arc: P[] = []
  for (let i = 0; i <= 12; i++) {
    const a = dir - half + (2 * half * i) / 12
    arc.push([c[0] + Math.cos(a) * r, c[1] + Math.sin(a) * r])
  }
  const heads = ([
    [dir - half, -1],
    [dir + half, 1],
  ] as const).map(([end, sign]) => {
    const tip: P = [c[0] + Math.cos(end) * r, c[1] + Math.sin(end) * r]
    const t: P = [-Math.sin(end) * sign, Math.cos(end) * sign]
    const n: P = [Math.cos(end), Math.sin(end)]
    return line([
      [tip[0] - t[0] * 4.5 + n[0] * 3.5, tip[1] - t[1] * 4.5 + n[1] * 3.5],
      [tip[0] + t[0], tip[1] + t[1]],
      [tip[0] - t[0] * 4.5 - n[0] * 3.5, tip[1] - t[1] * 4.5 - n[1] * 3.5],
    ])
  })
  return [line(arc), ...heads]
}

/** The drawn cursor: the light edge under every line first, then the dark lines. */
export function CursorGlyph({ glyph }: { glyph: NonNullable<Glyph> }) {
  const ds = paths(glyph)
  const [edge, ink] = glyph.kind === "crosshair" ? [3, 1] : [3.5, 1.5]
  return (
    <g fill="none">
      {ds.map((d, i) => (
        <path key={`e${i}`} d={d} strokeWidth={edge} className="stroke-canvas-cursor-edge" />
      ))}
      {ds.map((d, i) => (
        <path key={`i${i}`} d={d} strokeWidth={ink} className="stroke-canvas-cursor-ink" />
      ))}
    </g>
  )
}
