// The auto layout settings popover off the gap row (FigCraft's `layout_panel.rs` `settings_toggle`,
// `settings` and `show`): whether the frame's inside stroke takes up space, which child paints on
// top where children overlap (canvas stacking), and text baselines on horizontal flows. Inside an
// instance the first two come from the main component and read disabled; the baselines stay the
// instance's own. It opens beside the design panel and closes on its X, Escape, a press outside,
// and when the selection changes (the section remounts it per selection).

import { Popover } from "@base-ui/react/popover"
import { Ellipsis, X } from "@/components/icons"

import type { Auto } from "@/design-model/layout"
import { setProps, Tip } from "../../fields"
import { Checkbox, Dropdown, Greyed } from "./parts"

const MENUS: { key: "strokesIncluded" | "reverseZ"; name: string; options: [boolean, string, string][] }[] = [
  {
    key: "strokesIncluded",
    name: "Strokes",
    options: [
      [true, "Included in layout", "Included"],
      [false, "Excluded from layout", "Excluded"],
    ],
  },
  {
    key: "reverseZ",
    name: "Canvas stacking",
    options: [
      [false, "Last on top", "Last on top"],
      [true, "First on top", "First on top"],
    ],
  },
]

export function Settings({ ids, a, instanceWhy }: { ids: string[]; a: Auto; instanceWhy: string | null }) {
  return (
    <Popover.Root>
      <Tip tip="Advanced">
        <Popover.Trigger
          render={
            <button
              type="button"
              aria-label="Advanced"
              className="grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring data-popup-open:bg-accent"
            />
          }
        >
          <Ellipsis className="size-(--icon-dense)" strokeWidth={1.5} />
        </Popover.Trigger>
      </Tip>
      <Popover.Portal>
        <Popover.Positioner side="left" align="start" sideOffset={12} className="isolate z-50">
          <Popover.Popup className="w-64 rounded-xl bg-popover p-3 text-popover-foreground shadow-lg ring-1 ring-foreground/5 outline-none dark:ring-foreground/10">
            <div className="mb-2 flex items-center">
              <Popover.Title className="text-xs font-semibold">Auto layout</Popover.Title>
              <Popover.Close aria-label="Close" className="ml-auto grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
                <X className="size-(--icon-dense)" strokeWidth={1.5} />
              </Popover.Close>
            </div>
            <Greyed why={instanceWhy}>
              {MENUS.map(({ key, name, options }) => {
                const current = options.find(([v]) => v === a[key])
                return (
                  <div key={key} className="flex h-8 items-center gap-2">
                    <span className="flex-1 text-xs text-muted-foreground">{name}</span>
                    <Dropdown
                      className="w-32"
                      text={current?.[2] ?? ""}
                      name={name}
                      entries={options.map(([v, label]) => ({ label, onPick: () => void setProps(ids, { [key]: v }) }))}
                    />
                  </div>
                )
              })}
            </Greyed>
            {a.baseline !== null && (
              <div className="flex h-8 items-center">
                <Checkbox
                  checked={a.baseline}
                  label="Align text baselines"
                  onToggle={() => void setProps(ids, { crossAlign: a.baseline ? "min" : "baseline" })}
                />
              </div>
            )}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}
