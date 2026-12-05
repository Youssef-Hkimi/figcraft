// The design panel's Effects section (FigCraft's `panels/right/effects.rs` `effects` and
// `effect_settings`): the effect list, top effect first. + adds a drop shadow (so does a click on
// the empty section's header); each row's sun button shows its settings under it, its menu changes
// its type, the eye shows or hides it and − removes it; a row drags (or Alt+Up/Down) to reorder;
// its right-click menu copies and pastes the effect, the header's pastes one on top. The Styles
// button lists this file's effect styles; a linked style shows as a chip. What shows (and each
// type's settings) is the bridge's (`design/effects.rs`); number fields are `effects.<i>.<field>`.
// `StylePicker` here is shared with the Selection colors section.

import { useEffect, useEffectEvent, useRef, useState, type HTMLAttributes, type KeyboardEvent, type PointerEvent, type ReactElement, type ReactNode } from "react"
import { ContextMenu } from "@base-ui/react/context-menu"
import { Popover } from "@base-ui/react/popover"
import { Eye, EyeOff, Grip, LinkOff, Minus, Plus, Sun, X } from "@/components/icons"

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { Design } from "@/bridge"
import type { EffectBound, EffectField, EffectRow, EffectSetting, Effects as Fx } from "@/design-model/effects"
import type { PaintEdit, PaintView, Phase, Picker } from "@/design-model/paints"
import { cn } from "@/lib/utils"
import { HexField, PickerPopover, Swatch } from "../color"
import { act, Choice, IconButton, NumberField, Row, run, Section, Tip } from "../fields"
import { CheckRow } from "./Export"

interface MenuEntry {
  label: string
  onPick: () => void
}

/** A right-click menu (also the keyboard's menu key) over `children`; off while `items` is empty. */
function RightClick({ items, children, ...rest }: { items: MenuEntry[]; children: ReactNode } & HTMLAttributes<HTMLDivElement>) {
  return (
    <ContextMenu.Root disabled={items.length === 0}>
      <ContextMenu.Trigger {...rest}>{children}</ContextMenu.Trigger>
      <ContextMenu.Portal>
        <ContextMenu.Positioner className="isolate z-50 outline-none">
          <ContextMenu.Popup className="min-w-36 rounded-2xl bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/5 outline-none dark:ring-foreground/10">
            {items.map((it) => (
              <ContextMenu.Item
                key={it.label}
                onClick={it.onPick}
                className="flex min-h-7 cursor-default items-center rounded-xl px-2 py-1.5 text-xs outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground"
              >
                {it.label}
              </ContextMenu.Item>
            ))}
          </ContextMenu.Popup>
        </ContextMenu.Positioner>
      </ContextMenu.Portal>
    </ContextMenu.Root>
  )
}

/** A right-click inside stops here: the menu of what is around it doesn't open too. */
const keepMenu = (e: { stopPropagation: () => void }) => e.stopPropagation()

/** Open settings and an open picker follow their effect when one moves or goes (FigCraft's
 * `moved_index`, `removed_index`, `move_flags`, `remove_flags`). */
function movedIndex(i: number, from: number, to: number): number {
  if (i === from) return to
  if (from < to && i > from && i <= to) return i - 1
  if (to < from && i >= to && i < from) return i + 1
  return i
}
function removedIndex(i: number, gone: number): number | null {
  if (i === gone) return null
  return i > gone ? i - 1 : i
}

/** A style in a style picker. */
export interface StyleItem {
  id: string
  name: string
  paint?: PaintView | null
}

/** A styles list in a popover (FigCraft's `widgets/style_picker.rs`): search, this file's styles of
 * one type, click to apply, + to make one from the selection. Library styles, variables, folders
 * and editing a style are not in StudCraft yet. */
export function StylePicker({
  title,
  tip,
  trigger,
  load,
  revision,
  current,
  onPick,
  onCreate,
}: {
  title: string
  tip?: string
  /** The button that opens it (rendered as the trigger). */
  trigger: ReactElement
  load: () => Promise<unknown>
  revision: unknown
  current: string | null
  onPick: (id: string) => void
  onCreate: () => void
}) {
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState("")
  const [styles, setStyles] = useState<StyleItem[]>([])
  // The list is asked for when it opens and again when the panel's model changes.
  const reload = useEffectEvent((isLive: () => boolean) => {
    void load().then((s) => isLive() && Array.isArray(s) && setStyles(s as StyleItem[]))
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
          <Popover.Popup aria-label={title} className="flex max-h-96 w-60 flex-col rounded-xl bg-popover text-popover-foreground shadow-lg ring-1 ring-foreground/10 outline-none">
            <div className="flex h-10 shrink-0 items-center gap-1 pr-2 pl-4">
              <Popover.Title className="text-xs font-semibold">{title}</Popover.Title>
              <Tip tip="Create style">
                <button
                  type="button"
                  aria-label="Create style"
                  onClick={onCreate}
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
              {shown.length === 0 && <p className="px-3 py-2 text-xs text-muted-foreground">{styles.length ? "No styles match" : `No ${title.toLowerCase()} in this file`}</p>}
              {shown.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  aria-pressed={s.id === current}
                  onClick={() => {
                    onPick(s.id)
                    setOpen(false)
                  }}
                  className={cn("flex h-[26px] w-full items-center gap-2 rounded-[5px] px-2 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring", s.id === current && "bg-accent")}
                >
                  {s.paint !== undefined ? <Swatch paint={s.paint} size={14} /> : <Sun className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />}
                  <span className="truncate">{s.name}</span>
                </button>
              ))}
              <Tip tip="Library styles and variables are not in StudCraft yet">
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

/** The effect styles list for `ids` (FigCraft's `style_picker::open` for `StyleSlot::Effect`). */
function EffectStyles({ ids, current, revision, tip, trigger }: { ids: string[]; current: string | null; revision: unknown; tip: string; trigger: ReactElement }) {
  return (
    <StylePicker
      title="Effect styles"
      tip={tip}
      trigger={trigger}
      load={() => act("effects", "styles")}
      revision={revision}
      current={current}
      onPick={(style) => void run("style.apply", { ids, style })}
      onCreate={() => void act("effects", "createStyle", { ids })}
    />
  )
}

/** A variable bound to a field: the label, its name and Detach (FigCraft's `bound_field` chip).
 * Choosing another variable is not in StudCraft yet. */
function BoundChip({ ids, bound, lead, className }: { ids: string[]; bound: EffectBound; lead?: string; className?: string }) {
  return (
    <div className={cn("flex h-6 min-w-0 items-center gap-1 rounded-[5px] bg-muted pr-0.5 pl-2 text-xs", className)}>
      {lead && <span className="shrink-0 text-muted-foreground">{lead}</span>}
      <Tip tip="Choosing a variable is not in StudCraft yet">
        <span aria-disabled aria-label={`${lead ? `${lead} ` : ""}variable ${bound.name}`} className="flex h-5 min-w-0 flex-1 items-center rounded-[3px] bg-accent px-1.5">
          <span className="truncate">{bound.name.split("/").pop()}</span>
        </span>
      </Tip>
      <Tip tip="Detach variable">
        <button
          type="button"
          aria-label="Detach variable"
          onClick={() => void run("variable.bind", { ids, field: bound.key, variable: null })}
          className="grid size-5 shrink-0 place-items-center rounded-[3px] text-muted-foreground outline-none hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
        >
          <LinkOff className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      </Tip>
    </div>
  )
}

/** A number field with a word before it ("Blur", "Spread"): the word scrubs, as FigCraft's
 * `Lead::Text` (the shared field's lead is widened to fit it). */
function LeadField({ ids, f }: { ids: string[]; f: EffectField }) {
  if (f.bound) return <BoundChip ids={ids} bound={f.bound} lead={f.lead} />
  return (
    <div className="min-w-0 [&_span[aria-hidden]]:w-auto [&_span[aria-hidden]]:min-w-6 [&_span[aria-hidden]]:pr-1.5 [&_span[aria-hidden]]:pl-2">
      <NumberField spec={{ ids, key: f.key, step: f.step, percent: f.percent }} value={f.value} lead={f.lead} suffix={f.suffix} label={f.lead} />
    </div>
  )
}

interface ColorProps {
  ids: string[]
  index: number
  setting: Extract<EffectSetting, { t: "color" }>
  revision: unknown
  open: boolean
  setOpen: (open: boolean) => void
}

/** An effect's colour: swatch (opens the picker), hex and opacity; or its variable's chip
 * (FigCraft's `fx_color` in `variable_ui::bindable`). */
function ColorRow({ ids, index, setting, revision, open, setOpen }: ColorProps) {
  const { secondary, paint, bound } = setting
  const color = paint.color
  const target = { ids, index, secondary }
  const name = secondary ? "Second color" : "Color"
  if (bound) {
    return (
      <div className="flex h-8 items-center pr-2 pl-4">
        <BoundChip ids={ids} bound={bound} className="flex-1" />
      </div>
    )
  }
  return (
    <div className="flex h-8 items-center gap-2 pr-2 pl-4">
      <div className="flex h-6 min-w-0 flex-1 items-center gap-2 rounded-[5px] bg-muted pr-1 pl-0.5 hover:ring-1 hover:ring-border">
        <PickerPopover
          paint={paint}
          label="Edit colour"
          open={open}
          onOpenChange={setOpen}
          load={() => act("effects", "picker", { target }) as Promise<Picker | null>}
          revision={revision}
          ids={ids}
          onEdit={(edit: PaintEdit, phase: Phase) => act("effects", "edit", { target, edit, phase })}
          onClose={() => void act("effects", "close")}
        />
        <HexField value={color?.hex ?? ""} label={name} className="flex-1" onCommit={(value) => void act("effects", "hex", { ids, index, secondary, value })} />
      </div>
      <div className="w-14 shrink-0">
        <NumberField
          spec={{ ids, key: `effects.${index}.${secondary ? "secondary" : "color"}.alpha`, percent: true, min: 0, max: 100 }}
          value={color?.alpha ?? null}
          suffix="%"
          label={`${name} opacity`}
        />
      </div>
      {/* FigCraft's hex field is 80 wide: the row's end stays empty. */}
      <span className="w-14 shrink-0" />
    </div>
  )
}

/** The rows of one effect's settings (FigCraft's `effect_settings`). */
function Settings({ ids, row, revision, picker, setPicker }: { ids: string[]; row: EffectRow; revision: unknown; picker: boolean | null; setPicker: (secondary: boolean | null) => void }) {
  const i = row.index
  return (
    <div role="group" aria-label={`${row.label} settings`}>
      {row.settings.map((s, k) => {
        switch (s.t) {
          case "fields":
            return (
              <Row key={k}>
                {s.fields.map((f) => (
                  <div key={f.key} className={cn("grid min-w-0", s.wide && "col-span-2")}>
                    <LeadField ids={ids} f={f} />
                  </div>
                ))}
              </Row>
            )
          case "color":
            return (
              <ColorRow
                key={k}
                ids={ids}
                index={i}
                setting={s}
                revision={revision}
                open={picker === s.secondary}
                setOpen={(o) => setPicker(o ? s.secondary : null)}
              />
            )
          case "menu":
            return (
              <Row key={k}>
                <div className="col-span-2 grid">
                  <Choice value={s.value} options={s.options.map((o) => [o, o])} label={`${s.value}: ${s.label}`} onPick={(value) => void act("effects", "menu", { ids, index: i, key: s.key, value })} />
                </div>
              </Row>
            )
          case "check":
            return (
              <div key={k} className="flex h-8 items-center pr-2 pl-2">
                <CheckRow label={s.label} on={s.on} onClick={() => void act("effects", "check", { ids, index: i, key: s.key })} />
              </div>
            )
        }
      })}
    </div>
  )
}

/** The effect whose picker is open (its colour: main or a duo noise's second), for the layers it
 * opened on. */
interface OpenPicker {
  selection: string
  index: number
  secondary: boolean
}

export function Effects({ d }: { d: Design }) {
  // FigCraft keeps the open settings per list position, not per layer: they stay open as the
  // selection changes (`effect_open`).
  const [settings, setSettings] = useState<Set<number>>(() => new Set())
  const [picker, setPicker] = useState<OpenPicker | null>(null)
  const drag = useRef<{ from: number; to: number; y: number; moved: boolean } | null>(null)
  const items = useRef<(HTMLDivElement | null)[]>([])
  const [landing, setLanding] = useState<{ from: number; to: number } | null>(null)
  const fx: Fx | null = d.effects
  if (!fx) return null
  const ids = d.ids
  const rows = fx.rows
  const selection = ids.join(",")

  const remap = (f: (i: number) => number | null) => {
    setSettings((s) => new Set([...s].map(f).filter((i): i is number => i !== null)))
    if (picker) {
      const k = f(picker.index)
      setPicker(k === null ? null : { ...picker, index: k })
    }
  }
  const move = (from: number, to: number) => {
    if (from === to) return
    void run("effect.move", { ids, from, to })
    remap((i) => movedIndex(i, from, to))
  }
  const remove = (index: number) => {
    void run("effect.remove", { ids, index })
    remap((i) => removedIndex(i, index))
  }
  const add = () => void run("effect.add", { ids, type: "dropShadow" })
  const toggleSettings = (index: number) =>
    setSettings((s) => {
      const n = new Set(s)
      if (!n.delete(index)) n.add(index)
      return n
    })

  // A row dragged by its background: the row under the pointer is where it lands.
  const down = (pos: number) => (e: PointerEvent<HTMLDivElement>) => {
    // A field's label scrubs instead (it takes the press first).
    if (e.button !== 0 || e.defaultPrevented || (e.target as HTMLElement).closest("button, input, [role=slider]")) return
    e.currentTarget.setPointerCapture(e.pointerId)
    drag.current = { from: pos, to: pos, y: e.clientY, moved: false }
  }
  const over = (e: PointerEvent<HTMLDivElement>) => {
    const dr = drag.current
    if (!dr || !rows) return
    if (!dr.moved && Math.abs(e.clientY - dr.y) < 4) return
    dr.moved = true
    const at = items.current.findIndex((el, k) => {
      const r = el?.getBoundingClientRect()
      return r && k < rows.length && e.clientY >= r.top && e.clientY < r.bottom
    })
    const first = items.current[0]?.getBoundingClientRect()
    dr.to = at >= 0 ? at : first && e.clientY < first.top ? 0 : rows.length - 1
    setLanding({ from: dr.from, to: dr.to })
  }
  const up = () => {
    const dr = drag.current
    drag.current = null
    setLanding(null)
    if (dr?.moved && rows?.[dr.from] && rows[dr.to]) move(rows[dr.from].index, rows[dr.to].index)
  }
  const keys = (pos: number) => (e: KeyboardEvent<HTMLDivElement>) => {
    if (!e.altKey || e.defaultPrevented || !rows || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return
    const to = pos + (e.key === "ArrowUp" ? -1 : 1)
    if (!rows[to]) return
    e.preventDefault()
    move(rows[pos].index, rows[to].index)
  }

  const iconButton = "grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
  const buttons = (
    <>
      <EffectStyles
        ids={ids}
        current={fx.style?.id ?? null}
        revision={fx}
        tip="Styles"
        trigger={
          <button type="button" aria-label="Styles" className={iconButton}>
            <Grip className="size-(--icon-dense)" strokeWidth={1.5} />
          </button>
        }
      />
      <IconButton icon={Plus} tip="Add effect" onClick={add} />
    </>
  )
  const headerMenu: MenuEntry[] = fx.canPaste ? [{ label: "Paste effect", onPick: () => void run("effect.paste", { ids }) }] : []
  return (
    // The wrapper takes the section's place among the panel's sections, with its divider.
    <RightClick items={headerMenu} className="border-b last:border-b-0">
      <Section title="Effects" dim={fx.empty} buttons={buttons} onAdd={fx.empty ? add : undefined}>
        <div onContextMenu={keepMenu}>
          {fx.style && (
            // FigCraft's `style_picker::chip`: the linked style (opens the styles) and Detach.
            <div className="flex h-8 items-center gap-1 pr-2 pl-4">
              <EffectStyles
                ids={ids}
                current={fx.style.id}
                revision={fx}
                tip="Change style"
                trigger={
                  <button
                    type="button"
                    aria-label={`${fx.style.name}: Change style`}
                    className="flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-[5px] px-1.5 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    <Grip className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
                    <span className="truncate">{fx.style.name}</span>
                  </button>
                }
              />
              <IconButton icon={LinkOff} tip="Detach style" onClick={() => void run("style.detach", { ids, which: "effect" })} />
            </div>
          )}
          {rows && (
            <div role="list" aria-label="Effects list">
              {rows.map((row, pos) => {
                const i = row.index
                const open = settings.has(i)
                const menu: MenuEntry[] = [{ label: "Copy effect", onPick: () => void run("effect.copy", { id: ids[0], index: i }) }]
                if (fx.canPaste) menu.push({ label: "Paste effect", onPick: () => void run("effect.paste", { ids, index: i }) })
                const openPicker = picker?.selection === selection && picker.index === i ? picker.secondary : null
                return (
                  <div
                    key={i}
                    ref={(el) => {
                      items.current[pos] = el
                    }}
                    role="listitem"
                    aria-label={`Effect ${row.label}`}
                    onPointerDown={down(pos)}
                    onPointerMove={over}
                    onPointerUp={up}
                    onPointerCancel={up}
                    onKeyDown={keys(pos)}
                    className={cn("relative", landing?.from === pos && "opacity-50")}
                  >
                    {landing && landing.to === pos && landing.from !== pos && (
                      <span aria-hidden className={cn("pointer-events-none absolute inset-x-4 h-0.5 rounded-full bg-primary", landing.to < landing.from ? "top-0" : "bottom-0")} />
                    )}
                    <RightClick items={menu} onContextMenu={keepMenu} className="flex h-8 items-center gap-1 pr-2 pl-4">
                      <IconButton icon={Sun} tip="Effect settings" on={open} onClick={() => toggleSettings(i)} />
                      <div className="grid min-w-0 flex-1">
                        <Choice value={row.kind} options={fx.types} label={`${row.label}: Effect type`} onPick={(value) => void act("effects", "type", { ids, index: i, value })} />
                      </div>
                      <IconButton icon={row.visible ? Eye : EyeOff} tip="Toggle visibility" onClick={() => void act("effects", "toggle", { ids, index: i })} />
                      <IconButton icon={Minus} tip="Remove" onClick={() => remove(i)} />
                    </RightClick>
                    {open && (
                      <Settings
                        ids={ids}
                        row={row}
                        revision={fx}
                        picker={openPicker}
                        setPicker={(secondary) => setPicker(secondary === null ? null : { selection, index: i, secondary })}
                      />
                    )}
                  </div>
                )
              })}
            </div>
          )}
        </div>
      </Section>
    </RightClick>
  )
}
