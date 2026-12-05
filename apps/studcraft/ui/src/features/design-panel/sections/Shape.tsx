// The shape section (FigCraft's `panels/right.rs` `arc_section` and `points_section`): an
// ellipse's arc (start, sweep and ratio) or a polygon's or star's point count and a star's ratio.
// What shows is the bridge's (`design/shape.rs`); the fields are number fields (`shape.<key>`),
// whose limits and units the bridge applies.

import { ChartPie, CircleDot, RotateCw, Star, Triangle, type LucideIcon } from "@/components/icons"

import type { Design } from "@/bridge"
import type { Bound } from "@/design-model/appearance"
import { NumberField, Row, Section, Sublabels } from "../fields"
import { BoundField } from "./Appearance"

/** A number field, or the variable it is bound to. */
function Field({ ids, field, value, bound, icon, label, suffix, percent }: {
  ids: string[]
  field: string
  value: number | null
  bound: Bound | null
  icon: LucideIcon
  label: string
  suffix: string
  percent?: boolean
}) {
  if (bound) return <BoundField ids={ids} field={field} lead={icon} label={label} bound={bound} />
  return <NumberField spec={{ ids, key: `shape.${field}`, percent }} value={value} lead={icon} label={label} suffix={suffix} />
}

export function Shape({ d }: { d: Design }) {
  const s = d.shape
  if (!s) return null
  const ids = d.ids
  if (s.arc) {
    const a = s.arc
    return (
      <Section title="Arc">
        <Sublabels a="Start" b="Sweep" />
        <Row>
          <Field ids={ids} field="arcStart" value={a.start} bound={a.startBound} icon={RotateCw} label="Arc start" suffix="°" />
          <Field ids={ids} field="arcSweep" value={a.sweep} bound={a.sweepBound} icon={ChartPie} label="Arc sweep" suffix="%" percent />
          <span />
        </Row>
        <Sublabels a="Ratio" />
        <Row>
          <Field ids={ids} field="arcInner" value={a.ratio} bound={a.ratioBound} icon={CircleDot} label="Arc ratio" suffix="%" percent />
          <span />
          <span />
        </Row>
      </Section>
    )
  }
  const p = s.points
  if (!p) return null
  return (
    <Section title={p.title}>
      <Sublabels a="Count" b={p.stars ? "Ratio" : undefined} />
      <Row>
        <NumberField spec={{ ids, key: "shape.pointCount" }} value={p.count} lead={Triangle} label="Count" />
        {p.stars ? <NumberField spec={{ ids, key: "shape.innerRadius", percent: true }} value={p.ratio} lead={Star} label="Ratio" suffix="%" /> : <span />}
        <span />
      </Row>
    </Section>
  )
}
