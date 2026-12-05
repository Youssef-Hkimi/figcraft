// Small parts the Layout and Layout grid sections draw with (FigCraft's `widgets.rs` `dropdown`,
// `checkbox`, `segmented`, and `layout_panel.rs` `add_slot`), on the panel's grid and shadcn tokens.

import type { ReactElement, ReactNode } from "react"
import { Check, ChevronDown, Plus, type LucideIcon } from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { cn } from "@/lib/utils"
import { Tip } from "../../fields"

/** A menu item (`checked` marks the current one), or a separator. */
export type Entry = { label: string; onPick: () => void; checked?: boolean } | "separator"

/**
 * A dropdown field (FigCraft's `widgets::dropdown`): `text` (muted when Mixed), an icon before it,
 * and a menu. Its accessible name is the text, then `name` ("Fixed, width sizing").
 */
export function Dropdown({
  text,
  name,
  muted,
  icon: Icon,
  mark,
  entries,
  disabled,
  className,
}: {
  text: string
  name: string
  muted?: boolean
  icon?: LucideIcon
  /** Drawn over the icon (the sizing dropdown's limit ticks). */
  mark?: ReactNode
  entries: Entry[]
  disabled?: boolean
  className?: string
}) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        disabled={disabled}
        render={
          <button
            type="button"
            aria-label={`${text}, ${name}`}
            className={cn(
              "flex h-6 min-w-0 items-center gap-1.5 rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50",
              Icon && "pl-1.5",
              className,
            )}
          />
        }
      >
        {Icon && (
          <span className="relative grid size-3.5 shrink-0 place-items-center text-muted-foreground">
            <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
            {mark}
          </span>
        )}
        <span className={cn("truncate", muted && "text-muted-foreground")}>{text}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-52">
        <DropdownMenuGroup>
          {entries.map((e, i) =>
            e === "separator" ? (
              <DropdownMenuSeparator key={`sep${i}`} />
            ) : (
              <DropdownMenuItem key={e.label} className="text-xs" onClick={e.onPick}>
                {e.label}
                {e.checked && (
                  <DropdownMenuShortcut>
                    <Check className="size-(--icon-dense)" />
                  </DropdownMenuShortcut>
                )}
              </DropdownMenuItem>
            ),
          )}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** A checkbox with its label (FigCraft's `widgets::checkbox`). */
export function Checkbox({ checked, label, disabled, onToggle }: { checked: boolean; label: string; disabled?: boolean; onToggle: () => void }) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={onToggle}
      className="flex h-6 items-center gap-2 rounded-[5px] text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
    >
      <span className={cn("grid size-3.5 place-items-center rounded-[3px] border border-muted-foreground/60", checked && "border-primary bg-primary text-primary-foreground")}>
        {checked && <Check className="size-(--icon-dense)" strokeWidth={2} />}
      </span>
      {label}
    </button>
  )
}

/** Toggle buttons side by side in one strip, the current one lit (FigCraft's `widgets::segmented`). */
export function Switcher({ items, active, disabled, className }: { items: { icon: LucideIcon; tip: string; onPick: () => void }[]; active: number; disabled?: boolean; className?: string }) {
  return (
    <div role="group" aria-disabled={disabled || undefined} className={cn("flex h-6 gap-0.5 rounded-[5px] bg-muted p-0.5", disabled && "pointer-events-none opacity-50", className)}>
      {items.map(({ icon: Icon, tip, onPick }, i) => (
        <Tip key={tip} tip={tip}>
          <button
            type="button"
            aria-label={tip}
            aria-pressed={i === active}
            disabled={disabled}
            onClick={onPick}
            className={cn(
              "grid h-5 flex-1 place-items-center rounded-[4px] text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
              i === active && "bg-background text-foreground shadow-xs",
            )}
          >
            <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
          </button>
        </Tip>
      ))}
    </div>
  )
}

/** A quiet button the size of a field ("+ Max W") that adds what it names (FigCraft's `add_slot`). */
export function AddSlot({ label, tip, onClick }: { label: string; tip: string; onClick: () => void }) {
  return (
    <Tip tip={tip}>
      <button
        type="button"
        aria-label={tip}
        onClick={onClick}
        className="flex h-6 min-w-0 items-center gap-1 rounded-[5px] border px-2 text-xs text-muted-foreground outline-none hover:border-ring/60 focus-visible:ring-2 focus-visible:ring-ring"
      >
        <Plus className="size-2.5 shrink-0" strokeWidth={1.5} />
        <span className="truncate">{label}</span>
      </button>
    </Tip>
  )
}

/** Greys `children` with the reason as their tooltip (FigCraft's `add_enabled_ui` with
 * `on_disabled_hover_text`); unchanged when there is no reason. */
export function Greyed({ why, children }: { why: string | null | undefined; children: ReactNode }) {
  if (!why) return <>{children}</>
  // The outer box takes the hover for the tooltip; the inner one is inert (no clicks, no focus).
  return (
    <Tip tip={why}>
      <div aria-disabled className="opacity-50">
        <div inert>{children}</div>
      </div>
    </Tip>
  )
}

/** A number field whose lead is a word ("Min W"): the lead grows to fit it. */
export function WideLead({ children }: { children: ReactElement }) {
  return <div className="min-w-0 [&>div>span]:w-auto [&>div>span]:px-1.5">{children}</div>
}
