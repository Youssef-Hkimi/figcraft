// What FigCraft's canvas draws above the picture (crates/ui-egui/src/canvas/overlays.rs,
// builder.rs, outline.rs, measure_overlay.rs, frame_labels.rs): hover and selection outlines, the
// transform box and its handles, the size label, shape handles, constraint lines, drop indicators,
// smart guides with their distance labels, the marquee, frame names, and the drawing tools'
// previews (pen, pencil, vector edit points, shape builder regions, crosshair, lasso, brush). What
// shows and where comes from the bridge; this only draws it, and places the labels (it measures
// their text).

import type { BezHandle, FrameLabel, Hatch, Knot, Line, Overlay, Pt, Quad, Tone, VectorLayer, WidthMark } from "@/bridge"
import { type Box, placeLabels } from "./place"
import { fitText, textWidth } from "./text"
import { TextMarks } from "@/features/text-edit"
import { cn } from "@/lib/utils"

const pts = (q: Pt[]) => q.map(([x, y]) => `${x},${y}`).join(" ")

/** Lines as one SVG path. */
const lines = (ls: [Pt, Pt][]) => ls.map(([a, b]) => `M${a[0]} ${a[1]}L${b[0]} ${b[1]}`).join("")
/** Closed polygons as one SVG path. */
const closed = (ps: Pt[][]) => ps.filter((p) => p.length > 0).map((p) => `M${p.map(([x, y]) => `${x} ${y}`).join("L")}Z`).join("")
const cubic = ([a, b, c, d]: [Pt, Pt, Pt, Pt]) => `M${a[0]} ${a[1]}C${b[0]} ${b[1]} ${c[0]} ${c[1]} ${d[0]} ${d[1]}`

const TONE_FILL: Record<Tone, string> = { white: "fill-canvas-handle", accent: "fill-canvas-accent" }
const TONE_STROKE: Record<Tone, string> = { white: "stroke-canvas-handle", accent: "stroke-canvas-accent" }

/** FigCraft's halos: white at 150, 160 and 200 of 255, under lines that must read on any fill. */
const HALO = { edge: 0.59, bar: 0.63, hatch: 0.78 }

/** A round marker of the tools' previews (points, handle ends, attach points). */
function KnotMark({ k }: { k: Knot }) {
  return (
    <circle
      cx={k.at[0]}
      cy={k.at[1]}
      r={k.r}
      strokeWidth={k.ring}
      fill={k.fill ? undefined : "none"}
      fillOpacity={k.fill_alpha}
      strokeOpacity={k.edge_alpha}
      className={cn(k.fill && TONE_FILL[k.fill], TONE_STROKE[k.edge])}
    />
  )
}

/** A Bezier handle: the line from its point, then its end (FigCraft's `bezier_handle`). */
function Handle({ h }: { h: BezHandle }) {
  return (
    <g>
      <line x1={h.from[0]} y1={h.from[1]} x2={h.end.at[0]} y2={h.end.at[1]} strokeWidth={1} className="stroke-canvas-accent" />
      <KnotMark k={h.end} />
    </g>
  )
}

/** An area about to be filled, merged or removed: hatch lines and outlines, each on a white halo
 * (FigCraft's `hatched`). */
function Hatched({ h }: { h: Hatch }) {
  const tone = h.danger ? "stroke-destructive" : "stroke-canvas-accent"
  const d = lines(h.lines)
  const outline = closed(h.polys)
  return (
    <g fill="none" strokeLinejoin="round">
      <path d={d} strokeWidth={3} strokeOpacity={HALO.hatch} className="stroke-canvas-handle" />
      <path d={d} strokeWidth={1.25} className={tone} />
      <path d={outline} strokeWidth={4} strokeOpacity={HALO.hatch} className="stroke-canvas-handle" />
      <path d={outline} strokeWidth={2} className={tone} />
    </g>
  )
}

/** One layer in vector edit mode (FigCraft's `vector_overlay`). */
function Vector({ l }: { l: VectorLayer }) {
  return (
    <g>
      {l.face && <Hatched h={l.face} />}
      {l.regions.length > 0 && <path d={lines(l.regions)} fill="none" strokeWidth={1.4} className="stroke-canvas-accent" />}
      {l.segments.map((s, i) => (
        <path key={i} d={cubic(s.c)} fill="none" strokeWidth={s.w} className="stroke-canvas-accent" />
      ))}
      {l.handles.map((h, i) => (
        <Handle key={i} h={h} />
      ))}
      {l.knots.map((k, i) => (
        <KnotMark key={i} k={k} />
      ))}
      {l.rubber && <line x1={l.rubber[0][0]} y1={l.rubber[0][1]} x2={l.rubber[1][0]} y2={l.rubber[1][1]} strokeWidth={1} strokeDasharray="4 3" className="stroke-canvas-accent" />}
    </g>
  )
}

/** A Variable width point: its bar across the stroke, handles and point (FigCraft's `width_overlay`). */
function Width({ m }: { m: WidthMark }) {
  const [a, b] = m.bar
  return (
    <g>
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} strokeWidth={3} strokeOpacity={HALO.bar} className="stroke-canvas-handle" />
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} strokeWidth={1} strokeOpacity={m.alpha} className="stroke-canvas-accent" />
      {m.knots.map((k, i) => (
        <KnotMark key={i} k={k} />
      ))}
    </g>
  )
}

/** The placement crosshair: four ticks around a small ring (FigCraft's `crosshair_overlay`). */
function Crosshair({ at: [x, y] }: { at: Pt }) {
  return (
    <g fill="none" strokeWidth={1.5} className="stroke-canvas-accent">
      <path d={`M${x - 12} ${y}h9m6 0h9M${x} ${y - 12}v9m0 6v9`} />
      <circle cx={x} cy={y} r={3} />
    </g>
  )
}

/** A white-text pill (FigCraft's `pill`: semibold, 4 by 2 padding, radius 3). */
function pillSize(text: string, size: number): [number, number] {
  return [textWidth(text, size, 600) + 8, Math.round(size * 1.3) + 4]
}

function Pill({ box, text, size, fill }: { box: Box; text: string; size: number; fill: string }) {
  return (
    <g>
      <rect x={box.x} y={box.y} width={box.w} height={box.h} rx={3} className={fill} />
      <text x={box.x + box.w / 2} y={box.y + box.h / 2} textAnchor="middle" dominantBaseline="central" fontSize={size} fontWeight={600} className="fill-canvas-on-accent">
        {text}
      </text>
    </g>
  )
}

/** The size label's box: centred under the selection box (FigCraft's `transform_box`). */
function sizeBox(q: Quad, text: string): Box {
  const cx = q.reduce((a, p) => a + p[0], 0) / 4
  const top = Math.max(...q.map((p) => p[1])) + 9
  const [w, h] = pillSize(text, 11)
  return { x: cx - w / 2, y: top, w, h }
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

/** A frame label's box as drawn, turned with its frame: where a press or hover is on the frame
 * (FigCraft's `frame_labels::draw`). */
export function labelBox(l: FrameLabel): Quad {
  const [x, y] = l.corner
  let r: Box
  if (l.kind === "section") {
    const name = fitText(l.name, Math.min(480, Math.max(20, l.len - 16)), 11, 600)
    r = { x, y, w: textWidth(name, 11, 600) + 16, h: 22 }
  } else {
    const tx = x + (l.kind === "component" ? 14 : 0)
    const name = fitText(l.name, Math.max(20, l.len - (tx - x)), 11)
    r = { x, y: y - 18, w: tx + textWidth(name, 11) - x, h: 16 }
  }
  const [c, s] = [Math.cos(l.angle), Math.sin(l.angle)]
  const turn = ([px, py]: Pt): Pt => [x + (px - x) * c - (py - y) * s, y + (px - x) * s + (py - y) * c]
  return [turn([r.x, r.y]), turn([r.x + r.w, r.y]), turn([r.x + r.w, r.y + r.h]), turn([r.x, r.y + r.h])]
}

const rectOf = ([x0, y0, x1, y1]: [number, number, number, number]) => ({ x: Math.min(x0, x1), y: Math.min(y0, y1), width: Math.abs(x1 - x0), height: Math.abs(y1 - y0) })

/** A white bar along the middle of the box edge from `a` to `b` (a code block's width handle). */
function EdgeHandle({ a, b, tone }: { a: Pt; b: Pt; tone: string }) {
  const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
  const u: Pt = [((b[0] - a[0]) / len) * 9, ((b[1] - a[1]) / len) * 9]
  const n: Pt = [-u[1] / 3, u[0] / 3]
  const c: Pt = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
  const q: Pt[] = [
    [c[0] - u[0] - n[0], c[1] - u[1] - n[1]],
    [c[0] + u[0] - n[0], c[1] + u[1] - n[1]],
    [c[0] + u[0] + n[0], c[1] + u[1] + n[1]],
    [c[0] - u[0] + n[0], c[1] - u[1] + n[1]],
  ]
  return <polygon points={pts(q)} strokeWidth={1} className={cn("fill-canvas-handle", tone)} />
}

/** Smart guides: lines (dashed extension lines), point markers, the measured box and distance
 * labels kept clear of one another and of the size label (FigCraft's `measure_overlay::draw`). */
function Guides({ guides, box, avoid }: { guides: Line[]; box: Overlay["measure_box"]; avoid: Box | null }) {
  const labelled = guides.filter((g) => g.label)
  const sizes = labelled.map((g) => pillSize(g.label ?? "", 10))
  const boxes = placeLabels(
    labelled.map((g, i) => [g.a, g.b, sizes[i]]),
    avoid ? [avoid] : []
  )
  return (
    <g>
      {box && <rect {...rectOf(box)} fill="none" strokeWidth={1} className="stroke-canvas-guide" />}
      {guides.map((g, i) =>
        g.a[0] === g.b[0] && g.a[1] === g.b[1] ? (
          <path key={i} d={`M${g.a[0] - 4} ${g.a[1] - 4}L${g.a[0] + 4} ${g.a[1] + 4}M${g.a[0] - 4} ${g.a[1] + 4}L${g.a[0] + 4} ${g.a[1] - 4}`} strokeWidth={1.5} className="stroke-canvas-guide" />
        ) : (
          <line key={i} x1={g.a[0]} y1={g.a[1]} x2={g.b[0]} y2={g.b[1]} strokeWidth={1} strokeDasharray={g.dashed ? "3 2" : undefined} className="stroke-canvas-guide" />
        )
      )}
      {boxes.map((b, i) => (
        <Pill key={i} box={b} text={labelled[i].label ?? ""} size={10} fill="fill-canvas-guide" />
      ))}
    </g>
  )
}

export function CanvasOverlay({ o }: { o: Overlay | null }) {
  if (!o) return null
  const tone = o.component ? "stroke-canvas-component" : "stroke-canvas-accent"
  const fill = o.component ? "fill-canvas-component" : "fill-canvas-accent"
  const pill = o.component ? "fill-canvas-component" : "fill-canvas-pill"
  const sel = o.selection
  const size = sel && o.size_text ? sizeBox(sel, o.size_text) : null
  const outline = (c: boolean) => (c ? "stroke-canvas-component" : "stroke-canvas-accent")
  return (
    <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
      {o.labels.map((l) => (
        <Label key={l.id} l={l} />
      ))}
      {o.hover && <path d={o.hover.d} fill="none" strokeWidth={1.5} className={outline(o.hover.component)} />}
      {o.operands.map((p, i) => (
        <path key={i} d={p.d} fill="none" strokeWidth={1} opacity={0.6} className={outline(p.component)} />
      ))}
      {o.drop_target && <path d={o.drop_target.d} fill="none" strokeWidth={1} className={outline(o.drop_target.component)} />}
      {o.attach.map((k, i) => (
        <KnotMark key={i} k={k} />
      ))}
      {o.insert_line && <line x1={o.insert_line[0][0]} y1={o.insert_line[0][1]} x2={o.insert_line[1][0]} y2={o.insert_line[1][1]} strokeWidth={2} className="stroke-canvas-accent" />}
      {o.drop_cell && (
        <g>
          <rect {...rectOf(o.drop_cell)} rx={2} className="fill-canvas-accent/12" />
          <rect {...rectOf(o.drop_cell)} rx={2} fill="none" strokeWidth={1.5} strokeDasharray="4 3" className="stroke-canvas-accent" />
        </g>
      )}
      {o.vector.map((l, i) => (
        <Vector key={i} l={l} />
      ))}
      {o.width.map((m, i) => (
        <Width key={i} m={m} />
      ))}
      {o.outlines.map((d, i) => (
        <path key={i} d={d} fill="none" strokeWidth={1} className={tone} />
      ))}
      {o.constraints.map((l, i) => (
        <line key={i} x1={l.a[0]} y1={l.a[1]} x2={l.b[0]} y2={l.b[1]} strokeWidth={1} strokeDasharray={l.dashed ? "4 3" : undefined} className="stroke-canvas-accent" />
      ))}
      {sel && o.boxed && <polygon points={pts(sel)} fill="none" strokeWidth={1} className={tone} />}
      {sel &&
        sel.slice(0, o.handles).map(([x, y], i) => <rect key={i} x={x - 3.5} y={y - 3.5} width={7} height={7} rx={1} strokeWidth={1} className={cn("fill-canvas-handle", tone)} />)}
      {size && o.size_text && <Pill box={size} text={o.size_text} size={11} fill={pill} />}
      {o.edges.map(([a, b], i) => (
        <EdgeHandle key={i} a={a} b={b} tone={tone} />
      ))}
      {o.dots.map((d, i) => (
        <g key={i}>
          <circle cx={d.at[0]} cy={d.at[1]} r={d.r} strokeWidth={d.ring} className={d.solid ? `${fill} stroke-canvas-handle` : `fill-canvas-handle ${tone}`} />
          {d.centre && <circle cx={d.at[0]} cy={d.at[1]} r={1.5} className={fill} />}
        </g>
      ))}
      {o.origin && (
        <g>
          <circle cx={o.origin[0]} cy={o.origin[1]} r={5} strokeWidth={1.5} className={cn("fill-canvas-handle", tone)} />
          <path
            d={`M${o.origin[0] - 10} ${o.origin[1]}h5m10 0h5M${o.origin[0]} ${o.origin[1] - 10}v5m0 10v5`}
            strokeWidth={1.5}
            className={tone}
          />
          <circle cx={o.origin[0]} cy={o.origin[1]} r={1.5} className={fill} />
        </g>
      )}
      {o.readout && (() => {
        const [w, h] = pillSize(o.readout.text, 11)
        const [x, y] = o.readout.at
        return <Pill box={{ x: o.readout.centred ? x - w / 2 : x, y, w, h }} text={o.readout.text} size={11} fill={pill} />
      })()}
      {o.builder && (
        <g>
          <path d={closed(o.builder.edges)} fill="none" strokeWidth={2.5} strokeOpacity={HALO.edge} strokeLinejoin="round" className="stroke-canvas-handle" />
          <path d={closed(o.builder.edges)} fill="none" strokeWidth={1} strokeLinejoin="round" className="stroke-canvas-accent" />
          {o.builder.hatch.map((h, i) => (
            <Hatched key={i} h={h} />
          ))}
        </g>
      )}
      {o.text && <TextMarks t={o.text} />}
      <Guides guides={o.guides} box={o.measure_box} avoid={size} />
      {o.marquee && <rect {...rectOf(o.marquee)} strokeWidth={1} className="fill-canvas-accent/10 stroke-canvas-accent" />}
      {/* The pencil's stroke is drawn in the document colour it will have, not a theme colour. */}
      {o.ink && <polyline points={pts(o.ink.points)} fill="none" stroke={o.ink.color} strokeWidth={o.ink.width} strokeLinejoin="round" strokeLinecap="round" />}
      {o.pen && (
        <g>
          {o.pen.handles.map((h, i) => (
            <Handle key={i} h={h} />
          ))}
          {o.pen.anchors.map((k, i) => (
            <KnotMark key={i} k={k} />
          ))}
          {o.pen.rubber && <path d={cubic(o.pen.rubber)} fill="none" strokeWidth={1} className="stroke-canvas-accent" />}
        </g>
      )}
      {o.band && <line x1={o.band[0][0]} y1={o.band[0][1]} x2={o.band[1][0]} y2={o.band[1][1]} strokeWidth={1.5} className="stroke-canvas-accent" />}
      {o.crosshair && <Crosshair at={o.crosshair} />}
      {o.brush && (
        <g fill="none">
          <circle cx={o.brush.at[0]} cy={o.brush.at[1]} r={o.brush.r} strokeWidth={3} className="stroke-canvas-handle" />
          <circle cx={o.brush.at[0]} cy={o.brush.at[1]} r={o.brush.r} strokeWidth={1.5} className="stroke-canvas-accent" />
        </g>
      )}
      {o.lasso.length > 1 && <path d={closed([o.lasso])} fill="none" strokeWidth={1} strokeDasharray="4 3" className="stroke-canvas-accent" />}
    </svg>
  )
}
