// The design panel's Selection colors section (FigCraft's `panels/selection_colors.rs` `section`):
// the colours the selection and what it contains use, one row each, at most 240 high (it scrolls).
// A row's swatch opens the colour picker for every paint that uses the colour (paint types, blend
// and gradients included), its hex or opacity changes them all at once; a linked row shows its
// style's or variable's name (a click opens the picker) and a Detach button; its Color styles
// button applies a style to those paints or makes one from them; the last button selects the
// layers that use the colour. What shows is the bridge's (`design/selection_colors.rs`); a row's
// `slots` names the paints and goes back with every edit.

import { useEffect, useRef, useState } from "react"
import { Grip, LinkOff, SquareMousePointer } from "@/components/icons"

import type { Design } from "@/bridge"
import type { PaintEdit, Phase, Picker, StyleRow } from "@/design-model/paints"
import type { SelectionColorRow } from "@/design-model/selection-colors"
import { HexField, PickerPopover } from "../color"
import { act, IconButton, NumberField, Section, Tip } from "../fields"
import { StylePicker } from "./Effects"

/** The row whose picker is open: its paints and the selection it opened on (FigCraft's
 * `PickerTarget::SelectionColor`, whose targets stay as they were). */
interface OpenPicker {
  slots: string
  selection: string[]
}

function ColorRowView({
  ids,
  row,
  revision,
  open,
  setOpen,
  params,
}: {
  ids: string[]
  row: SelectionColorRow
  revision: unknown
  open: boolean
  setOpen: (open: boolean) => void
  /** What the picker's lookup and edits send: the open picker's slots and selection. */
  params: Record<string, unknown>
}) {
  const slots = row.slots
  const p = row.paint
  return (
    <div role="listitem" aria-label={`Color ${row.name ?? p.label}`} className="flex h-8 items-center gap-2 pr-2 pl-4">
      <div className="flex h-6 min-w-0 flex-1 items-center gap-2 rounded-[5px] bg-muted pl-0.5 hover:ring-1 hover:ring-border">
        <PickerPopover
          paint={p}
          label="Edit colour"
          open={open}
          onOpenChange={setOpen}
          load={() => act("selection_colors", "picker", params) as Promise<Picker | null>}
          revision={revision}
          ids={ids}
          onEdit={(edit: PaintEdit, phase: Phase) => act("selection_colors", "edit", { ...params, edit, phase })}
          onClose={() => void act("selection_colors", "close")}
        />
        {row.name ? (
          // FigCraft: the linked style's or variable's name, or "Gradient"; a click opens the picker.
          <Tip tip={row.name}>
            <button
              type="button"
              aria-label={`${row.name}: Edit colour`}
              onClick={() => setOpen(true)}
              className="h-6 min-w-0 flex-1 truncate text-left text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              {row.name}
            </button>
          </Tip>
        ) : (
          <HexField value={p.color?.hex ?? p.label} label="Color" className="flex-1" onCommit={(text) => void act("selection_colors", "hex", { slots, text })} />
        )}
        {/* FigCraft draws the opacity inside the colour's field, at its right end. */}
        <span aria-hidden className="h-4 w-px shrink-0 bg-background" />
        <div className="w-12 shrink-0">
          <NumberField spec={{ ids, key: `selection_colors.${slots}.opacity`, percent: true, min: 0, max: 100 }} value={p.opacity} suffix="%" label="Opacity" />
        </div>
      </div>
      <div className="flex shrink-0 gap-1">
        <StylePicker
          title="Color styles"
          tip="Color styles"
          trigger={
            <button
              type="button"
              aria-label="Color styles"
              className="grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            >
              <Grip className="size-(--icon-dense)" strokeWidth={1.5} />
            </button>
          }
          load={async () => ((await act("paints", "styles")) as StyleRow[] | undefined) ?? []}
          revision={revision}
          current={null}
          onPick={(style) => void act("selection_colors", "applyStyle", { slots, style })}
          onCreate={() => void act("selection_colors", "createStyle", { slots })}
        />
        {row.detach && <IconButton icon={LinkOff} tip={row.detach} onClick={() => void act("selection_colors", "detach", { slots })} />}
        <IconButton icon={SquareMousePointer} tip="Select layers with this color" onClick={() => void act("selection_colors", "select", { slots })} />
      </div>
    </div>
  )
}

export function SelectionColors({ d }: { d: Design }) {
  const [picker, setPicker] = useState<OpenPicker | null>(null)
  const sc = d.selectionColors
  // The open picker's row went (its colour became another's, or the section hid): the picker
  // closes with it, and a drag it held lands.
  const present = !!picker && !!sc?.rows.some((r) => r.slots === picker.slots)
  if (picker && !present) setPicker(null)
  const shown = useRef(false)
  useEffect(() => {
    if (shown.current && !present) void act("selection_colors", "close")
    shown.current = present
  }, [present])
  if (!sc) return null
  const ids = d.ids
  return (
    <Section title="Selection colors">
      <div role="list" aria-label="Selection colors" className="max-h-60 overflow-y-auto">
        {sc.rows.map((row) => {
          const open = picker?.slots === row.slots
          const params = { slots: row.slots, selection: open ? picker.selection : ids }
          return (
            <ColorRowView
              key={row.slots}
              ids={ids}
              row={row}
              revision={sc}
              open={open}
              setOpen={(o) => setPicker(o ? { slots: row.slots, selection: ids } : null)}
              params={params}
            />
          )
        })}
      </div>
    </Section>
  )
}
