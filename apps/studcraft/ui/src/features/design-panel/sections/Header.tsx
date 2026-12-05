// The design panel's header (FigCraft's `panels/right.rs` `header`, `named_component`,
// `label_hover`): the selection's type (or Mixed, or a lone component's name with its icon), the
// frame/group switch with a frame's size presets, a frame's Swap orientation, Fit to contents and
// handoff status, and the component, mask and boolean quick actions. Then what FigCraft's
// component panel shows here (`panels/component_panel.rs` `instance_section`): Combine as variants,
// and its editors StudCraft doesn't have yet, greyed. What shows is the bridge's
// (`design/header.rs`); edits are engine commands (`run`, `setProps`).
//
// `FrameToolPanel` is the Frame tool's panel (FigCraft's `panels/frame_presets.rs` `panel`), from
// `act("header", "frameTool")`.

import { useEffect, useState } from "react"
import {
  Boxes,
  ChevronDown,
  ChevronRight,
  Code,
  Component,
  Contrast,
  Fullscreen,
  RotateCw,
  SquaresExclude,
  SquaresIntersect,
  SquaresSubtract,
  SquaresUnite,
  type LucideIcon,
} from "@/components/icons"

import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"
import type { Design } from "@/bridge"
import type {
  Command,
  FrameTool,
  Header as H,
  Preset,
} from "@/design-model/header"
import { useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { act, IconButton, run, setProps, Tip } from "../fields"
import { StatusItems } from "./SectionNode"

const BOOL_ICONS: Record<string, LucideIcon> = {
  union: SquaresUnite,
  subtract: SquaresSubtract,
  intersect: SquaresIntersect,
  exclude: SquaresExclude,
}

/** A command's tooltip with its key, as FigCraft's `shortcuts::tip` writes it. */
const tip = (c: Command) => (c.keys ? `${c.label}  ${c.keys}` : c.label)

/** The presets by category, in their order. */
function byCategory(presets: Preset[]): [string, Preset[]][] {
  const out: [string, Preset[]][] = []
  for (const p of presets) {
    const last = out[out.length - 1]
    if (last && last[0] === p.category) last[1].push(p)
    else out.push([p.category, [p]])
  }
  return out
}

/** The type menu: Frame or Group (checked), then a frame's size presets. */
function TypeMenu({ ids, h }: { ids: string[]; h: H }) {
  const frame = h.menu === "frame"
  return (
    <DropdownMenuContent
      align="start"
      className={cn("max-h-[420px]", frame ? "w-[260px]" : "w-[180px]")}
    >
      {(
        [
          [true, "Frame", "object.convertToFrame"],
          [false, "Group", "object.convertToGroup"],
        ] as const
      ).map(([toFrame, label, cmd]) => (
        <DropdownMenuCheckboxItem
          key={cmd}
          closeOnClick
          className="text-xs"
          checked={toFrame === frame}
          onClick={() => {
            if (toFrame !== frame) void run(cmd, { ids })
          }}
        >
          {label}
        </DropdownMenuCheckboxItem>
      ))}
      {frame &&
        byCategory(h.presets).map(([cat, list]) => (
          <DropdownMenuGroup key={cat}>
            <DropdownMenuSeparator />
            <DropdownMenuLabel className="text-xs font-semibold">
              {cat}
            </DropdownMenuLabel>
            {list.map((p) => (
              <DropdownMenuItem
                key={p.name}
                className="text-xs"
                onClick={() =>
                  void setProps(ids, { width: p.width, height: p.height })
                }
              >
                {p.name}
                <DropdownMenuShortcut>{p.size}</DropdownMenuShortcut>
              </DropdownMenuItem>
            ))}
          </DropdownMenuGroup>
        ))}
    </DropdownMenuContent>
  )
}

/** The type label: a lone component's icon and name, or the type. Its hover (FigCraft's
 * `label_hover`): a component's type (and its name when cut short), else the label when cut short. */
function Label({ ids, h }: { ids: string[]; h: H }) {
  const [cut, setCut] = useState(false)
  const hover = h.kind
    ? cut
      ? `${h.kind} · ${h.label}`
      : h.kind
    : cut
      ? h.label
      : ""
  const Icon = h.icon === "componentSet" ? Boxes : Component
  const body = (
    <>
      {h.icon && (
        <Icon className="size-(--icon-dense) shrink-0 text-component" strokeWidth={1.5} />
      )}
      <span
        className="truncate"
        style={h.maxWidth !== null ? { maxWidth: h.maxWidth } : undefined}
        onPointerEnter={(e) =>
          setCut(e.currentTarget.scrollWidth > e.currentTarget.clientWidth)
        }
      >
        {h.label}
      </span>
      {h.menu && (
        <ChevronDown className="size-2.5 shrink-0 text-muted-foreground" />
      )}
    </>
  )
  const box = cn(
    "flex h-6 min-w-0 shrink-0 items-center gap-2 rounded-[5px] px-2 text-[13px] font-semibold outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring",
    h.maxWidth === null && "w-[120px]"
  )
  const trigger = h.menu ? (
    <DropdownMenuTrigger
      render={
        <button
          type="button"
          aria-label={`${h.label}: change type`}
          className={box}
        />
      }
    >
      {body}
    </DropdownMenuTrigger>
  ) : (
    <span
      tabIndex={hover ? 0 : undefined}
      aria-label={h.kind ? `${h.label}, ${h.kind}` : h.label}
      className={box}
    >
      {body}
    </span>
  )
  const withTip = (
    <Tooltip disabled={!hover}>
      <TooltipTrigger render={trigger} />
      <TooltipContent side="bottom">{hover}</TooltipContent>
    </Tooltip>
  )
  return h.menu ? (
    <DropdownMenu>
      {withTip}
      <TypeMenu ids={ids} h={h} />
    </DropdownMenu>
  ) : (
    withTip
  )
}

/** A single frame's handoff status button (FigCraft's `section_panel::status_icon`). */
function StatusButton({ ids, h }: { ids: string[]; h: H }) {
  const s = h.status
  if (!s) return null
  const label = `Status: ${s.label}`
  return (
    <DropdownMenu>
      <Tip tip={label}>
        <DropdownMenuTrigger
          render={
            <button
              type="button"
              aria-label={label}
              className="grid size-6 shrink-0 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            />
          }
        >
          <Code
            className={cn(
              "size-(--icon-dense)",
              s.tone === "changed" && "text-canvas-dev-changed",
              s.tone === "ready" && "text-canvas-accent"
            )}
            strokeWidth={1.5}
          />
        </DropdownMenuTrigger>
      </Tip>
      <DropdownMenuContent className="w-40">
        <StatusItems ids={ids} status={s} />
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

const QA_BUTTON =
  "flex h-6 shrink-0 items-center justify-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"

/** The quick actions at the header's end: create component (a menu for several layers), use as
 * mask, and the boolean menu (its button shows the operation in use). */
function QuickActions({ h }: { h: H }) {
  const BoolIcon = BOOL_ICONS[h.boolOp] ?? SquaresUnite
  return (
    <div className="ml-auto flex shrink-0 gap-0.5">
      {h.createMenu.length > 0 ? (
        <DropdownMenu>
          <Tip tip={tip(h.create)}>
            <DropdownMenuTrigger
              render={
                <button
                  type="button"
                  aria-label={tip(h.create)}
                  className={cn(QA_BUTTON, "w-[34px] gap-0.5")}
                />
              }
            >
              <Component className="size-(--icon-dense)" strokeWidth={1.5} />
              <ChevronDown className="size-2 text-muted-foreground" />
            </DropdownMenuTrigger>
          </Tip>
          <DropdownMenuContent align="end" className="w-60">
            {h.createMenu.map((c) => (
              <DropdownMenuItem
                key={c.id}
                className="text-xs"
                onClick={() => void run(c.id)}
              >
                {c.label}
                {c.keys && (
                  <DropdownMenuShortcut>{c.keys}</DropdownMenuShortcut>
                )}
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
      ) : (
        <IconButton
          icon={Component}
          tip={tip(h.create)}
          onClick={() => void run(h.create.id)}
        />
      )}
      <IconButton
        icon={Contrast}
        tip={tip(h.mask)}
        onClick={() => void run(h.mask.id)}
      />
      <DropdownMenu>
        <Tip tip="Boolean groups">
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                aria-label="Boolean groups"
                className={cn(QA_BUTTON, "w-6")}
              />
            }
          >
            <BoolIcon className="size-3.5" strokeWidth={1.5} />
          </DropdownMenuTrigger>
        </Tip>
        <DropdownMenuContent align="end" className="w-48">
          {h.bools.map((b) => {
            const Icon = BOOL_ICONS[b.op] ?? SquaresUnite
            const row = (
              <>
                <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
                {b.command.label}
                {b.command.keys && (
                  <DropdownMenuShortcut>{b.command.keys}</DropdownMenuShortcut>
                )}
              </>
            )
            return b.on === null ? (
              <DropdownMenuItem
                key={b.op}
                className="text-xs"
                onClick={() => void run(b.command.id)}
              >
                {row}
              </DropdownMenuItem>
            ) : (
              <DropdownMenuCheckboxItem
                key={b.op}
                closeOnClick
                className="text-xs"
                checked={b.on}
                onClick={() => void run(b.command.id)}
              >
                {row}
              </DropdownMenuCheckboxItem>
            )
          })}
          <DropdownMenuItem
            className="pl-7.5 text-xs"
            onClick={() => void run(h.flatten.id)}
          >
            {h.flatten.label}
            {h.flatten.keys && (
              <DropdownMenuShortcut>{h.flatten.keys}</DropdownMenuShortcut>
            )}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  )
}

export function Header({ d }: { d: Design }) {
  const h = d.header
  if (!h) return null
  const ids = d.ids
  const combine = h.combine
  return (
    <section aria-label="Selection" className="border-b">
      <div className="flex h-10 items-center gap-0.5 px-2">
        <Label ids={ids} h={h} />
        {h.frame && (
          <>
            <IconButton
              icon={RotateCw}
              tip="Swap orientation"
              onClick={() => void run("frame.swapOrientation", { ids })}
            />
            <IconButton
              icon={Fullscreen}
              tip={tip(h.fit)}
              onClick={() => void run(h.fit.id, { ids })}
            />
            <StatusButton ids={ids} h={h} />
          </>
        )}
        <QuickActions h={h} />
      </div>
      {combine && (
        <div className="flex h-8 items-center pr-2 pl-4">
          <button
            type="button"
            aria-label={combine.label}
            onClick={() => void run(combine.id, { ids })}
            className="flex h-6 w-40 items-center gap-1.5 rounded-[5px] bg-muted px-1.5 text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Boxes
              className="size-(--icon-dense) text-muted-foreground"
              strokeWidth={1.5}
            />
            <span className="truncate">{combine.label}</span>
          </button>
        </div>
      )}
      {h.notYet.map((part) => (
        <div key={part} className="flex h-9 items-center border-t pr-2 pl-4">
          <Tip tip={`${part} is not in StudCraft yet`}>
            <span
              tabIndex={0}
              aria-disabled
              aria-label={`${part} (not in StudCraft yet)`}
              className="text-xs font-semibold text-muted-foreground/60 outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              {part}
            </span>
          </Tip>
        </div>
      ))}
    </section>
  )
}

/**
 * The Frame tool's panel (FigCraft's `frame_presets.rs` `panel`): New from selection (wraps the
 * selected layers in a frame), then the presets by category (the first open); a preset adds a
 * frame of its size next to the page's frames. Both return to the Move tool.
 */
export function FrameToolPanel() {
  const selection = useApp((s) => s.selection)
  const revision = useApp((s) => s.revision)
  const [tool, setTool] = useState<FrameTool | null>(null)
  const [open, setOpen] = useState<Record<string, boolean>>({})
  useEffect(() => {
    let live = true
    void act("header", "frameTool").then(
      (t) => live && setTool((t as FrameTool | undefined) ?? null)
    )
    return () => {
      live = false
    }
  }, [selection, revision])
  if (!tool) return null
  const cats = byCategory(tool.presets)
  return (
    <section aria-label="Frame" className="pb-2">
      <div className="flex h-10 items-center pr-2 pl-4">
        <h3 className="text-xs font-semibold">Frame</h3>
      </div>
      <div className="pr-2 pb-1 pl-4">
        <button
          type="button"
          disabled={!tool.canFrame}
          onClick={() => void act("header", "fromSelection")}
          className="h-6 rounded-[5px] border px-2 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:text-muted-foreground/50 disabled:hover:bg-transparent"
        >
          New from selection
        </button>
      </div>
      {cats.map(([cat, list], i) => {
        const shown = open[cat] ?? i === 0
        return (
          <div key={cat}>
            <button
              type="button"
              aria-expanded={shown}
              onClick={() => setOpen({ ...open, [cat]: !shown })}
              className="mx-2 flex h-8 w-[calc(100%-16px)] items-center gap-1.5 rounded-[5px] px-2 text-xs font-semibold outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            >
              {shown ? (
                <ChevronDown className="size-2.5 text-muted-foreground" />
              ) : (
                <ChevronRight className="size-2.5 text-muted-foreground" />
              )}
              {cat}
            </button>
            {shown &&
              list.map((p) => (
                <button
                  key={p.name}
                  type="button"
                  aria-label={`${p.name}, ${p.size}`}
                  onClick={() => void act("header", "preset", { name: p.name, device: p.device })}
                  className="mx-2 flex h-7 w-[calc(100%-16px)] items-center rounded-[5px] pr-2 pl-6 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                >
                  {p.name}
                  <span className="ml-auto text-muted-foreground">
                    {p.size}
                  </span>
                </button>
              ))}
          </div>
        )
      })}
    </section>
  )
}
