// The floating toolbar at the bottom of the canvas (FigCraft's `crates/ui-egui/src/toolbar.rs`): a
// pill 48 high, 12 above the canvas's bottom edge, on a 32 cell grid 8 apart. The main pill has the
// tool groups (each with its flyout), Actions, a divider and the mode switcher; vector edit mode,
// the shape builder and a view-only file swap in their own. What it shows is the bridge's
// (`toolbar.rs`); this draws it and sends the picks back.

import { useCallback, useEffect, useLayoutEffect, useRef, useState, type MouseEvent, type ReactElement, type ReactNode } from "react"
import { Check, ChevronDown, Eye, MessageCircle, Zap, type LucideIcon } from "@/components/icons"
import { toast } from "sonner"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { Toolbar as Bar, ToolGroup } from "@/bridge"
import { getState, loop, onUiRequest, useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { ActionsPalette } from "./ActionsPalette"
import { editIcon, MODES, toolIcon } from "./icons"

/** A mouse press on the toolbar leaves the keyboard with the canvas (its keys stay FigCraft's). */
const keepFocus = (e: MouseEvent) => e.preventDefault()

function focusCanvas() {
  document.querySelector<HTMLElement>('[role="application"][aria-label="Canvas"]')?.focus()
}

function pick(tool: string, group?: string) {
  loop.push(group ? { t: "tool", tool, group } : { t: "tool", tool })
  loop.kick()
}

async function run(id: string, params: Record<string, unknown> = {}) {
  const engine = getState().engine
  if (!engine) return
  try {
    await engine.run(id, params)
  } catch (e) {
    toast.error(String(e))
  }
  loop.kick()
}

/** A tooltip above `children`: the label, then the shortcut dimmed. */
function Tip({ label, keys, children }: { label: string; keys?: string; children: ReactElement }) {
  return (
    <Tooltip>
      <TooltipTrigger render={children} />
      <TooltipContent side="top" sideOffset={14}>
        {label}
        {keys ? <span className="text-background/60">{keys}</span> : null}
      </TooltipContent>
    </Tooltip>
  )
}

const cellClass =
  "grid size-8 shrink-0 place-items-center rounded-[5px] text-foreground outline-none transition-colors hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring data-[active=true]:bg-primary data-[active=true]:text-primary-foreground aria-disabled:text-muted-foreground/50 aria-disabled:hover:bg-transparent"

/** A square tool button: filled while its tool is on; greyed with the reason when StudCraft can't
 * use it yet. */
function Cell({
  icon: Icon,
  label,
  keys,
  active,
  off,
  onClick,
}: {
  icon: LucideIcon
  label: string
  keys?: string
  active: boolean
  off?: string | null
  onClick: (e: MouseEvent<HTMLButtonElement>) => void
}) {
  return (
    <Tip label={off ? `${label} · ${off}` : label} keys={off ? undefined : keys}>
      <button
        type="button"
        aria-label={label}
        aria-pressed={active}
        aria-disabled={off ? true : undefined}
        data-active={active}
        className={cellClass}
        onMouseDown={keepFocus}
        onClick={(e) => (off ? toast(off) : onClick(e))}
      >
        <Icon className="size-[18px]" strokeWidth={1.75} />
      </button>
    </Tip>
  )
}

function Divider() {
  return <div aria-hidden className="h-8 w-px shrink-0 bg-border" />
}

const Pill = ({ label, children, ref }: { label: string; children: ReactNode; ref?: React.Ref<HTMLDivElement> }) => (
  <div
    ref={ref}
    role="toolbar"
    aria-label={label}
    className="absolute bottom-3 left-1/2 z-10 flex h-12 max-w-[calc(100%-16px)] -translate-x-1/2 items-center gap-2 overflow-x-auto rounded-[13px] border bg-background px-2 shadow-lg [scrollbar-width:none]"
  >
    {children}
  </div>
)

/** Tool group `g`: its button (the tool it shows) and, with several tools, the caret that opens
 * its flyout above the pill, aligned with the button. */
function Group({ g, tool, places }: { g: ToolGroup; tool: string; places: boolean }) {
  const [open, setOpen] = useState(false)
  const Icon = toolIcon(g.shown.id)
  return (
    <div className="flex shrink-0 items-center gap-0.5">
      <Cell
        icon={Icon}
        label={g.shown.label}
        keys={g.shown.keys}
        active={g.active}
        off={g.shown.off}
        onClick={(e) => {
          // Enter (a keyboard click) on the shape or frame tool already chosen places one.
          if (g.active && places && e.detail === 0) {
            void run("tool.place").then(focusCanvas)
          } else {
            pick(g.shown.id)
          }
        }}
      />
      {g.tools.length > 0 && (
        <DropdownMenu
          open={open}
          onOpenChange={(o) => {
            setOpen(o)
            if (!o) requestAnimationFrame(focusCanvas)
          }}
        >
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                aria-label={g.name}
                onMouseDown={keepFocus}
                className="grid h-8 w-4 place-items-center rounded-[4px] text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring data-popup-open:bg-accent"
              />
            }
          >
            <ChevronDown className="size-(--icon-dense)" strokeWidth={1.75} />
          </DropdownMenuTrigger>
          <DropdownMenuContent side="top" align="start" alignOffset={-34} sideOffset={16} className="w-[220px] rounded-[13px] p-2">
            <DropdownMenuGroup>
              {g.tools.map((t) => {
                const ToolIcon = toolIcon(t.id)
                return (
                  <DropdownMenuItem
                    key={t.id}
                    className={cn("h-8 gap-0 rounded-[5px] px-0 text-xs", t.off && "text-muted-foreground")}
                    onClick={() => (t.off ? toast(t.off) : pick(t.id, g.key))}
                  >
                    <span className="grid w-5 place-items-center">{t.id === tool && <Check className="size-(--icon-dense)" />}</span>
                    <ToolIcon className="ml-1 size-4" strokeWidth={1.75} />
                    <span className="ml-2 truncate">{t.label}</span>
                    <DropdownMenuShortcut className="pr-2 text-xs tracking-normal">{t.off ? "" : t.keys}</DropdownMenuShortcut>
                  </DropdownMenuItem>
                )
              })}
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </div>
  )
}

/** Draw · Design · Prototype · Animation · Inspect: StudCraft has the first two. */
function Modes({ mode }: { mode: "draw" | "design" }) {
  return (
    <div role="group" aria-label="Mode" className="flex h-8 shrink-0 rounded-[5px] bg-muted">
      {MODES.map(({ id, label, icon: Icon }) => {
        const on = id === mode
        const live = id === "draw" || id === "design"
        return (
          <Tip key={id} label={live ? label : `${label} · not in StudCraft yet`}>
            <button
              type="button"
              aria-label={label}
              aria-pressed={on}
              aria-disabled={live ? undefined : true}
              onMouseDown={keepFocus}
              onClick={() => {
                if (!live) return toast(`${label} is not in StudCraft yet`)
                loop.push({ t: "mode", mode: id as "draw" | "design" })
                loop.kick()
              }}
              className={cn(
                "grid size-8 place-items-center rounded-[5px] text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring",
                on ? "text-foreground" : "hover:bg-accent",
                !live && "text-muted-foreground/40 hover:bg-transparent",
              )}
            >
              <span className={cn("grid size-7 place-items-center rounded-[3px]", on && "bg-background")}>
                <Icon className="size-(--icon-dense)" strokeWidth={1.75} />
              </span>
            </button>
          </Tip>
        )
      })}
    </div>
  )
}

/** The pill with the editing tools and Done (vector edit). */
function EditBar({ bar }: { bar: Extract<Bar, { bar: "edit" }> }) {
  return (
    <Pill label="Edit tools">
      {bar.tools.map((t) => (
        <Cell key={t.id} icon={editIcon(t.id)} label={t.tip} active={t.active} onClick={() => void run("vector.edit.tool", { tool: t.id })} />
      ))}
      <Done tip={bar.done} onClick={() => void run("vector.edit.end")} />
    </Pill>
  )
}

/** A divider and the Done button. */
function Done({ tip, onClick }: { tip: string; onClick: () => void }) {
  const [label, keys] = tip.split("  ")
  return (
    <>
      <Divider />
      <Tip label={label} keys={keys}>
        <button
          type="button"
          onMouseDown={keepFocus}
          onClick={onClick}
          className="h-7 w-14 shrink-0 rounded-md bg-primary text-xs font-semibold text-primary-foreground outline-none hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring"
        >
          Done
        </button>
      </Tip>
    </>
  )
}

/** The shape builder's pill: Merge or Remove, its hint and Done. */
function BuilderBar({ bar }: { bar: Extract<Bar, { bar: "builder" }> }) {
  return (
    <Pill label="Shape builder">
      <Cell icon={toolIcon("shapeBuilder")} label="Merge regions" active={!bar.remove} onClick={() => void run("shapeBuilder.mode", { mode: "merge" })} />
      <Cell icon={editIcon("eraser")} label="Remove regions" active={bar.remove} onClick={() => void run("shapeBuilder.mode", { mode: "remove" })} />
      <Divider />
      <span className="shrink-0 text-xs whitespace-nowrap text-muted-foreground">{bar.hint}</span>
      <Done tip={bar.done} onClick={() => pick("move")} />
    </Pill>
  )
}

/** A file you can't edit now: moving around (and commenting) and why. */
function ViewBar({ bar }: { bar: Extract<Bar, { bar: "view" }> }) {
  const BadgeIcon = bar.tools.some((t) => t.id === "comment") ? MessageCircle : Eye
  return (
    <Pill label="Tools">
      {bar.tools.map((t) => (
        <Cell key={t.id} icon={toolIcon(t.id)} label={t.label} keys={t.keys} active={t.id === bar.tool} off={t.off} onClick={() => pick(t.id)} />
      ))}
      <Divider />
      <Tip label={bar.why}>
        <span role="status" className="flex h-[26px] shrink-0 items-center gap-1.5 rounded-full bg-muted px-3 text-xs font-semibold">
          <BadgeIcon className="size-3.5 text-muted-foreground" />
          {bar.label}
        </span>
      </Tip>
    </Pill>
  )
}

export function Toolbar() {
  const bar = useApp((s) => s.toolbar)
  const [palette, setPalette] = useState(false)
  const pill = useRef<HTMLDivElement>(null)
  const actions = useRef<HTMLButtonElement>(null)
  const [width, setWidth] = useState(0)
  const close = useCallback(() => {
    setPalette(false)
    requestAnimationFrame(focusCanvas)
  }, [])

  // Ctrl+K and Ctrl+/ (the engine's `app.actions`, also from the palette or an agent) ask for it.
  useEffect(() => onUiRequest("palette.actions", () => setPalette((p) => !p)), [])

  // The palette is as wide as the pill.
  useLayoutEffect(() => {
    const el = pill.current
    if (!el) return
    const ro = new ResizeObserver(() => setWidth(el.offsetWidth))
    ro.observe(el)
    return () => ro.disconnect()
  }, [bar?.bar])

  if (!bar) return null
  if (bar.bar === "edit") return <EditBar bar={bar} />
  if (bar.bar === "builder") return <BuilderBar bar={bar} />
  if (bar.bar === "view") return <ViewBar bar={bar} />
  return (
    <>
      <Pill label="Tools" ref={pill}>
        {bar.groups.map((g) => (
          <Group key={g.key} g={g} tool={bar.tool} places={bar.places} />
        ))}
        <Tip label="Actions" keys="Ctrl+K">
          <button
            ref={actions}
            type="button"
            aria-label="Actions"
            aria-expanded={palette}
            data-active={palette}
            className={cellClass}
            onMouseDown={keepFocus}
            onClick={() => (palette ? close() : setPalette(true))}
          >
            <Zap className="size-[18px]" strokeWidth={1.75} />
          </button>
        </Tip>
        <Divider />
        <Modes mode={bar.mode} />
      </Pill>
      {palette && <ActionsPalette width={width} onClose={close} toggle={actions.current} />}
    </>
  )
}
