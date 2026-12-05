// The Typography section's own controls, drawn in StudCraft's style after FigCraft's widgets:
// segmented toggles that show which one is on (`widgets::segmented`, `glyphs.rs` `text_seg`), the
// Type settings captions, checkboxes and label rows (`field_row`), a bound variable's chip
// (`variable_ui::bound_chip`), the line height and letter spacing fields with units
// (`spacing.rs` `spacing_input`), a typed field whose maths the bridge does, and the field glyphs
// (`glyphs.rs` `paint_lead`). What they show and do comes from the bridge.

import { useRef, type ReactNode } from "react"
import { Check as CheckIcon, Minus, Unlink, createLucideIcon, type LucideIcon } from "@/components/icons"
import { toast } from "sonner"

import { getState, loop } from "@/app/store"
import { cn } from "@/lib/utils"
import { act, run, Tip, useDraft } from "../../fields"

/** Something StudCraft can't do yet: shown greyed, still focusable so its tooltip says why. */
export function Greyed({ label, why, children, className }: { label: string; why: string; children: ReactNode; className?: string }) {
  return (
    <Tip tip={why}>
      <button
        type="button"
        aria-label={label}
        aria-disabled
        aria-description={why}
        className={cn("cursor-default text-muted-foreground/50 outline-none focus-visible:ring-2 focus-visible:ring-ring", className)}
      >
        {children}
      </button>
    </Tip>
  )
}

/** One choice of a segmented control: an icon or a short text sample, and its tooltip. */
export interface SegItem<T extends string> {
  value: T
  tip: string
  icon?: LucideIcon
  sample?: ReactNode
}

/** Choices side by side in one field-coloured strip; the one on (`active`) is raised. `active`
 * null: Mixed (none on). */
export function Seg<T extends string>({ items, active, onPick, label }: { items: SegItem<T>[]; active: T | null; onPick: (v: T) => void; label: string }) {
  return (
    <div role="group" aria-label={label} className="flex h-6 min-w-0 rounded-[5px] bg-muted">
      {items.map(({ value, tip, icon: Icon, sample }) => (
        <Tip key={value} tip={tip}>
          <button
            type="button"
            aria-label={tip}
            aria-pressed={active === value}
            onClick={() => onPick(value)}
            className={cn(
              "m-0.5 grid min-w-0 flex-1 place-items-center rounded-[4px] text-[11.5px] text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring",
              active === value && "bg-background text-foreground ring-1 ring-border hover:bg-background",
            )}
          >
            {Icon ? <Icon className="size-(--icon-dense)" strokeWidth={1.5} /> : sample}
          </button>
        </Tip>
      ))}
    </div>
  )
}

/** A small caption over a Type settings control. */
export function Caption({ children }: { children: ReactNode }) {
  return <div className="pt-1.5 pb-1 text-[10.5px] text-muted-foreground">{children}</div>
}

/** A Type settings row: a label, then the field in the rest of the width. */
export function FieldRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex h-7 items-center gap-2">
      <span className="w-[110px] shrink-0 truncate text-xs">{label}</span>
      <div className="flex min-w-0 flex-1 items-center gap-1.5">{children}</div>
    </div>
  )
}

/** A checkbox; `on` null shows mixed. */
export function Check({ on, label, onToggle, disabled, tag, why }: { on: boolean | null; label: string; onToggle: () => void; disabled?: boolean; tag?: string; why?: string }) {
  const row = (
    <button
      type="button"
      role="checkbox"
      aria-checked={on === null ? "mixed" : on}
      aria-label={label}
      aria-description={why}
      onClick={onToggle}
      className="flex h-6 w-full items-center gap-2 rounded-[4px] px-1 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
    >
      <span className={cn("grid size-3.5 shrink-0 place-items-center rounded-[3px]", on === false ? "border border-input" : "bg-primary text-primary-foreground")}>
        {on === true && <CheckIcon className="size-(--icon-dense)" strokeWidth={2} />}
        {on === null && <Minus className="size-(--icon-dense)" strokeWidth={2} />}
      </span>
      <span className={cn("min-w-0 flex-1 truncate", disabled && "text-muted-foreground")}>{label}</span>
      {tag && <span className="text-xs text-muted-foreground">{tag}</span>}
    </button>
  )
  return why ? <Tip tip={why}>{row}</Tip> : row
}

/** The chip of the variable a field is bound to: its name (changing it is not in StudCraft yet)
 * and a button that detaches it (`variable.bind` with no variable). */
export function BoundChip({ ids, field, name, lead }: { ids: string[]; field: string; name: string; lead?: LucideIcon }) {
  const Lead = lead
  return (
    <div className="flex h-6 w-full min-w-0 items-center gap-1 rounded-[5px] bg-muted pr-0.5 text-xs">
      {Lead && <Lead aria-hidden className="ml-1.5 size-3.5 shrink-0 text-muted-foreground" strokeWidth={1.5} />}
      <Tip tip={`${name}: picking another variable is not in StudCraft yet`}>
        <span tabIndex={0} aria-label={`Variable ${name}`} className="mx-1 min-w-0 flex-1 truncate rounded-[4px] bg-accent px-1.5 leading-5 outline-none focus-visible:ring-2 focus-visible:ring-ring">
          {name.split("/").pop()}
        </span>
      </Tip>
      <Tip tip="Detach variable">
        <button
          type="button"
          aria-label="Detach variable"
          onClick={() => void run("variable.bind", { ids, field, variable: null })}
          className="grid size-5 shrink-0 place-items-center rounded-[4px] text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Unlink className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      </Tip>
    </div>
  )
}

/** A field whose typed text the bridge reads (`onTyped`), and whose Up and Down keys step it
 * (`onStep`). Enter or leaving commits, Escape cancels. `value` null shows `empty`. */
export function TypedField({
  value,
  empty = "Mixed",
  label,
  onTyped,
  onStep,
  lead,
  className,
}: {
  value: string | null
  empty?: string
  label: string
  onTyped: (text: string) => void
  onStep?: (steps: number, big: boolean) => void
  lead?: ReactNode
  className?: string
}) {
  const shown = value ?? ""
  const { text, setText, commit } = useDraft((typed) => {
    if (typed !== shown) onTyped(typed)
  })
  return (
    <div className={cn("flex h-6 min-w-0 items-center rounded-[5px] bg-muted text-xs ring-ring/60 focus-within:ring-1 hover:ring-1 hover:ring-border", className)}>
      {lead}
      <input
        aria-label={label}
        value={text ?? shown}
        placeholder={value === null ? empty : undefined}
        onFocus={(e) => {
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
          } else if (onStep && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
            e.preventDefault()
            setText(null)
            onStep(e.key === "ArrowUp" ? 1 : -1, e.shiftKey)
          }
        }}
        className={cn("h-6 w-full min-w-0 bg-transparent pr-2 outline-none placeholder:text-muted-foreground", !lead && "pl-2")}
      />
    </div>
  )
}

/** Line height or letter spacing: typed with units ("Auto", "24", "150%", "1.5px"; the bridge
 * reads them), and dragging the icon scrubs the number in the unit it has. Auto and Mixed have
 * no number to drag from. */
export function SpacingField({
  ids,
  field,
  value,
  number,
  glyph: Glyph,
  tip,
}: {
  ids: string[]
  field: "lineHeight" | "letterSpacing"
  value: string | null
  number: number | null
  glyph: LucideIcon
  tip: string
}) {
  const drag = useRef<{ x: number; y: number; moved: boolean } | null>(null)
  const scrub = async (how: { dx: number; rise: number; shift: boolean; alt: boolean; done?: boolean }) => {
    const engine = getState().engine
    if (!engine) return
    try {
      await engine.field({ ids, key: `typography.${field}`, value: number, how: { t: "scrub", ...how } })
    } catch (e) {
      toast.error(String(e))
    }
    loop.kick()
  }
  const lead = (
    <Tip tip={tip}>
      <span
        aria-hidden
        className={cn("grid h-6 w-6 shrink-0 place-items-center text-muted-foreground select-none", number !== null && "cursor-ew-resize")}
        onPointerDown={(e) => {
          if (number === null) return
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
          void scrub({ dx, rise: d.y - e.clientY, shift: e.shiftKey, alt: e.altKey })
        }}
        onPointerUp={(e) => {
          const d = drag.current
          drag.current = null
          if (d?.moved) void scrub({ dx: 0, rise: d.y - e.clientY, shift: e.shiftKey, alt: e.altKey, done: true })
        }}
      >
        <Glyph className="size-3.5" strokeWidth={1.25} />
      </span>
    </Tip>
  )
  return <TypedField value={value} label={tip} lead={lead} onTyped={(text) => void act("typography", "spacing", { ids, field, text })} />
}

// The fields' glyphs (FigCraft: glyphs.rs `paint_lead`): an A between two lines, across or upright,
// and four lines for paragraph spacing.
export const LineHeightGlyph = createLucideIcon("LineHeight", [
  ["path", { d: "M5 5h14M5 19h14", key: "lines" }],
  ["path", { d: "M9 16l3-8 3 8M10.1 13.5h3.8", key: "a" }],
])
export const LetterSpacingGlyph = createLucideIcon("LetterSpacing", [
  ["path", { d: "M4 6v12M20 6v12", key: "lines" }],
  ["path", { d: "M9 16l3-8 3 8M10.1 13.5h3.8", key: "a" }],
])
export const ParagraphSpacingGlyph = createLucideIcon("ParagraphSpacing", [["path", { d: "M6 6h12M6 9.5h12M6 14.5h12M6 18h12", key: "lines" }]])
