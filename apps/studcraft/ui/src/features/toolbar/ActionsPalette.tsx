// The Actions palette (FigCraft's `menus/palette.rs`): a search over the engine's commands,
// floating just above the toolbar and as wide as it, with Recents first and the rest by menu; the
// Assets tab lists the file's components and styles. Up and Down move the highlight, Enter runs
// it, Escape or a press outside closes. Which rows show is the bridge's (`actions.rs`); this only
// draws them, on FigCraft's sizes (rows 34 high, 6 apart; the list 360 high).

import { useEffect, useMemo, useRef, useState, type RefObject } from "react"
import { toast } from "sonner"

import { ScrollArea } from "@/components/ui/scroll-area"
import type { ActionSection, ActionTab } from "@/bridge"
import { getState, loop } from "@/app/store"
import { cn } from "@/lib/utils"

/** The palette's content height (FigCraft's PALETTE_H): switching searches never resizes it. */
const HEIGHT = 450

const TABS: [ActionTab, string][] = [
  ["all", "All"],
  ["assets", "Assets"],
  ["plugins", "Plugins & widgets"],
]

const EMPTY: Record<ActionTab, string> = {
  all: "No actions match",
  assets: "No components or styles match",
  plugins: "Plugins are not in StudCraft yet",
}

export function ActionsPalette({
  width,
  onClose,
  toggle,
}: {
  width: number
  onClose: () => void
  /** The Actions button, which opens and closes the palette itself. */
  toggle: RefObject<HTMLElement | null>
}) {
  const [query, setQuery] = useState("")
  const [tab, setTab] = useState<ActionTab>("all")
  const [sections, setSections] = useState<ActionSection[]>([])
  const [hi, setHi] = useState(0)
  const panel = useRef<HTMLDivElement>(null)
  const input = useRef<HTMLInputElement>(null)
  const rows = useMemo(() => sections.flatMap((s) => s.rows), [sections])

  useEffect(() => {
    let live = true
    void getState()
      .engine?.actions(query, tab)
      .then((s) => {
        if (!live) return
        setSections(s)
        setHi(0)
      })
    return () => {
      live = false
    }
  }, [query, tab])

  useEffect(() => input.current?.focus(), [])

  // A press anywhere outside closes it (the Actions button toggles it itself).
  useEffect(() => {
    const down = (e: PointerEvent) => {
      const t = e.target as Node
      if (panel.current?.contains(t) || toggle.current?.contains(t)) return
      onClose()
    }
    window.addEventListener("pointerdown", down, true)
    return () => window.removeEventListener("pointerdown", down, true)
  }, [onClose, toggle])

  useEffect(() => {
    panel.current
      ?.querySelector(`[data-row="${hi}"]`)
      ?.scrollIntoView({ block: "nearest" })
  }, [hi])

  const run = async (key: string) => {
    onClose()
    const engine = getState().engine
    if (!engine) return
    try {
      await engine.runAction(key)
    } catch (e) {
      toast.error(String(e))
    }
    loop.kick()
  }

  let i = 0
  return (
    <div
      ref={panel}
      role="dialog"
      aria-label="Actions"
      className="absolute bottom-[68px] left-1/2 z-20 -translate-x-1/2 rounded-[13px] border bg-background p-2 shadow-2xl"
      style={{ width }}
      onKeyDown={(e) => {
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault()
          setHi((h) =>
            Math.min(
              Math.max(h + (e.key === "ArrowDown" ? 1 : -1), 0),
              Math.max(rows.length - 1, 0)
            )
          )
        } else if (e.key === "Enter") {
          e.preventDefault()
          const row = rows[hi]
          if (row) void run(row.key)
        } else if (e.key === "Escape") {
          e.preventDefault()
          onClose()
        }
      }}
    >
      <div className="flex flex-col" style={{ height: HEIGHT }}>
        <input
          ref={input}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search actions, layers and tools"
          aria-label="Search actions"
          className="w-full bg-transparent p-2 text-sm outline-none placeholder:text-muted-foreground"
        />
        <div role="tablist" aria-label="Kind" className="mt-1 flex gap-1">
          {TABS.map(([t, label]) => (
            <button
              key={t}
              type="button"
              role="tab"
              aria-selected={t === tab}
              onClick={() => {
                setTab(t)
                input.current?.focus()
              }}
              className={cn(
                "h-6 rounded-md px-2 text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring",
                t === tab
                  ? "bg-accent text-foreground"
                  : "text-muted-foreground hover:text-foreground"
              )}
            >
              {label}
            </button>
          ))}
        </div>
        <ScrollArea className="mt-1 h-[360px]">
          <div role="listbox" aria-label="Actions">
            {sections.map((s) => (
              <div key={s.name} role="group" aria-label={s.name}>
                <div className="h-8 px-2.5 pt-[18px] text-[12.5px] leading-none text-muted-foreground">
                  {s.name}
                </div>
                {s.rows.map((row) => {
                  const n = i++
                  return (
                    <button
                      key={row.key}
                      type="button"
                      role="option"
                      aria-selected={n === hi}
                      data-row={n}
                      onPointerMove={() => n !== hi && setHi(n)}
                      onClick={() => void run(row.key)}
                      className={cn(
                        "mx-1 mt-px mb-[7px] flex h-8 w-[calc(100%-8px)] items-center rounded-md px-1.5 text-left text-[13px]",
                        n === hi && "bg-accent text-accent-foreground"
                      )}
                    >
                      <span className="truncate">{row.label}</span>
                      <span className="ml-auto pl-3 text-xs whitespace-nowrap text-muted-foreground">
                        {row.hint}
                      </span>
                    </button>
                  )
                })}
              </div>
            ))}
            {rows.length === 0 && (
              <div className="px-2.5 py-6 text-center text-sm text-muted-foreground">
                {EMPTY[tab]}
              </div>
            )}
          </div>
        </ScrollArea>
      </div>
    </div>
  )
}
