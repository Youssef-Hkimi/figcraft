// The design panel's building blocks, on FigCraft's grid (crates/ui-egui/src/widgets.rs): a section
// header 40 high (title, + and − buttons), small labels over a row, rows 32 high with fields 24
// high in two columns and an icon column at the right end, 16 in from the left and 8 from the
// right. Number fields read what is typed, step with the arrow keys and scrub when their label is
// dragged, as FigCraft's do; the maths happens in the bridge (`design/field.rs`).

import { useEffect, useRef, useState, type ReactNode } from "react"
import { ChevronDown, type LucideIcon } from "@/components/icons"
import { toast } from "sonner"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { FieldEdit, FieldHow } from "@/bridge"
import { getState, loop } from "@/app/store"
import { cn } from "@/lib/utils"

/** Run an engine command for the panel; the canvas and the panel refresh after it. */
export async function run(id: string, params: Record<string, unknown> = {}) {
  const engine = getState().engine
  if (!engine) return
  try {
    await engine.run(id, params)
  } catch (e) {
    toast.error(String(e))
  }
  loop.kick()
}

/** A section's action in the bridge (`design/<section>.rs` `act`): an edit FigCraft's panel makes,
 * or a lookup the section needs. Errors show as a toast; the canvas and the panel refresh. */
export async function act(section: string, name: string, params: Record<string, unknown> = {}): Promise<unknown> {
  const engine = getState().engine
  if (!engine) return undefined
  try {
    return await engine.designAct(section, name, params)
  } catch (e) {
    toast.error(String(e))
    return undefined
  } finally {
    loop.kick()
  }
}

/** A text field's draft, as FigCraft's fields keep it: `text` while typing (null: the field shows
 * its value), changed with `setText`; `commit()` hands the draft on once (Enter, or leaving the
 * field) and `setText(null)` drops it (Escape). The draft is kept in a ref too, so the blur that
 * follows Enter or Escape finds it gone (React hasn't re-rendered yet) and commits nothing again. */
export function useDraft(onCommit: (text: string) => void) {
  const [text, setTextState] = useState<string | null>(null)
  const draft = useRef<string | null>(null)
  const setText = (t: string | null) => {
    draft.current = t
    setTextState(t)
  }
  const commit = () => {
    const t = draft.current
    setText(null)
    if (t !== null) onCommit(t)
  }
  return { text, setText, commit }
}

/** `node.set` on `ids`: one undo step. */
export const setProps = (ids: string[], props: Record<string, unknown>) => (ids.length ? run("node.set", { ids, props }) : undefined)

/** A section: its header (title, then buttons at the right end) and rows. `onAdd`: the section is
 * empty and a click on its header adds the first item, as its + button does (FigCraft's
 * `section_header`; the + button stays the keyboard's way). */
export function Section({
  title,
  dim,
  buttons,
  onAdd,
  children,
}: {
  title: string
  dim?: boolean
  buttons?: ReactNode
  onAdd?: () => void
  children?: ReactNode
}) {
  return (
    <section aria-label={title} className="border-b pb-2 last:border-b-0">
      <div className="flex h-10 items-center pr-2 pl-4" onClick={onAdd ? (e) => e.target === e.currentTarget && onAdd() : undefined}>
        <h3 className={cn("text-xs font-semibold", dim && "text-muted-foreground")}>{title}</h3>
        <div className="ml-auto flex gap-1">{buttons}</div>
      </div>
      {children}
    </section>
  )
}

/** The small labels over a row: one, or one per column. */
export function Sublabels({ a, b }: { a: string; b?: string }) {
  return (
    <div className="grid h-3 grid-cols-[1fr_1fr_24px] gap-2 pr-2 pl-4 text-xs leading-3 text-muted-foreground">
      <span className={cn("truncate", !b && "col-span-3")}>{a}</span>
      {b && <span className="truncate">{b}</span>}
    </div>
  )
}

/** A row: two columns and the icon column (pass the cells in order). */
export function Row({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={cn("grid h-8 grid-cols-[1fr_1fr_24px] items-center gap-2 pr-2 pl-4", className)}>{children}</div>
}

export function Tip({ tip, children }: { tip: string; children: React.ReactElement }) {
  return (
    <Tooltip>
      <TooltipTrigger render={children} />
      <TooltipContent side="bottom">{tip}</TooltipContent>
    </Tooltip>
  )
}

/** A 24×24 icon button (a section's +, a row's toggle). */
export function IconButton({ icon: Icon, tip, on, disabled, onClick }: { icon: LucideIcon; tip: string; on?: boolean; disabled?: boolean; onClick: () => void }) {
  return (
    <Tip tip={tip}>
      <button
        type="button"
        aria-label={tip}
        aria-pressed={on}
        disabled={disabled}
        onClick={onClick}
        className={cn(
          "grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:text-muted-foreground/50 disabled:hover:bg-transparent",
          on && "bg-accent",
        )}
      >
        <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
      </button>
    </Tip>
  )
}

/** Buttons side by side in one field-coloured strip (alignment, rotate and flip). */
export function Segmented({ items, disabled, why }: { items: { icon: LucideIcon; tip: string; onClick: () => void }[]; disabled?: boolean; why?: string | null }) {
  const strip = (
    <div role="group" aria-disabled={disabled || undefined} className={cn("flex h-6 overflow-hidden rounded-[5px] bg-muted", disabled && "opacity-50")}>
      {items.map(({ icon: Icon, tip, onClick }) => (
        <Tip key={tip} tip={tip}>
          <button
            type="button"
            aria-label={tip}
            disabled={disabled}
            onClick={onClick}
            className="grid h-6 flex-1 place-items-center text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:hover:bg-transparent"
          >
            <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
          </button>
        </Tip>
      ))}
    </div>
  )
  return disabled && why ? <Tip tip={why}>{strip}</Tip> : strip
}

/** How a number field's value is set: through `node.set` on `ids` (`key`), with FigCraft's maths. */
export interface NumberSpec {
  ids: string[]
  key: string
  /** The field shows the property times this (opacity: 100). */
  scale?: number
  step?: number
  percent?: boolean
  min?: number
  max?: number
}

async function edit(spec: NumberSpec, value: number | null, how: FieldHow) {
  const engine = getState().engine
  if (!engine) return
  const e: FieldEdit = { ...spec, value, how }
  try {
    await engine.field(e)
  } catch (err) {
    toast.error(String(err))
  }
  loop.kick()
}

/** The number as FigCraft writes it: up to two decimals, no trailing zeros. */
export function fmt(v: number): string {
  const r = Math.round(v * 100) / 100
  return Object.is(r, -0) ? "0" : String(r)
}

/**
 * A number field: `lead` (a letter or an icon) scrubs when dragged; the text edits on click
 * (selected), commits on Enter, Tab or leaving, Escape cancels; Up and Down step (Shift: ten).
 * `value` null shows "Mixed" (or `empty`).
 */
export function NumberField({
  spec,
  value,
  lead,
  label,
  suffix = "",
  empty = "Mixed",
  disabled,
}: {
  spec: NumberSpec
  value: number | null
  lead?: string | LucideIcon
  label: string
  suffix?: string
  empty?: string
  disabled?: boolean
}) {
  const shown = value === null ? "" : fmt(value) + suffix
  // The layers the field was showing when it took the keyboard: a commit goes to them, even if a
  // click elsewhere changed the selection first (FigCraft's `design_selection`).
  const held = useRef<NumberSpec>(spec)
  const drag = useRef<{ x: number; y: number; moved: boolean } | null>(null)
  const { text, setText, commit } = useDraft((typed) => {
    if (typed !== shown) void edit(held.current, value, { t: "typed", text: typed })
  })
  useEffect(() => {
    if (text === null) held.current = spec
  }, [spec, text])

  // A lucide icon is a component object, not a function.
  const Lead = lead !== undefined && typeof lead !== "string" ? lead : null
  return (
    <div
      className={cn(
        "group flex h-6 min-w-0 items-center rounded-[5px] bg-muted text-xs ring-ring/60 focus-within:ring-1 hover:ring-1 hover:ring-border",
        disabled && "pointer-events-none opacity-50",
      )}
    >
      {lead !== undefined && (
        <span
          aria-hidden
          className="grid size-6 shrink-0 cursor-ew-resize place-items-center text-muted-foreground select-none"
          onPointerDown={(e) => {
            if (value === null || disabled) return
            e.preventDefault()
            e.currentTarget.setPointerCapture(e.pointerId)
            drag.current = { x: e.clientX, y: e.clientY, moved: false }
          }}
          onPointerMove={(e) => {
            const d = drag.current
            if (!d) return
            const dx = e.clientX - d.x
            if (!d.moved && Math.abs(dx) < 2) return
            d.moved = true
            d.x = e.clientX
            void edit(spec, value, { t: "scrub", dx, rise: d.y - e.clientY, shift: e.shiftKey, alt: e.altKey })
          }}
          onPointerUp={(e) => {
            const d = drag.current
            drag.current = null
            if (d?.moved) void edit(spec, value, { t: "scrub", dx: 0, rise: d.y - e.clientY, shift: e.shiftKey, alt: e.altKey, done: true })
          }}
        >
          {typeof lead === "string" ? lead : Lead && <Lead className="size-3" strokeWidth={1.5} />}
        </span>
      )}
      <input
        aria-label={label}
        value={text ?? shown}
        placeholder={value === null ? empty : undefined}
        disabled={disabled}
        onFocus={(e) => {
          held.current = spec
          setText(shown)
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
          } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
            e.preventDefault()
            setText(null)
            void edit(held.current, value, { t: "step", steps: e.key === "ArrowUp" ? 1 : -1, big: e.shiftKey })
          }
        }}
        className={cn("h-6 w-full min-w-0 bg-transparent pr-2 outline-none placeholder:text-muted-foreground", lead === undefined && "pl-2")}
      />
    </div>
  )
}

/** A dropdown field showing `value`'s label (or Mixed) that sets `options`' values. */
export function Choice({ value, options, label, onPick }: { value: string | null; options: [string, string][]; label: string; onPick: (v: string) => void }) {
  const shown = options.find(([v]) => v === value)?.[1] ?? "Mixed"
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label={label}
            className="flex h-6 min-w-0 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <span className={cn("truncate", value === null && "text-muted-foreground")}>{shown}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-44">
        <DropdownMenuGroup>
          {options.map(([v, l]) => (
            <DropdownMenuItem key={v} className="text-xs" onClick={() => onPick(v)}>
              {l}
              {v === value && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
            </DropdownMenuItem>
          ))}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
