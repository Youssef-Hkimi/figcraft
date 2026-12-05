// Width and height with the proportion lock, the sizing row (Fixed, Hug, Fill) and the min and max
// rows (FigCraft's `layout_panel.rs` `dimensions`, `limit_row`). What shows is the bridge's
// (`design/layout.rs` `dimensions`).

import { ChevronsDownUp, ChevronsLeftRight, ChevronsRightLeft, ChevronsUpDown, LinkHorizontal, LinkHorizontalOff, Minus, RulerDimensionLine, type LucideIcon } from "@/components/icons"

import type { Dimensions as D, Sizing, SizingAxis } from "@/design-model/layout"
import { IconButton, NumberField, Row, setProps, Sublabels } from "../../fields"
import { AddSlot, Dropdown, type Entry, Greyed, WideLead } from "./parts"

/** One axis' prop names and words (FigCraft's `AXES`). */
const AXES = [
  {
    sizing: "sizingH",
    min: "minWidth",
    max: "maxWidth",
    name: "width",
    minLead: "Min W",
    maxLead: "Max W",
    icons: { fixed: RulerDimensionLine, hug: ChevronsRightLeft, fill: ChevronsLeftRight } as Record<Sizing, LucideIcon>,
  },
  {
    sizing: "sizingV",
    min: "minHeight",
    max: "maxHeight",
    name: "height",
    minLead: "Min H",
    maxLead: "Max H",
    icons: { fixed: RulerDimensionLine, hug: ChevronsDownUp, fill: ChevronsUpDown } as Record<Sizing, LucideIcon>,
  },
] as const

/** A sizing mode's name in the panel ("Fill" is the sizing, not the paint). */
const SIZING_NAME: Record<Sizing, string> = { fixed: "Fixed", hug: "Hug", fill: "Fill" }

function SizingMenu({ ids, s, ax }: { ids: string[]; s: SizingAxis; ax: (typeof AXES)[number] }) {
  const entries: Entry[] = [{ label: "Fixed", onPick: () => void setProps(ids, { [ax.sizing]: "fixed" }) }]
  if (s.hug) entries.push({ label: "Hug contents", onPick: () => void setProps(ids, { [ax.sizing]: "hug" }) })
  if (s.fill) entries.push({ label: "Fill container", onPick: () => void setProps(ids, { [ax.sizing]: "fill" }) })
  if (s.addMin || s.addMax || s.remove) entries.push("separator")
  if (s.addMin) entries.push({ label: `Add min ${ax.name}`, onPick: () => void setProps(ids, { [ax.min]: s.current }) })
  if (s.addMax) entries.push({ label: `Add max ${ax.name}`, onPick: () => void setProps(ids, { [ax.max]: s.current }) })
  if (s.remove) entries.push({ label: "Remove min and max", onPick: () => void setProps(ids, { [ax.min]: null, [ax.max]: null }) })
  const icon = s.sizing ? ax.icons[s.sizing] : RulerDimensionLine
  // Limits set: tick marks on the sizing icon's ends.
  const mark = s.limited && (
    <>
      <span aria-hidden className="absolute top-0.5 -left-0.5 h-2.5 w-px bg-muted-foreground" />
      <span aria-hidden className="absolute top-0.5 -right-0.5 h-2.5 w-px bg-muted-foreground" />
    </>
  )
  return (
    <Dropdown
      text={s.sizing ? SIZING_NAME[s.sizing] : "Mixed"}
      muted={!s.sizing}
      name={`${ax.name} sizing${s.limited ? " (with min or max)" : ""}`}
      icon={icon}
      mark={mark}
      entries={entries}
    />
  )
}

/** The min and max of one axis: min in the first column, max in the second, an empty slot offers
 * to add the missing one; the button removes both. */
function LimitRow({ ids, s, ax }: { ids: string[]; s: SizingAxis; ax: (typeof AXES)[number] }) {
  const l = s.limits
  if (!l) return null
  const slot = (has: boolean, value: number | null, key: string, lead: string, which: string) =>
    has ? (
      <WideLead>
        <NumberField spec={{ ids, key: `layout.${key}`, min: 0 }} value={value} lead={lead} label={`${which} ${ax.name}`} />
      </WideLead>
    ) : (
      <AddSlot label={lead} tip={`Add ${which.toLowerCase()} ${ax.name}`} onClick={() => void setProps(ids, { [key]: s.current })} />
    )
  return (
    <Row>
      {slot(l.hasMin, l.min, ax.min, ax.minLead, "Min")}
      {slot(l.hasMax, l.max, ax.max, ax.maxLead, "Max")}
      <IconButton icon={Minus} tip={`Remove min and max ${ax.name}`} onClick={() => void setProps(ids, { [ax.min]: null, [ax.max]: null })} />
    </Row>
  )
}

export function Dimensions({ ids, dm }: { ids: string[]; dm: D }) {
  const lock = (
    <IconButton
      icon={dm.locked ? LinkHorizontal : LinkHorizontalOff}
      on={dm.locked}
      tip="Constrain proportions"
      onClick={() => void setProps(ids, { constrainProportions: !dm.locked })}
    />
  )
  return (
    <>
      <Sublabels a="Dimensions" />
      <Row>
        <NumberField spec={{ ids, key: "layout.width", min: 0 }} value={dm.width} lead="W" label="Width" />
        <NumberField spec={{ ids, key: "layout.height", min: 0 }} value={dm.height} lead="H" label="Height" />
        <Greyed why={dm.lockWhy}>{lock}</Greyed>
      </Row>
      {dm.sizing && (
        <>
          <Row>
            <SizingMenu ids={ids} s={dm.sizing[0]} ax={AXES[0]} />
            <SizingMenu ids={ids} s={dm.sizing[1]} ax={AXES[1]} />
            <span />
          </Row>
          <LimitRow ids={ids} s={dm.sizing[0]} ax={AXES[0]} />
          <LimitRow ids={ids} s={dm.sizing[1]} ax={AXES[1]} />
        </>
      )}
    </>
  )
}
