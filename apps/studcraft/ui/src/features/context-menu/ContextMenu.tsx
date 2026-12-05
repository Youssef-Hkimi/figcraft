// The right-click menu, as FigCraft's (crates/ui-egui/src/menus.rs `popups`): rows 28 high with a
// leading column (a check or a padlock in Select layer), the shortcut at the right end, submenus
// for Select layer, Copy as and the agent's quick requests. What it holds is the bridge's; a greyed
// item StudCraft can't do yet says why on hover. Shift+F10 and the Menu key open it for the
// selection (the engine's `view.contextMenu`): at the layers panel's selected row when the panel
// has the keyboard, else below the selection on the canvas. The browser's own menu shows only in
// text fields.

import { useEffect, useMemo, useState } from "react"
import { Check, Lock } from "@/components/icons"
import { toast } from "sonner"

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from "@/components/ui/dropdown-menu"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import type { MenuEntry, SelectLayerRow } from "@/bridge"
import { getState, loop, onUiRequest } from "@/app/store"
import { onShow, openContextMenu, toCanvas, type Shown } from "./open"
import { cn } from "@/lib/utils"

const ROW = "h-7 min-h-7 rounded-lg py-0 pr-2.5 pl-7 text-xs data-disabled:pointer-events-auto"

/** Text fields keep the browser's own menu (cut, copy, paste). */
function editable(t: EventTarget | null): boolean {
  return t instanceof HTMLElement && (t.isContentEditable || t.closest("input, textarea") !== null)
}

function Why({ why, children }: { why: string | null; children: React.ReactElement }) {
  if (!why) return children
  return (
    <Tooltip>
      <TooltipTrigger render={children} />
      <TooltipContent side="right">{why}</TooltipContent>
    </Tooltip>
  )
}

function Entries({ entries, onPick }: { entries: MenuEntry[]; onPick: (id: string) => void }) {
  return entries.map((e, i) => {
    if (e.t === "separator") return <DropdownMenuSeparator key={i} />
    if (e.t === "submenu")
      return (
        <DropdownMenuSub key={i} disabled={!e.enabled}>
          <Why why={e.why}>
            <DropdownMenuSubTrigger disabled={!e.enabled} className={cn(ROW, "data-disabled:opacity-50")}>
              {e.label}
            </DropdownMenuSubTrigger>
          </Why>
          <DropdownMenuSubContent className="min-w-44">
            <Entries entries={e.items} onPick={onPick} />
          </DropdownMenuSubContent>
        </DropdownMenuSub>
      )
    return (
      <Why key={i} why={e.why}>
        <DropdownMenuItem disabled={!e.enabled} className={ROW} onClick={() => onPick(e.id)}>
          {e.label}
          {e.shortcut && <DropdownMenuShortcut className="pl-6 tracking-normal">{e.shortcut}</DropdownMenuShortcut>}
        </DropdownMenuItem>
      </Why>
    )
  })
}

/** Select layer: every layer under the pointer, nested ones further in. */
function SelectLayer({ rows, onPick }: { rows: SelectLayerRow[]; onPick: (id: string) => void }) {
  return (
    <DropdownMenuSub>
      <DropdownMenuSubTrigger className={ROW}>Select layer</DropdownMenuSubTrigger>
      <DropdownMenuSubContent className="max-w-72 min-w-44">
        {rows.map((r) => (
          <DropdownMenuItem
            key={r.id}
            aria-label={`${r.name}${r.checked ? ", selected" : ""}${r.locked ? ", locked" : ""}`}
            className={cn(ROW, "relative")}
            style={{ paddingLeft: 28 + 12 * r.depth }}
            onClick={() => onPick(r.id)}
          >
            <span aria-hidden className="absolute left-2 grid size-3 place-items-center">
              {r.checked ? <Check className="size-(--icon-dense)" /> : r.locked ? <Lock className="size-(--icon-dense)" /> : null}
            </span>
            <span className="truncate">{r.name}</span>
          </DropdownMenuItem>
        ))}
      </DropdownMenuSubContent>
    </DropdownMenuSub>
  )
}

export function ContextMenuRoot() {
  const [shown, setShown] = useState<Shown | null>(null)
  useEffect(() => onShow(setShown), [])

  // The browser's own menu (back, reload, print…) never shows over the app, except in text fields.
  useEffect(() => {
    const stop = (e: MouseEvent) => {
      if (!editable(e.target)) e.preventDefault()
    }
    document.addEventListener("contextmenu", stop)
    return () => document.removeEventListener("contextmenu", stop)
  }, [])

  // Shift+F10 or the Menu key.
  useEffect(
    () =>
      onUiRequest("contextMenu", () => {
        const tree = document.activeElement?.closest('[role="tree"]')
        const row = tree?.querySelector<HTMLElement>('[role="treeitem"][aria-selected="true"]')
        if (row) {
          const r = row.getBoundingClientRect()
          const at = { x: r.left + 40, y: r.bottom }
          void openContextMenu({ from: "keyboard", row: toCanvas(at.x, at.y) }, at)
        } else void openContextMenu({ from: "keyboard", row: null })
      }),
    []
  )

  const anchor = useMemo(
    () => (shown ? { getBoundingClientRect: () => DOMRect.fromRect({ x: shown.x, y: shown.y, width: 0, height: 0 }) } : null),
    [shown]
  )
  if (!shown || !anchor) return null

  const close = () => {
    setShown(null)
    shown.opener?.focus({ preventScroll: true })
  }
  const done = async (job: Promise<unknown> | undefined) => {
    try {
      await job
    } catch (e) {
      toast.error(String(e))
    }
    loop.kick()
  }
  const engine = getState().engine
  const pick = (id: string) => {
    close()
    void done(engine?.contextMenuRun(id, shown.menu.at))
  }
  const select = (id: string) => {
    close()
    void done(engine?.contextMenuSelect(id))
  }

  return (
    <DropdownMenu key={shown.key} open modal={false} onOpenChange={(open) => !open && close()}>
      {/* Kept inside the window, moved up or left as far as it must be (FigCraft's menu area is
          constrained to the screen), not scrolled. */}
      <DropdownMenuContent
        anchor={anchor}
        side="bottom"
        align="start"
        sideOffset={0}
        collisionAvoidance={{ side: "shift", align: "shift" }}
        aria-label="Context menu"
        className="max-h-[calc(100dvh-16px)] w-auto min-w-52"
      >
        <DropdownMenuGroup>
          {shown.menu.selectLayer.length > 0 && (
            <>
              <SelectLayer rows={shown.menu.selectLayer} onPick={select} />
              <DropdownMenuSeparator />
            </>
          )}
          <Entries entries={shown.menu.items} onPick={pick} />
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
