// The design panel's Layout section (FigCraft's `crates/ui-egui/src/panels/layout_panel.rs`
// `layout_section`): the header's add or remove auto layout, then direction, dimensions and
// sizing, alignment and gap, padding, a grid's counts and tracks, the selection's spacing
// (`canvas/selection_spacing.rs` `panel`), a grid child's cell and clip content. What shows is the
// bridge's (`design/layout.rs`); edits go through `../fields` (`run`, `setProps`, `act("layout", …)`)
// and its number fields (`layout.<key>`).

import { useState } from "react"
import { AlignHorizontalDistributeCenter, AlignVerticalSpaceAround, Minus, Plus, RotateCcw } from "@/components/icons"

import type { Design } from "@/bridge"
import type { Cell, CellAlign, Spacing } from "@/design-model/layout"
import { IconButton, NumberField, Row, run, Section, setProps, Sublabels } from "../fields"
import { Alignment, Direction, Padding, Tracks } from "./layout/AutoRows"
import { Dimensions } from "./layout/Dimensions"
import { Checkbox, Dropdown, Greyed } from "./layout/parts"

/** The gaps between the selected layers (FigCraft's `selection_spacing::panel`). */
function SelectionSpacing({ ids, s }: { ids: string[]; s: Spacing }) {
  const axes = [
    s.horizontal && <NumberField key="h" spec={{ ids, key: "layout.spacingH" }} value={s.horizontal.value} lead={AlignHorizontalDistributeCenter} label="Horizontal spacing" />,
    s.vertical && <NumberField key="v" spec={{ ids, key: "layout.spacingV" }} value={s.vertical.value} lead={AlignVerticalSpaceAround} label="Vertical spacing" />,
  ].filter(Boolean)
  return (
    <>
      <Sublabels a="Spacing" />
      <Row>
        {axes}
        {axes.length < 2 && <span />}
        <span />
      </Row>
    </>
  )
}

const H_ALIGN: [CellAlign, string][] = [
  ["auto", "Auto"],
  ["min", "Left"],
  ["center", "Center"],
  ["max", "Right"],
]
const V_ALIGN: [CellAlign, string][] = [
  ["auto", "Auto"],
  ["min", "Top"],
  ["center", "Center"],
  ["max", "Bottom"],
]

/** A grid child's cell (one layer: column and row from 1; Place automatically resets them), its
 * spans and its alignment in the cell, where Auto follows the frame's (FigCraft's `grid_cell`). */
function GridCell({ ids, c, why }: { ids: string[]; c: Cell; why: string | null }) {
  const align = (key: "gridAlignH" | "gridAlignV", name: string, value: CellAlign | null, options: [CellAlign, string][]) => (
    <Dropdown
      text={options.find(([v]) => v === value)?.[1] ?? "Mixed"}
      muted={value === null}
      name={name}
      entries={options.map(([v, label]) => ({ label, onPick: () => void setProps(ids, { [key]: v === "auto" ? null : v }) }))}
    />
  )
  return (
    <Greyed why={why}>
      {c.at && (
        <>
          <Sublabels a="Column" b="Row" />
          <Row>
            <NumberField spec={{ ids, key: "layout.cellColumn", min: 1 }} value={c.at.column} label="Column" />
            <NumberField spec={{ ids, key: "layout.cellRow", min: 1 }} value={c.at.row} label="Row" />
            {c.at.anchored ? <IconButton icon={RotateCcw} tip="Place automatically" onClick={() => void setProps(ids, { gridColumn: null, gridRow: null })} /> : <span />}
          </Row>
        </>
      )}
      <Sublabels a="Column span" b="Row span" />
      <Row>
        <NumberField spec={{ ids, key: "layout.gridColumnSpan", min: 1 }} value={c.columnSpan} label="Column span" />
        <NumberField spec={{ ids, key: "layout.gridRowSpan", min: 1 }} value={c.rowSpan} label="Row span" />
        <span />
      </Row>
      <Sublabels a="Horizontal align" b="Vertical align" />
      <Row>
        {align("gridAlignH", "Horizontal align", c.alignH, H_ALIGN)}
        {align("gridAlignV", "Vertical align", c.alignV, V_ALIGN)}
        <span />
      </Row>
    </Greyed>
  )
}

export function Layout({ d }: { d: Design }) {
  // Individual padding stays on across selections, as FigCraft's does.
  const [individual, setIndividual] = useState(false)
  const l = d.layout
  if (!l) return null
  const ids = d.ids
  const b = l.button
  const buttons = b && <IconButton icon={b.add ? Plus : Minus} tip={b.tip} onClick={() => void run(b.add ? "layout.add" : "layout.remove", { ids })} />
  const a = l.auto
  return (
    <Section title={l.title} buttons={buttons}>
      {a && <Direction ids={ids} a={a} why={l.instanceWhy} />}
      <Dimensions ids={ids} dm={l.dimensions} />
      {a && (
        <>
          <Alignment ids={ids} a={a} instanceWhy={l.instanceWhy} />
          <Padding ids={ids} a={a} individual={individual} setIndividual={setIndividual} />
          {a.tracks && <Tracks ids={ids} columns={a.tracks.columns} rows={a.tracks.rows} why={l.instanceWhy} />}
        </>
      )}
      {l.spacing && <SelectionSpacing ids={ids} s={l.spacing} />}
      {l.cell && <GridCell ids={ids} c={l.cell} why={l.nestedWhy} />}
      {l.clip !== null && (
        <Row>
          <div className="col-span-3">
            <Checkbox checked={l.clip} label="Clip content" onToggle={() => void setProps(ids, { clip: !l.clip })} />
          </div>
        </Row>
      )}
    </Section>
  )
}
