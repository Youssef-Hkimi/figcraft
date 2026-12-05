// The rows of a common auto layout (FigCraft's `layout_panel.rs` `direction`, `alignment`,
// `spacing`, `padding_field` and `tracks`): direction and wrap, the alignment picker with the gap
// and its mode (a grid's column and row gaps), padding (a pair or each side), the gap between
// wrapped lines, a grid's counts and its track sizes. What shows is the bridge's
// (`design/layout.rs` `auto`); a picker click is its `alignCell` action.

import { useState, type ReactNode } from "react"
import {
  AlignHorizontalSpaceAround,
  AlignVerticalSpaceAround,
  ChevronsLeftRight,
  ChevronsRightLeft,
  LayoutGrid,
  StretchHorizontal,
  StretchVertical,
  PanelBottom,
  PanelLeft,
  PanelLeftRightDashed,
  PanelRight,
  PanelTop,
  PanelTopBottomDashed,
  RulerDimensionLine,
  Scan,
  TextWrap,
  type LucideIcon,
} from "@/components/icons"

import type { Auto, MainAlign, Sizing, Track } from "@/design-model/layout"
import { cn } from "@/lib/utils"
import { act, IconButton, NumberField, type NumberSpec, Row, run, setProps, Sublabels } from "../../fields"
import { Dropdown, Greyed, Switcher } from "./parts"
import { Settings } from "./Settings"

export function Direction({ ids, a, why }: { ids: string[]; a: Auto; why: string | null }) {
  const grid = a.mode === "grid"
  // Wrap carries over between the flows: rows of a horizontal one, columns of a vertical one.
  const mode = (m: string) => () => void setProps(ids, { layout: m })
  return (
    <Greyed why={why}>
      <Row>
        <Switcher
          className={grid ? "col-span-3" : "col-span-2"}
          active={["vertical", "horizontal", "grid"].indexOf(a.mode)}
          items={[
            { icon: StretchHorizontal, tip: "Vertical", onPick: mode("vertical") },
            { icon: StretchVertical, tip: "Horizontal", onPick: mode("horizontal") },
            { icon: LayoutGrid, tip: "Grid", onPick: mode("grid") },
          ]}
        />
        {!grid && <IconButton icon={TextWrap} tip="Wrap" on={a.wrap} onClick={() => void setProps(ids, { wrap: !a.wrap })} />}
      </Row>
    </Greyed>
  )
}

const ROWS = ["top", "center", "bottom"]
const COLS = ["left", "center", "right"]

/** The 3×3 alignment picker: a click aligns at a cell, a double-click switches between an auto gap
 * and the cell (the bridge works out what each sets). */
function Picker({ ids, a }: { ids: string[]; a: Auto }) {
  return (
    <div role="group" aria-label="Alignment" className="row-span-2 grid h-16 w-[72px] grid-cols-3 grid-rows-3 rounded-[5px] bg-muted">
      {a.cells.map((on, k) => {
        const [xi, yi] = [k % 3, Math.floor(k / 3)]
        const name = ROWS[yi] === "center" && COLS[xi] === "center" ? "Align center" : `Align ${ROWS[yi]} ${COLS[xi]}`
        return (
          <button
            key={k}
            type="button"
            aria-label={name}
            aria-pressed={on}
            onClick={(e) => void act("layout", "alignCell", { ids, x: xi, y: yi, double: e.detail === 2 })}
            className="group grid place-items-center rounded-[4px] outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            {on ? (
              <span className={cn("rounded-[1px] bg-primary", a.horizontal ? "h-3 w-1" : "h-1 w-3")} />
            ) : (
              <span className="size-[3px] rounded-full bg-muted-foreground group-hover:size-[5px] group-hover:bg-primary" />
            )}
          </button>
        )
      })}
    </div>
  )
}

const GAP_MODE: Partial<Record<MainAlign, string>> = { spaceBetween: "Space between", spaceAround: "Space around", spaceEvenly: "Space evenly" }

/** The alignment picker with, to its right, the gap and its mode (FigCraft's `alignment`). */
export function Alignment({ ids, a, instanceWhy }: { ids: string[]; a: Auto; instanceWhy: string | null }) {
  const settings = <Settings key={ids.join()} ids={ids} a={a} instanceWhy={instanceWhy} />
  let right: ReactNode
  if (a.mode === "grid") {
    // A grid: the gap between columns and between rows.
    right = (
      <>
        <NumberField spec={{ ids, key: "layout.columnGap", min: 0 }} value={a.columnGap} lead={AlignHorizontalSpaceAround} label="Column gap" />
        <span />
        <NumberField spec={{ ids, key: "layout.rowGap", min: 0 }} value={a.rowGap} lead={AlignVerticalSpaceAround} label="Row gap" />
        {settings}
      </>
    )
  } else {
    const text = GAP_MODE[a.mainAlign] ?? "Fixed gap"
    const modes: [string, string][] = [
      ["Fixed", "min"],
      ["Auto (space between)", "spaceBetween"],
      ["Auto (space evenly)", "spaceEvenly"],
      ["Auto (space around)", "spaceAround"],
    ]
    right = (
      <>
        <NumberField
          spec={{ ids, key: "layout.gap" }}
          value={a.gap}
          empty="Auto"
          lead={a.mode === "vertical" ? AlignVerticalSpaceAround : AlignHorizontalSpaceAround}
          label="Gap between items"
        />
        {settings}
        <Dropdown text={text} name="Auto gap" entries={modes.map(([label, v]) => ({ label, onPick: () => void setProps(ids, { mainAlign: v }) }))} />
        <span />
      </>
    )
  }
  return (
    <div className="grid grid-cols-[72px_1fr_24px] grid-rows-[32px_32px] items-start gap-x-2 pt-1.5 pr-2 pb-1.5 pl-4">
      <Picker ids={ids} a={a} />
      {right}
    </div>
  )
}

/** A padding field: a value typed after a Ctrl/Cmd-click goes to all four sides (FigCraft's
 * `padding_field`); otherwise to the field's own side or pair. */
function PaddingField({ ids, k, value, lead, label }: { ids: string[]; k: string; value: number | null; lead: LucideIcon; label: string }) {
  const [all, setAll] = useState(false)
  const spec: NumberSpec = { ids, key: all ? "layout.padding" : `layout.${k}`, min: 0 }
  return (
    <div
      className="min-w-0"
      onPointerDownCapture={(e) => {
        if (e.target instanceof HTMLInputElement) setAll(e.ctrlKey || e.metaKey)
      }}
      onBlur={() => setAll(false)}
    >
      <NumberField spec={spec} value={value} lead={lead} label={label} />
    </div>
  )
}

/** Padding (a pair, or one field per side with Individual padding on), the gap between wrapped
 * lines and a grid's counts (FigCraft's `spacing`). */
export function Padding({ ids, a, individual, setIndividual }: { ids: string[]; a: Auto; individual: boolean; setIndividual: (on: boolean) => void }) {
  const [pt, pr, pb, pl] = a.padding
  const toggle = <IconButton icon={Scan} tip="Individual padding" on={individual} onClick={() => setIndividual(!individual)} />
  const wg = a.wrapGap
  const wrapName = wg?.vertical ? "Column gap" : "Row gap"
  const wrapText = wg?.spread ? "Space between" : "Fixed gap"
  return (
    <>
      {individual ? (
        <>
          <Row>
            <PaddingField ids={ids} k="paddingLeft" value={pl} lead={PanelLeft} label="Left padding" />
            <PaddingField ids={ids} k="paddingTop" value={pt} lead={PanelTop} label="Top padding" />
            {toggle}
          </Row>
          <Row>
            <PaddingField ids={ids} k="paddingRight" value={pr} lead={PanelRight} label="Right padding" />
            <PaddingField ids={ids} k="paddingBottom" value={pb} lead={PanelBottom} label="Bottom padding" />
            <span />
          </Row>
        </>
      ) : (
        <Row>
          <PaddingField ids={ids} k="paddingHorizontal" value={a.paddingH} lead={PanelLeftRightDashed} label="Horizontal padding" />
          <PaddingField ids={ids} k="paddingVertical" value={a.paddingV} lead={PanelTopBottomDashed} label="Vertical padding" />
          {toggle}
        </Row>
      )}
      {wg && (
        <>
          <Sublabels a={wrapName} />
          <Row>
            {/* A typed gap is a fixed gap. */}
            <NumberField
              spec={{ ids, key: "layout.crossGap", min: 0 }}
              value={wg.value}
              empty="Auto"
              lead={wg.vertical ? AlignHorizontalSpaceAround : AlignVerticalSpaceAround}
              label={wg.vertical ? "Gap between columns" : "Gap between rows"}
            />
            <Dropdown
              text={wrapText}
              name={wrapName}
              entries={[
                { label: "Fixed", onPick: () => void setProps(ids, { contentAlign: "auto" }) },
                { label: "Auto (space between)", onPick: () => void setProps(ids, { contentAlign: "spaceBetween" }) },
              ]}
            />
            <span />
          </Row>
        </>
      )}
      {a.mode === "grid" && (
        <>
          <Sublabels a="Columns" b="Rows" />
          <Row>
            <NumberField spec={{ ids, key: "layout.gridColumns", min: 1 }} value={a.gridColumns} label="Columns" />
            <NumberField spec={{ ids, key: "layout.gridRows", min: 1 }} value={a.gridRows} label="Rows" />
            <span />
          </Row>
        </>
      )}
    </>
  )
}

const TRACK: Record<Sizing, [string, LucideIcon]> = { fixed: ["Fixed", RulerDimensionLine], hug: ["Hug", ChevronsRightLeft], fill: ["Fill", ChevronsLeftRight] }

/** A single grid frame's track sizes: one row per column and per row with its size and sizing
 * (FigCraft's `tracks`). Fill tracks edit their fractions, fixed and hug ones a size in pixels. */
export function Tracks({ ids, columns, rows, why }: { ids: string[]; columns: Track[]; rows: Track[]; why: string | null }) {
  const axis = (name: "columns" | "rows", list: Track[]) => (
    <>
      <Sublabels a={name === "columns" ? "Column sizes" : "Row sizes"} />
      {list.map((t, i) => {
        const [text, icon] = TRACK[t.sizing]
        const which = `${name === "columns" ? "Column" : "Row"} ${i + 1}`
        const set = (sizing: string) => () => void run("layout.setTrack", { ids, axis: name, index: i, sizing })
        return (
          <Row key={`${name}${i}`}>
            <NumberField
              spec={{ ids, key: `layout.track.${name}.${i}`, step: t.fr ? 0.1 : 1, min: 0 }}
              value={t.value}
              lead={String(i + 1)}
              suffix={t.fr ? "fr" : ""}
              label={`${which} size`}
            />
            <Dropdown
              text={text}
              name={`${which} sizing`}
              icon={icon}
              entries={[
                { label: "Fixed", onPick: set("fixed") },
                { label: "Hug contents", onPick: set("hug") },
                { label: "Fill (fr)", onPick: set("fill") },
              ]}
            />
            <span />
          </Row>
        )
      })}
    </>
  )
  return (
    <Greyed why={why}>
      {axis("columns", columns)}
      {axis("rows", rows)}
    </Greyed>
  )
}
