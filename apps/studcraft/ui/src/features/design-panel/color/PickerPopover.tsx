// A swatch that opens the colour picker in a popover beside the design panel (FigCraft's
// `colorpicker::show` in its shared popover, titled "Custom", `beside_design_panel`). The picker's
// model is asked for when it opens and again whenever `revision` changes; when the lookup answers
// nothing (its layers aren't selected any more) it closes, as FigCraft's does.

import { useEffect, useEffectEvent, useRef, useState } from "react"
import { Popover } from "@base-ui/react/popover"
import { X } from "@/components/icons"

import type { PaintEdit, PaintView, Phase, Picker } from "@/design-model/paints"
import { Tip } from "../fields"
import { ColorPicker } from "./ColorPicker"
import type { ImageActions } from "./PaintControls"
import { Swatch } from "./Swatch"

export interface PickerPopoverProps {
  /** What the swatch shows. */
  paint: PaintView | null
  /** The swatch's name ("Edit colour"). */
  label: string
  open: boolean
  onOpenChange: (open: boolean) => void
  /** The picker's model (a section's lookup act); null closes it. */
  load: () => Promise<Picker | null>
  /** Anything that changes when the model should be asked for again (the design panel's model). */
  revision: unknown
  /** The layers the picker's number fields edit. */
  ids: string[]
  onEdit: (edit: PaintEdit, phase: Phase) => Promise<unknown>
  /** The picker closed: a drag it held open lands (`act("paints", "close")`). */
  onClose?: () => void
  image?: ImageActions
}

/** Where the picker opens: 8 points left of the design panel, level with the swatch. */
function besidePanel(el: HTMLElement | null) {
  const panel = el?.closest("aside")?.getBoundingClientRect()
  const r = el?.getBoundingClientRect()
  if (!panel || !r) return el
  return { getBoundingClientRect: () => DOMRect.fromRect({ x: panel.left - 8, y: r.top, width: 0, height: r.height }) }
}

export function PickerPopover({ paint, label, open, onOpenChange, load, revision, ids, onEdit, onClose, image }: PickerPopoverProps) {
  const [model, setModel] = useState<Picker | null>(null)
  const trigger = useRef<HTMLButtonElement>(null)
  const reload = useEffectEvent((isLive: () => boolean) => {
    void load().then((m) => {
      if (!isLive()) return
      if (m) setModel(m)
      else onOpenChange(false)
    })
  })
  useEffect(() => {
    if (!open) return
    let live = true
    reload(() => live)
    return () => {
      live = false
    }
  }, [open, revision])
  return (
    <Popover.Root
      open={open}
      onOpenChange={(o) => {
        onOpenChange(o)
        if (!o) onClose?.()
      }}
    >
      <Tip tip="Edit colour">
        <Popover.Trigger
          ref={trigger}
          render={
            <button
              type="button"
              aria-label={`${label}${paint ? `: ${paint.label}` : ""}`}
              className="grid size-5 shrink-0 place-items-center rounded-[3px] outline-none focus-visible:ring-2 focus-visible:ring-ring"
            />
          }
        >
          <Swatch paint={paint} />
        </Popover.Trigger>
      </Tip>
      <Popover.Portal>
        <Popover.Positioner className="isolate z-50" side="left" align="start" sideOffset={0} anchor={() => besidePanel(trigger.current)} collisionPadding={8}>
          <Popover.Popup
            aria-label="Color picker"
            className="max-h-(--available-height) w-60 overflow-y-auto rounded-xl bg-popover text-popover-foreground shadow-lg ring-1 ring-foreground/10 outline-none"
          >
            <div className="flex h-10 items-center pr-2 pl-4">
              <Popover.Title className="text-xs font-semibold">Custom</Popover.Title>
              <Popover.Close
                aria-label="Close"
                className="ml-auto grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
              >
                <X className="size-(--icon-dense)" strokeWidth={1.5} />
              </Popover.Close>
            </div>
            {model && <ColorPicker picker={model} ids={ids} onEdit={onEdit} image={image} />}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}
