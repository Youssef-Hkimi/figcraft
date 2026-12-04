// What FigCraft's canvas draws above the picture (crates/ui-egui/src/canvas/overlays.rs, handles.rs,
// frame_labels.rs): hover and selection outlines, resize handles, the size label, the marquee,
// snapping guides and frame names. Positions come from the engine; this only draws them.

import type { FrameLabel, Overlay } from "@/bridge"
import { fitText, textWidth } from "./text"

type Pt = [number, number]

const pts = (q: Pt[]) => q.map(([x, y]) => `${x},${y}`).join(" ")

/** The selection's size under its box, centred (FigCraft's `transform_box` and `pill`). */
function SizeLabel({ quad, text }: { quad: Pt[]; text: string }) {
  const cx = quad.reduce((a, p) => a + p[0], 0) / 4
  const top = Math.max(...quad.map((p) => p[1])) + 9
  const w = textWidth(text, 11, 600) + 8
  return (
    <g>
      <rect x={cx - w / 2} y={top} width={w} height={18} rx={3} className="fill-canvas-pill" />
      <text x={cx} y={top + 9} textAnchor="middle" dominantBaseline="central" fontSize={11} fontWeight={600} className="fill-canvas-on-accent">
        {text}
      </text>
    </g>
  )
}

/** FigCraft's component icon: four small diamonds around a centre, in a 12 px box. */
function ComponentMark({ cx, cy }: { cx: number; cy: number }) {
  const d = (x: number, y: number) => `M${x} ${y - 2.2} l2.2 2.2 l-2.2 2.2 l-2.2 -2.2 z`
  return <path d={[d(cx, cy - 3.3), d(cx + 3.3, cy), d(cx, cy + 3.3), d(cx - 3.3, cy)].join(" ")} className="fill-canvas-component" />
}

const STATUS = {
  ready: ["Ready for dev", "fill-canvas-dev-ready"],
  changed: ["Changed", "fill-canvas-dev-changed"],
  completed: ["Completed", "fill-canvas-dev-completed"],
} as const

/** A hand-off status pill left-centred on (`x`, `y`) (FigCraft's `status_badge`). */
function Badge({ status, x, y }: { status: NonNullable<FrameLabel["status"]>; x: number; y: number }) {
  const [text, fill] = STATUS[status]
  const w = textWidth(text, 10, 600) + 10
  return (
    <g>
      <rect x={x} y={y - 8.5} width={w} height={17} rx={4} className={fill} />
      <text x={x + 5} y={y} dominantBaseline="central" fontSize={10} fontWeight={600} className="fill-canvas-on-accent">
        {text}
      </text>
    </g>
  )
}

function Label({ l }: { l: FrameLabel }) {
  const deg = (l.angle * 180) / Math.PI
  const [x, y] = l.corner
  if (l.kind === "section") {
    // Section names are pills inside the top-left corner.
    const name = fitText(l.name, Math.min(480, Math.max(20, l.len - 16)), 11, 600)
    const w = textWidth(name, 11, 600) + 16
    return (
      <g transform={`rotate(${deg} ${x} ${y})`}>
        <rect x={x} y={y} width={w} height={22} rx={4} className={l.selected ? "fill-canvas-accent" : "fill-accent"} />
        <text x={x + 8} y={y + 11} dominantBaseline="central" fontSize={11} fontWeight={600} className={l.selected ? "fill-canvas-on-accent" : "fill-foreground"}>
          {name}
        </text>
        {l.status && <Badge status={l.status} x={x + w + 6} y={y + 11} />}
      </g>
    )
  }
  // Frame names sit just above the top edge; components get their mark first.
  const comp = l.kind === "component"
  const tx = x + (comp ? 14 : 0)
  const name = fitText(l.name, Math.max(20, l.len - (tx - x)), 11)
  const tone = comp ? "fill-canvas-component" : l.selected || l.hovered ? "fill-canvas-accent" : "fill-muted-foreground"
  return (
    <g transform={`rotate(${deg} ${x} ${y})`}>
      {comp && <ComponentMark cx={x + 6} cy={y - 10} />}
      <text x={tx} y={y - 16} dominantBaseline="hanging" fontSize={11} className={tone}>
        {name}
      </text>
      {l.status && <Badge status={l.status} x={tx + textWidth(name, 11) + 6} y={y - 9} />}
    </g>
  )
}

export function CanvasOverlay({ o }: { o: Overlay | null }) {
  if (!o) return null
  const sel = o.selection as Pt[] | null
  const line = o.selection_component ? "stroke-canvas-component" : "stroke-canvas-accent"
  return (
    <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
      {o.labels.map((l) => (
        <Label key={l.id} l={l} />
      ))}
      {o.hover && <polygon points={pts(o.hover as Pt[])} fill="none" strokeWidth={1.5} className={o.hover_component ? "stroke-canvas-component" : "stroke-canvas-accent"} />}
      {sel && <polygon points={pts(sel)} fill="none" strokeWidth={1} className={line} />}
      {sel &&
        sel.slice(0, o.handles).map(([x, y], i) => (
          <rect key={i} x={x - 3.5} y={y - 3.5} width={7} height={7} rx={1} strokeWidth={1} className={`fill-canvas-handle ${line}`} />
        ))}
      {sel && o.size_text && <SizeLabel quad={sel} text={o.size_text} />}
      {o.marquee && (
        <rect
          x={Math.min(o.marquee[0], o.marquee[2])}
          y={Math.min(o.marquee[1], o.marquee[3])}
          width={Math.abs(o.marquee[2] - o.marquee[0])}
          height={Math.abs(o.marquee[3] - o.marquee[1])}
          strokeWidth={1}
          className="fill-canvas-accent/10 stroke-canvas-accent"
        />
      )}
      {o.guides.map(([x0, y0, x1, y1], i) => (
        <line key={i} x1={x0} y1={y0} x2={x1} y2={y1} strokeWidth={1} className="stroke-canvas-guide" />
      ))}
    </svg>
  )
}
