// What the canvas draws over the text being typed in, as FigCraft does (crates/ui-egui/src/canvas/
// overlays.rs `text_edit_overlay`): the layer's outline, the selected characters at 30% of the
// accent, an IME composition's underline, and the caret in the colour the next character gets,
// blinking every half second unless characters are selected. The bridge says where.

import type { Pt, TextOverlay } from "@/bridge"

const pts = (q: Pt[]) => q.map(([x, y]) => `${x},${y}`).join(" ")

export function TextMarks({ t }: { t: TextOverlay }) {
  const [a, b] = t.caret
  return (
    <g>
      {t.outline && <polygon points={pts(t.outline)} fill="none" strokeWidth={1} className="stroke-canvas-accent" />}
      {t.selection.map((q, i) => (
        <polygon key={i} points={pts(q)} fillOpacity={0.3} className="fill-canvas-accent" />
      ))}
      {t.underline.map(([p, q], i) => (
        <line key={i} x1={p[0]} y1={p[1]} x2={q[0]} y2={q[1]} strokeWidth={1} className="stroke-foreground" />
      ))}
      {/* The caret is the document's colour, not a theme colour. */}
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} stroke={t.caret_color} strokeWidth={1} className={t.steady ? undefined : "animate-text-caret"} />
    </g>
  )
}
