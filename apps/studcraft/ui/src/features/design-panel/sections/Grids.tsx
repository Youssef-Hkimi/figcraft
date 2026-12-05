// The design panel's Layout grid section (FigCraft's `crates/ui-egui/src/panels/right/effects.rs`
// `grids`, `grid_settings`): the frame's grids, the last first, each with its settings toggle, its
// type, show or hide and remove; rows drag to reorder. Open settings show the size (grids); count,
// type, width or height, margin or offset and gutter (columns and rows); and the colour. What shows
// is the bridge's (`design/grids.rs`); the new lists are built there (`act("grids", …)` and the
// `grids.<index>.<field>` number fields), adding, removing and moving are engine commands.

import { useState, type DragEvent, type ReactNode } from "react"
import { Eye, EyeOff, Grid3x3, Grip, LinkOff, Minus, Plus } from "@/components/icons"

import type { Design } from "@/bridge"
import type { Grid, GridAlign, Grids as G } from "@/design-model/grids"
import { act, IconButton, NumberField, Row, run, Section, Sublabels, Tip, useDraft } from "../fields"
import { Dropdown } from "./layout/parts"

/** The grid's colour: left half opaque, right half with its alpha over a checkerboard (FigCraft's
 * `paint_swatch`). FigCraft's grid swatch opens no colour picker; the hex and alpha edit it. */
function Swatch({ hex, alpha }: { hex: string; alpha: number }) {
  return (
    <span
      aria-hidden
      className="relative size-4 shrink-0 overflow-hidden rounded-[3px] ring-1 ring-border"
      style={{ background: "repeating-conic-gradient(var(--muted) 0 25%, var(--background) 0 50%) 0 0 / 8px 8px" }}
    >
      <span className="absolute inset-y-0 left-0 w-1/2" style={{ backgroundColor: `#${hex}` }} />
      <span className="absolute inset-y-0 right-0 w-1/2" style={{ backgroundColor: `#${hex}`, opacity: alpha / 100 }} />
    </span>
  )
}

/** The hex field: commits on Enter or leaving, Escape cancels; what doesn't read as a colour
 * changes nothing. */
function Hex({ hex, onCommit }: { hex: string; onCommit: (text: string) => void }) {
  const { text, setText, commit } = useDraft((typed) => {
    if (typed !== hex) onCommit(typed)
  })
  return (
    <input
      aria-label="Color hex"
      value={text ?? hex}
      onFocus={(e) => {
        setText(hex)
        e.currentTarget.select()
      }}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault()
          commit()
          e.currentTarget.blur()
        } else if (e.key === "Escape") {
          e.preventDefault()
          setText(null)
          e.currentTarget.blur()
        }
      }}
      className="h-6 w-20 min-w-0 rounded-[5px] bg-muted px-2 text-xs uppercase outline-none hover:ring-1 hover:ring-border focus:ring-1 focus:ring-ring/60"
    />
  )
}

const ALIGNS: GridAlign[] = ["stretch", "min", "center", "max"]

/** Grid `i`'s settings (FigCraft's `grid_settings`). */
function Settings({ ids, i, g }: { ids: string[]; i: number; g: Grid }) {
  const field = (name: string, value: number | null, label: string, empty?: string) => (
    <NumberField spec={{ ids, key: `grids.${i}.${name}` }} value={value} label={label} empty={empty} />
  )
  let body: ReactNode
  if (g.kind === "grid") {
    body = (
      <>
        <Sublabels a="Size" />
        <Row>
          {field("size", g.size, "Size")}
          <span />
          <span />
        </Row>
      </>
    )
  } else {
    const cols = g.kind === "columns"
    const names = cols ? ["Stretch", "Left", "Center", "Right"] : ["Stretch", "Top", "Center", "Bottom"]
    const span = cols ? "Width" : "Height"
    const gutter = (
      <>
        <Sublabels a="Gutter" />
        <Row>
          {field("gutter", g.gutter, "Gutter")}
          <span />
          <span />
        </Row>
      </>
    )
    body = (
      <>
        <Sublabels a="Count" b="Type" />
        <Row>
          {/* 0 is Auto for fixed-size bands; a stretched grid has at least one. */}
          {field("count", g.count, "Count", g.align === "stretch" ? "" : "Auto")}
          <Dropdown
            text={names[ALIGNS.indexOf(g.align)] ?? ""}
            name="Type"
            entries={ALIGNS.map((a, k) => ({ label: names[k], checked: a === g.align, onPick: () => void act("grids", "align", { ids, index: i, align: a }) }))}
          />
          <span />
        </Row>
        {g.align === "stretch" && (
          <>
            <Sublabels a={span} b="Margin" />
            <Row>
              {/* The frame, divided by the count: shown as Auto and not editable. */}
              <NumberField spec={{ ids, key: `grids.${i}.size` }} value={null} empty="Auto" label={span} disabled />
              {field("offset", g.offset, "Margin")}
              <span />
            </Row>
            {gutter}
          </>
        )}
        {g.align === "center" && (
          <>
            <Sublabels a={span} b="Gutter" />
            <Row>
              {field("size", g.size, span)}
              {field("gutter", g.gutter, "Gutter")}
              <span />
            </Row>
          </>
        )}
        {(g.align === "min" || g.align === "max") && (
          <>
            <Sublabels a={span} b="Offset" />
            <Row>
              {field("size", g.size, span)}
              {field("offset", g.offset, "Offset")}
              <span />
            </Row>
            {gutter}
          </>
        )}
      </>
    )
  }
  return (
    <>
      {body}
      <Sublabels a="Color" />
      <div className="flex h-8 items-center gap-2 pr-2 pl-4">
        <Swatch hex={g.hex} alpha={g.alpha} />
        <Hex hex={g.hex} onCommit={(hex) => void act("grids", "hex", { ids, index: i, hex })} />
        <div className="w-14">
          <NumberField spec={{ ids, key: `grids.${i}.alpha`, scale: 100, percent: true, min: 0, max: 100 }} value={g.alpha} suffix="%" label="Color opacity" />
        </div>
      </div>
    </>
  )
}

const KINDS: [string, string][] = [
  ["Grid", "grid"],
  ["Columns", "columns"],
  ["Rows", "rows"],
]

/** Open settings follow their grids when one is removed or moved. */
function removed(open: Set<number>, i: number): Set<number> {
  return new Set([...open].filter((k) => k !== i).map((k) => (k > i ? k - 1 : k)))
}
function moved(open: Set<number>, from: number, to: number): Set<number> {
  return new Set(
    [...open].map((k) => {
      if (k === from) return to
      if (from < to && k > from && k <= to) return k - 1
      if (to < from && k >= to && k < from) return k + 1
      return k
    }),
  )
}

function GridList({ ids, g }: { ids: string[]; g: G }) {
  const [open, setOpen] = useState<Set<number>>(new Set())
  const [dragging, setDragging] = useState<number | null>(null)
  const list = g.list
  const header = (
    <>
      <Tip tip="Styles: grid styles are not in StudCraft yet">
        <button
          type="button"
          aria-label="Styles: grid styles are not in StudCraft yet"
          aria-disabled
          className="grid size-6 place-items-center rounded-[5px] text-muted-foreground/50 outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Grip className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      </Tip>
      <IconButton icon={Plus} tip="Add layout grid" onClick={() => void run("grid.add", { ids })} />
    </>
  )
  const drop = (to: number) => (e: DragEvent) => {
    e.preventDefault()
    if (dragging === null || dragging === to) return
    void run("grid.move", { ids, from: dragging, to })
    setOpen(moved(open, dragging, to))
    setDragging(null)
  }
  return (
    <Section title="Layout grid" dim={g.empty} buttons={header}>
      {g.style !== null && (
        <div className="flex h-8 items-center gap-1 pr-2 pl-4">
          <Tip tip="Changing a grid style is not in StudCraft yet">
            <span aria-disabled className="flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-[5px] px-1.5 text-xs">
              <Grip className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
              <span className="truncate">{g.style}</span>
            </span>
          </Tip>
          <IconButton icon={LinkOff} tip="Detach style" onClick={() => void run("style.detach", { ids, which: "grid" })} />
        </div>
      )}
      {list &&
        list
          .map((grid, i) => ({ grid, i }))
          .reverse()
          .map(({ grid, i }) => (
            <div key={i} onDragOver={(e) => dragging !== null && e.preventDefault()} onDrop={drop(i)}>
              <div
                draggable
                onDragStart={(e) => {
                  e.dataTransfer.effectAllowed = "move"
                  setDragging(i)
                }}
                onDragEnd={() => setDragging(null)}
                className="flex h-8 items-center gap-1 pr-2 pl-4"
              >
                <IconButton
                  icon={Grid3x3}
                  tip="Layout grid settings"
                  on={open.has(i)}
                  onClick={() => setOpen(open.has(i) ? new Set([...open].filter((k) => k !== i)) : new Set([...open, i]))}
                />
                <Dropdown
                  className="flex-1"
                  text={grid.label}
                  name="Layout grid type"
                  entries={KINDS.map(([label, kind]) => ({ label, onPick: () => void act("grids", "kind", { ids, index: i, kind }) }))}
                />
                <IconButton icon={grid.visible ? Eye : EyeOff} tip="Toggle" onClick={() => void act("grids", "toggle", { ids, index: i })} />
                <IconButton
                  icon={Minus}
                  tip="Remove"
                  onClick={() => {
                    void run("grid.remove", { ids, index: i })
                    setOpen(removed(open, i))
                  }}
                />
              </div>
              {open.has(i) && <Settings ids={ids} i={i} g={grid} />}
            </div>
          ))}
    </Section>
  )
}

export function Grids({ d }: { d: Design }) {
  if (!d.grids) return null
  return <GridList ids={d.ids} g={d.grids} />
}
