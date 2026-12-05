// The Variable modes section (FigCraft's `panels/right/paints.rs` `variable_modes`, `mode_section`):
// for the selected frames, a row per collection with more than one mode: the collection's name,
// then a picker of Auto (the mode inherited from the parent) or a mode of its own. A library's
// collections follow under its name. What shows is the bridge's (`design/modes.rs`); a pick is
// `act("modes", "set")`, which routes it as FigCraft's `set_variable_mode` does.

import { ChevronDown } from "@/components/icons"

import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { ModeRow } from "@/design-model/modes"
import { cn } from "@/lib/utils"
import { act, Section, Sublabels, Tip } from "../fields"

function Picker({ ids, r }: { ids: string[]; r: ModeRow }) {
  const set = (mode: string | null) => void act("modes", "set", { ids, libraryId: r.libraryId, key: r.key, local: r.local, mode })
  const mixed = !r.isAuto && r.mode === null
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label={`${r.name} mode: ${r.label}`}
            className="flex h-6 min-w-0 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <span className={cn("truncate", mixed && "text-muted-foreground")}>{r.label}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[180px]">
        <DropdownMenuCheckboxItem closeOnClick className="text-xs" checked={r.isAuto} onClick={() => set(null)}>
          {r.auto}
        </DropdownMenuCheckboxItem>
        <DropdownMenuSeparator />
        {r.modes.map((m) => (
          <DropdownMenuCheckboxItem key={m.id} closeOnClick className="text-xs" checked={r.mode === m.id} onClick={() => set(m.id)}>
            {m.name}
          </DropdownMenuCheckboxItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function Modes({ d }: { d: Design }) {
  const m = d.modes
  if (!m) return null
  return (
    <Section title="Variable modes">
      {m.rows.map((r, i) => {
        // Library collections under their library's name.
        const heading = r.libraryId !== null && r.libraryId !== (m.rows[i - 1]?.libraryId ?? null)
        const name = <span className="truncate text-xs">{r.name}</span>
        return (
          <div key={`${r.libraryId ?? ""}/${r.key ?? ""}/${r.local ?? ""}`}>
            {heading && r.library && <Sublabels a={r.library} />}
            {/* The name, then a wider picker across both field columns (FigCraft's 0.7 and 1.3 columns). */}
            <div className="grid h-8 grid-cols-[7fr_13fr_24px] items-center gap-2 pr-2 pl-4">
              {r.hover !== r.name ? (
                <Tip tip={r.hover}>
                  <span tabIndex={0} className="min-w-0 truncate text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    {r.name}
                  </span>
                </Tip>
              ) : (
                name
              )}
              <Picker ids={d.ids} r={r} />
              <span />
            </div>
          </div>
        )
      })}
    </Section>
  )
}
