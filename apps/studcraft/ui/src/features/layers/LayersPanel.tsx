// The layers panel (prototype v4's look, FigCraft's behaviour). Which rows show and what a click,
// an arrow key or a drop does are FigCraft's rules, run in the bridge (`layerRows`, `layerClick`,
// `layerKey`, `layerDrop`); every change is an engine command (`select.set`, `object.rename`,
// `object.toggleVisible`, `object.toggleLock`, `layers.reparent`). Other keys go to FigCraft's keymap,
// as on the canvas.

import { createElement, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from "react"
import { ChevronRight, Eye, EyeOff, Layers, Lock, LockOpen, Search } from "@/components/icons"
import { toast } from "sonner"

import type { LayerRow } from "@/bridge"
import { Input } from "@/components/ui/input"
import { loop, onUiRequest, useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { openContextMenu, toCanvas } from "@/features/context-menu"
import { layerIcon } from "./icons"
import { PagesSection } from "./PagesSection"

/** Indent per level and the row's left padding, in CSS pixels. */
const INDENT = 12
const PAD = 4
/** A press moves this far before it is a drag. */
const DRAG_PX = 4
/** Holding a drag over a closed row this long opens it (FigCraft: 0.6 s). */
const HOLD_MS = 600

type Zone = -1 | 0 | 1

interface Press {
  id: string
  x: number
  y: number
  shift: boolean
  toggle: boolean
  pointer: number
}

interface Drag {
  ids: string[]
  over: { id: string; zone: Zone; depth: number } | null
}

const keysOf = (e: { shiftKey: boolean; altKey: boolean; ctrlKey: boolean; metaKey: boolean }) => ({
  shift: e.shiftKey,
  alt: e.altKey,
  ctrl: e.ctrlKey,
  meta: e.metaKey,
})

export function LayersPanel() {
  const engine = useApp((s) => s.engine)
  const revision = useApp((s) => s.revision)
  const selection = useApp((s) => s.selection)
  const uid = useApp((s) => s.file?.uid)
  const page = useApp((s) => s.file?.page)
  const [filter, setFilter] = useState("")
  const [rows, setRows] = useState<LayerRow[]>([])
  const [bump, setBump] = useState(0)
  const [renaming, setRenaming] = useState<string | null>(null)
  const [drag, setDrag] = useState<Drag | null>(null)
  const list = useRef<HTMLDivElement>(null)
  const press = useRef<Press | null>(null)
  const hold = useRef<{ id: string; timer: number } | null>(null)
  const refresh = () => setBump((b) => b + 1)

  // The rows follow the document, the selection, the page and the filter.
  useEffect(() => {
    if (!engine || uid === undefined) return
    let live = true
    engine
      .layerRows(filter)
      .then((r) => {
        if (!live) return
        setRows(r.rows)
        if (r.reveal) requestAnimationFrame(() => list.current?.querySelector(`[data-row-id="${r.reveal}"]`)?.scrollIntoView({ block: "nearest" }))
      })
      .catch(() => {})
    return () => {
      live = false
    }
  }, [engine, revision, selection, uid, page, filter, bump])

  // Rename asked for by a key on the canvas (F2, Ctrl+R): the bridge opened the rows above it.
  useEffect(
    () =>
      onUiRequest("layers.rename", (d) => {
        const ids = Array.isArray(d.ids) ? d.ids : []
        if (ids.length) setRenaming(String(ids[0]))
        refresh()
      }),
    []
  )

  const run = async (id: string, params: Record<string, unknown>) => {
    if (!engine) return
    try {
      await engine.run(id, params)
    } catch (e) {
      toast.error(String(e))
    }
    loop.kick()
  }

  const rowAt = (x: number, y: number) => {
    const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-row-id]")
    return el && list.current?.contains(el) ? el : null
  }

  const stopHold = () => {
    if (hold.current) window.clearTimeout(hold.current.timer)
    hold.current = null
  }

  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return
    const el = (e.target as HTMLElement).closest<HTMLElement>("[data-row-id]")
    if (!el || (e.target as HTMLElement).closest("button, input")) return
    const id = el.dataset.rowId ?? ""
    if (id === renaming) return
    list.current?.focus()
    // The pointer is captured only once a drag starts, so a double-click still reaches the name.
    press.current = { id, x: e.clientX, y: e.clientY, shift: e.shiftKey, toggle: e.ctrlKey || e.metaKey, pointer: e.pointerId }
  }

  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    const p = press.current
    if (!p) return
    if (!drag) {
      if (Math.hypot(e.clientX - p.x, e.clientY - p.y) < DRAG_PX) return
      e.currentTarget.setPointerCapture(e.pointerId)
      // A selected row drags the selection; any other row moves alone.
      setDrag({ ids: selection.includes(p.id) ? selection : [p.id], over: null })
      return
    }
    // Scroll when the pointer is near the list's top or bottom edge.
    const box = list.current?.getBoundingClientRect()
    if (box && list.current) {
      if (e.clientY < box.top + 24) list.current.scrollTop -= 8
      else if (e.clientY > box.bottom - 24) list.current.scrollTop += 8
    }
    const el = rowAt(e.clientX, e.clientY)
    const row = el && rows.find((r) => r.id === el.dataset.rowId)
    if (!el || !row) {
      stopHold()
      setDrag({ ...drag, over: null })
      return
    }
    const r = el.getBoundingClientRect()
    const rel = (e.clientY - r.top) / r.height
    const zone: Zone = row.container && rel >= 0.25 && rel < 0.75 ? 0 : rel < 0.5 ? -1 : 1
    // Holding over a closed frame or group opens it, to drop deeper inside.
    if (zone === 0 && row.has_kids && !row.open) {
      if (hold.current?.id !== row.id) {
        stopHold()
        const id = row.id
        hold.current = {
          id,
          timer: window.setTimeout(() => {
            void engine?.layerOpen(id, true, false).then(refresh)
          }, HOLD_MS),
        }
      }
    } else stopHold()
    const over = drag.over
    if (!over || over.id !== row.id || over.zone !== zone) setDrag({ ...drag, over: { id: row.id, zone, depth: row.depth } })
  }

  const onPointerUp = async (e: PointerEvent<HTMLDivElement>) => {
    const p = press.current
    press.current = null
    stopHold()
    if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId)
    if (!p || !engine) return
    if (drag) {
      const over = drag.over
      setDrag(null)
      if (!over || drag.ids.includes(over.id)) return
      try {
        await engine.layerDrop({ ids: drag.ids, target: over.id, zone: over.zone, filter })
      } catch (err) {
        toast.error("Can't move the layers there", { description: String(err) })
      }
      loop.kick()
      return
    }
    await engine.layerClick({ id: p.id, shift: p.shift, toggle: p.toggle, filter }).catch((err) => toast.error(String(err)))
    loop.kick()
  }

  const onKeyDown = async (e: KeyboardEvent<HTMLDivElement>) => {
    if (renaming || !engine) return
    if (e.key === "Escape" && drag) {
      e.preventDefault()
      press.current = null
      stopHold()
      setDrag(null)
      return
    }
    if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key)) {
      e.preventDefault()
      e.stopPropagation()
      await engine.layerKey(e.key, e.shiftKey, filter).catch(() => false)
      refresh()
      loop.kick()
      return
    }
    if (e.key === "F2" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) {
      e.preventDefault()
      e.stopPropagation()
      const first = rows.find((r) => selection.includes(r.id))
      if (first) setRenaming(first.id)
      return
    }
    if (e.key === "Tab" || ["Shift", "Control", "Alt", "Meta"].includes(e.key)) return
    // Everything else is FigCraft's keymap, as on the canvas (Delete, Ctrl+G, Escape…).
    e.stopPropagation()
    if (!e.key.startsWith("F")) e.preventDefault()
    loop.push({ t: "key", key: e.key, keys: keysOf(e), repeat: e.repeat })
  }

  /** Rename the next (or previous) row: Tab moves the rename, wrapping at the end. */
  const renameNext = (id: string, dir: 1 | -1) => {
    const i = rows.findIndex((r) => r.id === id)
    const next = dir > 0 ? rows[(i + 1) % rows.length] : i > 0 ? rows[i - 1] : null
    setRenaming(next?.id ?? null)
  }

  // With no file open there are no rows (the last file's stay in state until the next list).
  const shownRows = uid === undefined ? [] : rows

  return (
    <aside className="flex w-64 shrink-0 flex-col border-r bg-background" aria-label="Layers">
      <div className="flex items-center gap-2 border-b px-3 py-2.5">
        <Layers className="size-(--icon-dense) text-muted-foreground" />
        <h2 className="text-sm font-medium">Layers</h2>
      </div>
      {uid !== undefined && <PagesSection />}
      <div className="relative border-b p-2">
        <Search className="pointer-events-none absolute top-1/2 left-4.5 size-(--icon-dense) -translate-y-1/2 text-muted-foreground" />
        <Input
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          onKeyDown={(e) => e.key === "Escape" && setFilter("")}
          placeholder="Find layers"
          aria-label="Find layers"
          className="h-8 pl-8"
        />
      </div>
      <div
        ref={list}
        role="tree"
        aria-label="Layers"
        aria-multiselectable="true"
        tabIndex={0}
        className="min-h-0 flex-1 overflow-y-auto p-1.5 outline-none select-none focus-visible:ring-2 focus-visible:ring-ring/30 focus-visible:ring-inset"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={() => {
          press.current = null
          stopHold()
          setDrag(null)
        }}
        onKeyDown={onKeyDown}
        onContextMenu={(e) => {
          // A right-click on a row opens FigCraft's menu for that row (selected alone if it
          // wasn't). From the keyboard the engine's `view.contextMenu` opens it at the row.
          if ((e.target as HTMLElement).closest("input")) return
          e.preventDefault()
          const el = (e.target as HTMLElement).closest<HTMLElement>("[data-row-id]")
          if (e.button !== 2 || !el?.dataset.rowId) return
          const [x, y] = toCanvas(e.clientX, e.clientY)
          void openContextMenu({ from: "layer", click: { id: el.dataset.rowId, filter }, x, y }, { x: e.clientX, y: e.clientY }).then(refresh)
        }}
      >
        {shownRows.map((row, i) => (
          <Row
            key={row.id}
            row={row}
            prev={shownRows[i - 1]}
            next={shownRows[i + 1]}
            drop={drag?.over?.id === row.id ? drag.over.zone : null}
            renaming={renaming === row.id}
            onToggleOpen={(deep) => void engine?.layerOpen(row.id, !row.open, deep).then(refresh)}
            onEye={() => void run("object.toggleVisible", { ids: [row.id] })}
            onLock={() => void run("object.toggleLock", { ids: [row.id] })}
            onRename={() => setRenaming(row.id)}
            onZoom={async () => {
              await run("select.set", { ids: [row.id] })
              await run("view.zoomSelection", {})
            }}
            onRenamed={(name, then) => {
              if (name && name !== row.name) void run("object.rename", { ids: [row.id], name })
              if (then === "next") renameNext(row.id, 1)
              else if (then === "prev") renameNext(row.id, -1)
              else {
                setRenaming(null)
                list.current?.focus()
              }
            }}
          />
        ))}
        {uid !== undefined && shownRows.length === 0 && (
          <p className="px-2 py-6 text-center text-xs text-muted-foreground">{filter ? `No layer called "${filter.trim()}"` : "This page has no layers yet."}</p>
        )}
        {uid === undefined && <p className="px-2 py-6 text-center text-xs text-muted-foreground">Open a file to see its layers.</p>}
      </div>
    </aside>
  )
}

interface RowProps {
  row: LayerRow
  prev?: LayerRow
  next?: LayerRow
  /** A drag shows where it would land: above (-1), into (0) or below (1) this row. */
  drop: Zone | null
  renaming: boolean
  onToggleOpen: (deep: boolean) => void
  onEye: () => void
  onLock: () => void
  onRename: () => void
  onZoom: () => void
  onRenamed: (name: string, then: "next" | "prev" | null) => void
}

function Row({ row, prev, next, drop, renaming, onToggleOpen, onEye, onLock, onRename, onZoom, onRenamed }: RowProps) {
  const shown = row.visible && !row.dimmed
  const tint = row.component || row.slot
  // Rows under one selected layer share a background with rounded outer corners.
  const grouped = row.root !== null
  const first = !prev || prev.root !== row.root
  const last = !next || next.root !== row.root
  const done = useRef(false)
  useEffect(() => {
    if (renaming) done.current = false
  }, [renaming])
  const commit = (value: string, then: "next" | "prev" | null) => {
    if (done.current) return
    done.current = true
    onRenamed(value.trim(), then)
  }

  return (
    <div
      data-row-id={row.id}
      role="treeitem"
      aria-selected={row.selected}
      aria-expanded={row.has_kids ? row.open : undefined}
      aria-level={row.depth + 1}
      aria-label={`${row.name}${row.visible ? "" : ", hidden"}${row.locked ? ", locked" : ""}`}
      className={cn(
        "group relative flex h-7 items-center gap-1 pr-1 text-sm",
        row.selected
          ? row.root_component
            ? "bg-component/20"
            : "bg-primary/15"
          : grouped
            ? row.root_component
              ? "bg-component/10"
              : "bg-primary/5"
            : "hover:bg-muted",
        grouped ? cn(first && "rounded-t-lg", last && "rounded-b-lg") : "rounded-lg",
        drop === 0 && "ring-2 ring-primary ring-inset",
        !shown && "text-muted-foreground"
      )}
      style={{ paddingLeft: PAD + row.depth * INDENT }}
    >
      {drop !== null && drop !== 0 && (
        <span
          className={cn("pointer-events-none absolute right-1 h-0.5 rounded-full bg-primary", drop < 0 ? "-top-px" : "-bottom-px")}
          style={{ left: PAD + row.depth * INDENT + 20 }}
          aria-hidden="true"
        />
      )}
      <button
        type="button"
        className={cn("grid size-5 shrink-0 place-items-center rounded text-muted-foreground hover:text-foreground", !row.has_kids && "invisible")}
        onClick={(e) => onToggleOpen(e.altKey)}
        aria-label={row.open ? `Collapse ${row.name}` : `Expand ${row.name}`}
        title="Alt-click: everything inside"
        tabIndex={-1}
      >
        <ChevronRight className={cn("size-(--icon-dense) transition-transform duration-200", row.open && "rotate-90")} />
      </button>
      {createElement(layerIcon(row.icon), {
        className: cn("size-3.5 shrink-0", tint && shown ? "text-component" : "text-muted-foreground"),
        onDoubleClick: onZoom,
        "aria-hidden": true,
      })}
      {renaming ? (
        <Input
          autoFocus
          defaultValue={row.name}
          aria-label="Layer name"
          className="h-6 min-w-0 flex-1 px-1 text-sm"
          onFocus={(e) => e.currentTarget.select()}
          onBlur={(e) => commit(e.currentTarget.value, null)}
          onKeyDown={(e) => {
            e.stopPropagation()
            if (e.key === "Enter") commit(e.currentTarget.value, null)
            else if (e.key === "Escape") {
              done.current = true
              onRenamed(row.name, null)
            } else if (e.key === "Tab") {
              e.preventDefault()
              commit(e.currentTarget.value, e.shiftKey ? "prev" : "next")
            }
          }}
        />
      ) : (
        <span
          className={cn("min-w-0 flex-1 truncate pl-0.5", row.top && "font-semibold", row.component && shown && "text-component")}
          onDoubleClick={onRename}
          title={row.name}
        >
          {row.name}
        </span>
      )}
      {!renaming && (
        <span className="flex shrink-0 items-center">
          <button
            type="button"
            tabIndex={-1}
            className={cn(
              "grid size-5 place-items-center rounded text-muted-foreground hover:text-foreground",
              row.visible && "opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            )}
            onClick={onEye}
            aria-label={row.visible ? `Hide ${row.name}` : `Show ${row.name}`}
          >
            {row.visible ? <Eye className="size-(--icon-dense)" /> : <EyeOff className="size-(--icon-dense)" />}
          </button>
          <button
            type="button"
            tabIndex={-1}
            disabled={row.locked_above && !row.locked}
            className={cn(
              "grid size-5 place-items-center rounded text-muted-foreground hover:text-foreground disabled:opacity-40",
              !row.locked && !row.locked_above && "opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            )}
            onClick={onLock}
            aria-label={row.locked ? `Unlock ${row.name}` : `Lock ${row.name}`}
          >
            {row.locked || row.locked_above ? <Lock className="size-(--icon-dense)" /> : <LockOpen className="size-(--icon-dense)" />}
          </button>
        </span>
      )}
    </div>
  )
}
