// The design panel's Fill section (FigCraft's `panels/right/paints.rs` `paints(…, fills: true)` and
// its row menu): the paint list, top paint first. + adds a paint on top (on a mixed selection it
// replaces every layer's paints) and opens its picker; − removes; the eye shows or hides; a row
// drags (or Alt+Up/Down) to reorder; its right-click menu copies and pastes the paint, the
// header's pastes one on top. A selected text range shows its own fill instead. What shows is the
// bridge's (`design/paints.rs`); the Stroke section shares the list (`PaintList`).

import {
  useRef,
  useState,
  type HTMLAttributes,
  type KeyboardEvent,
  type PointerEvent,
  type ReactNode,
} from "react"
import { ContextMenu } from "@base-ui/react/context-menu"
import { Crop, Grip, LinkOff, Minus, Eye, EyeOff, Plus } from "@/components/icons"
import { toast } from "sonner"

import type { Design } from "@/bridge"
import type {
  Bound,
  PaintEdit,
  PaintRow,
  Paints,
  Phase,
  Picker,
  RangeFill,
} from "@/design-model/paints"
import { cn } from "@/lib/utils"
import {
  HexField,
  PickerPopover,
  StylesPopover,
  type ImageActions,
} from "../color"
import { act, IconButton, NumberField, run, Section, Tip } from "../fields"

interface MenuEntry {
  label: string
  onPick: () => void
}

/** A right-click menu (also the keyboard's menu key) over `children`; off while `items` is empty. */
function RightClick({
  items,
  children,
  ...rest
}: {
  items: MenuEntry[]
  children: ReactNode
} & HTMLAttributes<HTMLDivElement>) {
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

/** An open picker follows its paint when one is moved or removed (FigCraft's `moved_index`, `removed_index`). */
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

function base64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader()
    r.onload = () => resolve(String(r.result).split(",")[1] ?? "")
    r.onerror = () => reject(r.error ?? new Error("The file could not be read"))
    r.readAsDataURL(file)
  })
}

/** The Styles button (a section header's) and the style chip open this file's colour styles. */
function StylesButton({
  ids,
  fills,
  current,
  revision,
}: {
  ids: string[]
  fills: boolean
  current: string | null
  revision: unknown
}) {
  return (
    <StylesPopover
      ids={ids}
      fills={fills}
      current={current}
      revision={revision}
      tip="Styles"
      trigger={
        <button
          type="button"
          aria-label="Styles"
          className="grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Grip className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      }
    />
  )
}

/** The style the paints link to: its name (opens the styles) and Detach (FigCraft's `style_picker::chip`). */
function StyleChip({
  ids,
  fills,
  id,
  name,
  revision,
}: {
  ids: string[]
  fills: boolean
  id: string
  name: string
  revision: unknown
}) {
  return (
    <div className="flex h-8 items-center gap-1 pr-2 pl-4">
      <StylesPopover
        ids={ids}
        fills={fills}
        current={id}
        revision={revision}
        tip="Change style"
        trigger={
          <button
            type="button"
            aria-label={`${name}: Change style`}
            className="flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-[5px] px-1.5 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Grip
              className="size-(--icon-dense) shrink-0 text-muted-foreground"
              strokeWidth={1.5}
            />
            <span className="truncate">{name}</span>
          </button>
        }
      />
      <IconButton
        icon={LinkOff}
        tip="Detach style"
        onClick={() =>
          void run("style.detach", { ids, which: fills ? "fill" : "stroke" })
        }
      />
    </div>
  )
}

/** A colour variable bound to a solid paint: its name and a detach button (FigCraft's `paint_chip`).
 * The only paint's name opens the styles; picking a variable is not in StudCraft yet. */
function BoundChip({
  ids,
  fills,
  bound,
  revision,
}: {
  ids: string[]
  fills: boolean
  bound: Bound
  revision: unknown
}) {
  const pill =
    "flex h-5 min-w-0 items-center rounded-[3px] bg-accent px-1.5 text-xs"
  return (
    <span className="flex min-w-0 flex-1 items-center gap-0.5">
      {bound.only ? (
        <StylesPopover
          ids={ids}
          fills={fills}
          current={null}
          revision={revision}
          tip="Change style or variable"
          trigger={
            <button
              type="button"
              aria-label={`${bound.name}: Change style or variable`}
              className={cn(
                pill,
                "outline-none focus-visible:ring-2 focus-visible:ring-ring"
              )}
            >
              <span className="truncate">{bound.name}</span>
            </button>
          }
        />
      ) : (
        <Tip tip="Choosing a variable is not in StudCraft yet">
          <span aria-disabled className={pill}>
            <span className="truncate">{bound.name}</span>
          </span>
        </Tip>
      )}
      <Tip tip="Detach variable">
        <button
          type="button"
          aria-label="Detach variable"
          onClick={() =>
            void run("variable.bind", { ids, field: bound.key, variable: null })
          }
          className="grid size-5 shrink-0 place-items-center rounded-[3px] text-muted-foreground outline-none hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
        >
          <LinkOff className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      </Tip>
    </span>
  )
}

interface RowProps {
  ids: string[]
  fills: boolean
  row: PaintRow
  revision: unknown
  open: boolean
  setOpen: (open: boolean) => void
  canPaste: boolean
  onRemove: () => void
}

/** One paint: its swatch (opens the picker), hex or kind, opacity, eye and − (FigCraft's `paint_row`). */
function PaintRowView({
  ids,
  fills,
  row,
  revision,
  open,
  setOpen,
  canPaste,
  onRemove,
}: RowProps) {
  const noun = fills ? "fill" : "stroke"
  const title = fills ? "Fill" : "Stroke"
  const p = row.paint
  const i = row.index
  const target = { t: "paint", fills, index: i, ids }
  const image: ImageActions = {
    upload: (file) =>
      void base64(file)
        .then((data) =>
          run("image.replace", { ids, target: noun, index: i, data })
        )
        .catch((e: unknown) => toast.error(String(e))),
    preset: (name) => void act("paints", "imagePreset", { target, name }),
    savePreset: (name) =>
      void run("image.savePreset", { name, ids, target: noun, index: i }),
    deletePreset: (name) => void run("image.deletePreset", { name }),
  }
  const menu: MenuEntry[] = [
    {
      label: `Copy ${noun}`,
      onPick: () => void run(`${noun}.copy`, { id: ids[0], index: i }),
    },
  ]
  if (canPaste)
    menu.push({
      label: `Paste ${noun}`,
      onPick: () => void run(`${noun}.paste`, { ids, index: i }),
    })
  return (
    <RightClick
      items={menu}
      onContextMenu={keepMenu}
      className="flex min-w-0 flex-1 items-center gap-2"
    >
      <div className="flex h-6 min-w-0 flex-1 items-center gap-2 rounded-[5px] bg-muted pl-0.5 hover:ring-1 hover:ring-border">
        <PickerPopover
          paint={p}
          label={`${title} color`}
          open={open}
          onOpenChange={setOpen}
          load={() =>
            act("paints", "picker", { target }) as Promise<Picker | null>
          }
          revision={revision}
          ids={ids}
          onEdit={(edit: PaintEdit, phase: Phase) =>
            act("paints", "edit", { target, edit, phase })
          }
          onClose={() => void act("paints", "close")}
          image={image}
        />
        {row.bound ? (
          <BoundChip
            ids={ids}
            fills={fills}
            bound={row.bound}
            revision={revision}
          />
        ) : p.kind === "solid" && p.color ? (
          <HexField
            value={p.color.hex}
            label={`${title} color`}
            className="flex-1"
            onCommit={(text) =>
              void act("paints", "hex", { fills, ids, index: i, text })
            }
          />
        ) : (
          <>
            <span
              className={cn(
                "flex-1 truncate text-xs",
                !p.visible && "text-muted-foreground"
              )}
            >
              {p.label}
            </span>
            {row.crop && (
              // FigCraft's crop button enters crop mode on the canvas, which StudCraft can't show
              // yet: greyed with the reason, as the right-click menu's Crop image.
              <Tip tip="Cropping on the canvas is not in StudCraft yet">
                <button
                  type="button"
                  aria-label="Crop image"
                  aria-disabled
                  className="grid size-5 shrink-0 cursor-default place-items-center rounded-[3px] text-muted-foreground/50 outline-none focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <Crop className="size-(--icon-dense)" strokeWidth={1.5} />
                </button>
              </Tip>
            )}
          </>
        )}
        {/* FigCraft draws the opacity inside the paint's field, at its right end. */}
        <span aria-hidden className="h-4 w-px shrink-0 bg-background" />
        <div className="w-12 shrink-0">
          <NumberField
            spec={{
              ids,
              key: `paints.${noun}.${i}.opacity`,
              percent: true,
              min: 0,
              max: 100,
            }}
            value={p.opacity}
            suffix="%"
            label={`${title} opacity`}
          />
        </div>
      </div>
      <div className="flex shrink-0 gap-1">
        <IconButton
          icon={p.visible ? Eye : EyeOff}
          tip="Toggle visibility"
          onClick={() =>
            void run(`${noun}.set`, { ids, index: i, visible: !p.visible })
          }
        />
        <IconButton icon={Minus} tip="Remove" onClick={onRemove} />
      </div>
    </RightClick>
  )
}

/** A Fill or Stroke section's paint list with its header (FigCraft's `paints`); `children`: what
 * shows under the rows (the stroke settings). */
export function PaintList({
  ids,
  p,
  children,
}: {
  ids: string[]
  p: Paints
  children?: ReactNode
}) {
  const fills = p.fills
  const noun = fills ? "fill" : "stroke"
  const title = fills ? "Fill" : "Stroke"
  const rows = p.rows
  // The paint whose picker is open, for the layers it opened on: another selection closes it.
  const selection = ids.join(",")
  const [picker, setPicker] = useState<{
    selection: string
    index: number
  } | null>(null)
  const openIndex = picker?.selection === selection ? picker.index : null
  const setOpen = (index: number | null) =>
    setPicker(index === null ? null : { selection, index })
  // A row dragged by its background: where it was and where it would land (positions as shown).
  const drag = useRef<{
    from: number
    to: number
    y: number
    moved: boolean
  } | null>(null)
  const [landing, setLanding] = useState<{ from: number; to: number } | null>(
    null
  )

  const move = (from: number, to: number) => {
    if (from === to) return
    void run(`${noun}.move`, { ids, from, to })
    if (openIndex !== null) setOpen(movedIndex(openIndex, from, to))
  }
  const remove = (index: number) => {
    void run(`${noun}.remove`, { ids, index })
    if (openIndex !== null) setOpen(removedIndex(openIndex, index))
  }
  const add = () => {
    // The new paint goes on top and its picker opens (FigCraft's section +).
    const index = rows?.length ?? 0
    void run(`${noun}.add`, { ids, replace: rows === null }).then(() =>
      setOpen(index)
    )
  }

  const down = (pos: number) => (e: PointerEvent<HTMLDivElement>) => {
    if (
      e.button !== 0 ||
      (e.target as HTMLElement).closest("button, input, [role=slider]")
    )
      return
    e.currentTarget.setPointerCapture(e.pointerId)
    drag.current = { from: pos, to: pos, y: e.clientY, moved: false }
  }
  const over = (e: PointerEvent<HTMLDivElement>) => {
    const d = drag.current
    if (!d || !rows) return
    const dy = e.clientY - d.y
    if (!d.moved && Math.abs(dy) < 4) return
    d.moved = true
    d.to = Math.max(0, Math.min(rows.length - 1, d.from + Math.round(dy / 32)))
    setLanding({ from: d.from, to: d.to })
  }
  const up = () => {
    const d = drag.current
    drag.current = null
    setLanding(null)
    if (d?.moved && rows?.[d.from] && rows[d.to])
      move(rows[d.from].index, rows[d.to].index)
  }
  const keys = (pos: number) => (e: KeyboardEvent<HTMLDivElement>) => {
    if (
      !e.altKey ||
      e.defaultPrevented ||
      !rows ||
      (e.key !== "ArrowUp" && e.key !== "ArrowDown")
    )
      return
    const to = pos + (e.key === "ArrowUp" ? -1 : 1)
    if (!rows[to]) return
    e.preventDefault()
    move(rows[pos].index, rows[to].index)
  }

  const buttons = (
    <>
      {!p.region && (
        <StylesButton
          ids={ids}
          fills={fills}
          current={p.style?.id ?? null}
          revision={p}
        />
      )}
      <IconButton icon={Plus} tip={`Add ${noun}`} onClick={add} />
    </>
  )
  const headerMenu: MenuEntry[] = p.canPaste
    ? [
        {
          label: `Paste ${noun}`,
          onPick: () => void run(`${noun}.paste`, { ids }),
        },
      ]
    : []
  return (
    // The wrapper takes the section's place among the panel's sections, with its divider.
    <RightClick items={headerMenu} className="border-b last:border-b-0">
      <Section
        title={title}
        dim={p.empty}
        buttons={buttons}
        onAdd={p.empty ? add : undefined}
      >
        <div onContextMenu={keepMenu}>
          {p.style && !p.region && (
            <StyleChip
              ids={ids}
              fills={fills}
              id={p.style.id}
              name={p.style.name}
              revision={p}
            />
          )}
          {rows === null ? (
            <p className="flex h-8 items-center pr-2 pl-4 text-xs text-muted-foreground">
              Click + to replace mixed content
            </p>
          ) : (
            <div role="list" aria-label={`${title} list`}>
              {rows.map((row, pos) => (
                <div
                  key={row.index}
                  role="listitem"
                  aria-label={`${title} ${row.paint.label}`}
                  onPointerDown={down(pos)}
                  onPointerMove={over}
                  onPointerUp={up}
                  onPointerCancel={up}
                  onKeyDown={keys(pos)}
                  className={cn(
                    "relative flex h-8 items-center pr-2 pl-4",
                    landing?.from === pos && "opacity-50"
                  )}
                >
                  {landing && landing.to === pos && landing.from !== pos && (
                    <span
                      aria-hidden
                      className={cn(
                        "pointer-events-none absolute inset-x-4 h-0.5 rounded-full bg-primary",
                        landing.to < landing.from ? "top-0" : "bottom-0"
                      )}
                    />
                  )}
                  <PaintRowView
                    ids={ids}
                    fills={fills}
                    row={row}
                    revision={p}
                    open={openIndex === row.index}
                    setOpen={(o) => setOpen(o ? row.index : null)}
                    canPaste={p.canPaste}
                    onRemove={() => remove(row.index)}
                  />
                </div>
              ))}
            </div>
          )}
          {children}
        </div>
      </Section>
    </RightClick>
  )
}

/** A selected text range's fill (FigCraft's `range_fill`): its swatch and hex, or Mixed, and a
 * button back to the layer's fill. */
function RangeFillRow({ r, revision }: { r: RangeFill; revision: unknown }) {
  const [open, setOpen] = useState(false)
  const target = { t: "range", id: r.id, start: r.start, end: r.end }
  const p = r.paint
  return (
    <Section title="Fill">
      <div className="flex h-8 items-center gap-2 pr-2 pl-4">
        <div className="flex h-6 min-w-0 flex-1 items-center gap-2 rounded-[5px] bg-muted pr-1 pl-0.5">
          <PickerPopover
            paint={p}
            label="Text fill color"
            open={open}
            onOpenChange={setOpen}
            load={() =>
              act("paints", "picker", { target }) as Promise<Picker | null>
            }
            revision={revision}
            ids={[r.id]}
            onEdit={(edit: PaintEdit, phase: Phase) =>
              act("paints", "edit", { target, edit, phase })
            }
            onClose={() => void act("paints", "close")}
          />
          {p?.kind === "solid" && p.color ? (
            <HexField
              value={p.color.hex}
              label="Text fill color"
              className="flex-1"
              onCommit={(text) =>
                void act("paints", "hex", {
                  id: r.id,
                  start: r.start,
                  end: r.end,
                  text,
                })
              }
            />
          ) : (
            <span
              className={cn(
                "flex-1 truncate text-xs",
                !p && "text-muted-foreground"
              )}
            >
              {p ? p.label : "Mixed"}
            </span>
          )}
        </div>
        <IconButton
          icon={LinkOff}
          tip="Use the layer's fill"
          onClick={() =>
            void run("text.style", {
              id: r.id,
              start: r.start,
              end: r.end,
              textFills: null,
            })
          }
        />
      </div>
    </Section>
  )
}

export function Fill({ d }: { d: Design }) {
  if (!d.fill) return null
  if (d.fill.range) return <RangeFillRow r={d.fill.range} revision={d.fill} />
  return <PaintList ids={d.ids} p={d.fill} />
}
