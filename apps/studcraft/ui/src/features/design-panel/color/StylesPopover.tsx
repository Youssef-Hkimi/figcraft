// The colour styles picker a Fill or Stroke section's Styles button (or its style chip) opens
// (FigCraft's `widgets/style_picker.rs` for a paint slot): search, this file's colour styles as a
// list, click to apply (`style.apply`), + to make one from the first layer's paints. Library styles,
// colour variables, folders, the grid view and editing a style are not in StudCraft yet.

import { useEffect, useEffectEvent, useState, type ReactElement } from "react"
import { Popover } from "@base-ui/react/popover"
import { Plus, X } from "@/components/icons"

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { StyleRow } from "@/design-model/paints"
import { cn } from "@/lib/utils"
import { act, run, Tip } from "../fields"
import { Swatch } from "./Swatch"

export function StylesPopover({
  ids,
  fills,
  current,
  revision,
  trigger,
  tip,
}: {
  ids: string[]
  fills: boolean
  /** The style the layers use now. */
  current: string | null
  revision: unknown
  /** The button that opens it (a plain `<button>` element: it is rendered as the trigger). */
  trigger: ReactElement
  /** The button's tooltip. */
  tip?: string
}) {
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState("")
  const [styles, setStyles] = useState<StyleRow[]>([])
  const reload = useEffectEvent((isLive: () => boolean) => {
    void act("paints", "styles").then((s) => isLive() && Array.isArray(s) && setStyles(s as StyleRow[]))
  })
  useEffect(() => {
    if (!open) return
    let live = true
    reload(() => live)
    return () => {
      live = false
    }
  }, [open, revision])
  const q = query.trim().toLowerCase()
  const shown = styles.filter((s) => !q || s.name.toLowerCase().includes(q))
  const popover = (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger render={tip ? <TooltipTrigger render={trigger} /> : trigger} />
      <Popover.Portal>
        <Popover.Positioner className="isolate z-50" side="left" align="start" sideOffset={8} collisionPadding={8}>
          <Popover.Popup aria-label="Color styles" className="flex max-h-96 w-60 flex-col rounded-xl bg-popover text-popover-foreground shadow-lg ring-1 ring-foreground/10 outline-none">
            <div className="flex h-10 shrink-0 items-center gap-1 pr-2 pl-4">
              <Popover.Title className="text-xs font-semibold">Color styles</Popover.Title>
              <Tip tip="Create style">
                <button
                  type="button"
                  aria-label="Create style"
                  onClick={() => void act("paints", "createStyle", { ids, fills })}
                  className="ml-auto grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <Plus className="size-(--icon-dense)" strokeWidth={1.5} />
                </button>
              </Tip>
              <Popover.Close aria-label="Close" className="grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
                <X className="size-(--icon-dense)" strokeWidth={1.5} />
              </Popover.Close>
            </div>
            <div className="px-2 pb-2">
              <input
                aria-label="Search styles"
                placeholder="Search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                className="h-7 w-full rounded-[5px] bg-muted px-2 text-xs outline-none focus-visible:ring-1 focus-visible:ring-ring"
              />
            </div>
            <div className="min-h-0 flex-1 overflow-y-auto px-1 pb-2">
              {shown.length === 0 && <p className="px-3 py-2 text-xs text-muted-foreground">{styles.length ? "No styles match" : "No color styles in this file"}</p>}
              {shown.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  aria-pressed={s.id === current}
                  onClick={() => {
                    void run("style.apply", { ids, style: s.id, target: fills ? "fill" : "stroke" })
                    setOpen(false)
                  }}
                  className={cn("flex h-[26px] w-full items-center gap-2 rounded-[5px] px-2 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring", s.id === current && "bg-accent")}
                >
                  <Swatch paint={s.paint} size={14} />
                  <span className="truncate">{s.name}</span>
                </button>
              ))}
              <Tip tip="Library styles and color variables are not in StudCraft yet">
                <p aria-disabled className="px-3 pt-2 text-xs text-muted-foreground/60">
                  Libraries and variables
                </p>
              </Tip>
            </div>
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
  return tip ? (
    <Tooltip>
      {popover}
      <TooltipContent side="bottom">{tip}</TooltipContent>
    </Tooltip>
  ) : (
    popover
  )
}
