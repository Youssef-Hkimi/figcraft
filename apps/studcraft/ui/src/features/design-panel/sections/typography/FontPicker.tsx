// The font family field and its searchable menu (FigCraft's `panels/typography/picker.rs`
// `font_picker` and `fields.rs` `family_row`): "Apply variable" above the search, then the recent
// families and all of them, each drawn in its own font; a search also lists the font store's
// families that aren't installed. Up and Down step through the list (from the current family),
// Enter picks; hovering a family, or stepping onto it, previews it on the canvas, and closing
// without picking ends the preview. The list and the previews are the bridge's lookups
// (`act("typography", "fonts" | "previews" | "pick")`).

import { useEffect, useMemo, useRef, useState } from "react"
import { Popover } from "@base-ui/react/popover"
import { Check, ChevronDown } from "@/components/icons"

import type { FontPreview, PickRow } from "@/design-model/typography"
import { cn } from "@/lib/utils"
import { act, run } from "../../fields"
import { previewStyle } from "./style"
import { Greyed } from "./controls"

const ROW = 26
/** The list's tallest (it scrolls past that). */
const LIST_HEIGHT = 380
const RECENT_KEY = "studcraft.recentFonts"

/** Previews drawn so far this session (null: the family can't draw itself). */
const previews = new Map<string, FontPreview | null>()

function recentFamilies(): string[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]")
    return Array.isArray(v) ? v.filter((f): f is string => typeof f === "string") : []
  } catch {
    return []
  }
}

const same = (a: string | null, b: string) => a !== null && a.toLowerCase() === b.toLowerCase()

/** A family's name in its own font: the bridge's white preview as a mask, so it takes the row's
 * text colour; the plain name until it has drawn (or when it can't). */
function FamilyName({ family, preview }: { family: string; preview: FontPreview | null | undefined }) {
  if (!preview) return <span className="truncate text-xs">{family}</span>
  return (
    <span
      role="img"
      aria-label={family}
      className="block max-w-full shrink bg-current"
      style={{
        width: preview.width,
        height: Math.min(preview.height, ROW),
        maskImage: `url(${preview.src})`,
        maskSize: `${preview.width}px ${preview.height}px`,
        maskPosition: "left center",
        maskRepeat: "no-repeat",
      }}
    />
  )
}

export function FontPicker({ ids, family }: { ids: string[]; family: string | null }) {
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState("")
  const [rows, setRows] = useState<PickRow[] | null>(null)
  // The row Up and Down are on.
  const [hi, setHi] = useState<number | null>(null)
  const [top, setTop] = useState(0)
  const [, redraw] = useState(0)
  const list = useRef<HTMLDivElement>(null)
  const search = useRef<HTMLInputElement>(null)
  const previewing = useRef<string | null>(null)
  const picked = useRef(false)

  // The list for the search (with no search: the recent families first).
  useEffect(() => {
    if (!open) return
    let live = true
    void act("typography", "fonts", { query, recent: recentFamilies() }).then((r) => {
      if (!live) return
      setRows(Array.isArray(r) ? (r as PickRow[]) : [])
      setHi(null)
    })
    return () => {
      live = false
    }
  }, [open, query])

  // The rows in view (and a few around them).
  const first = Math.max(0, Math.floor(top / ROW) - 4)
  const shown = useMemo(() => (rows ?? []).slice(first, first + Math.ceil(LIST_HEIGHT / ROW) + 8).map((r, i) => [first + i, r] as const), [rows, first])

  // Previews for the installed families in view that haven't drawn yet.
  useEffect(() => {
    const want = shown.flatMap(([, r]) => (r.kind === "family" && r.source === null && !previews.has(r.family) ? [r.family] : []))
    if (!want.length) return
    let live = true
    void act("typography", "previews", { families: want, scale: window.devicePixelRatio || 1 }).then((r) => {
      if (!r || typeof r !== "object") return
      for (const f of want) previews.set(f, (r as Record<string, FontPreview | null>)[f] ?? null)
      if (live) redraw((n) => n + 1)
    })
    return () => {
      live = false
    }
  }, [shown])

  // The canvas shows the family hovered or stepped onto; nothing asked for: back to the document.
  const preview = (f: string | null) => {
    if (f === previewing.current) return
    previewing.current = f
    if (f) void previewStyle(ids, { fontFamily: f })
    else void run("text.endPreview")
  }

  const familyAt = (i: number | null) => {
    const r = i === null ? undefined : rows?.[i]
    return r?.kind === "family" ? r : null
  }

  const pick = (f: string) => {
    picked.current = true
    previewing.current = null
    setOpen(false)
    void act("typography", "pick", { ids, family: f, recent: recentFamilies() }).then((r) => {
      const recent = (r as { recent?: unknown } | undefined)?.recent
      if (Array.isArray(recent)) localStorage.setItem(RECENT_KEY, JSON.stringify(recent))
    })
  }

  // Up and Down: the first step starts from the current family; headers are skipped; at either
  // end it stays (FigCraft: picker.rs, the header part).
  const step = (by: number) => {
    if (!rows?.length) return
    let at = hi ?? rows.findLastIndex((r) => r.kind === "family" && same(family, r.family))
    if (at < 0) at = by > 0 ? -1 : rows.length
    let next = at + by
    while (next >= 0 && next < rows.length && rows[next].kind !== "family") next += by
    if (next < 0 || next >= rows.length) return
    setHi(next)
    const r = rows[next]
    preview(r.kind === "family" && r.source === null ? r.family : null)
    // Scrolled just enough to show it.
    const el = list.current
    if (el) {
      if (next * ROW < el.scrollTop) el.scrollTop = next * ROW
      else if ((next + 1) * ROW > el.scrollTop + el.clientHeight) el.scrollTop = (next + 1) * ROW - el.clientHeight
    }
  }

  return (
    <Popover.Root
      open={open}
      onOpenChange={(o) => {
        setOpen(o)
        if (o) {
          picked.current = false
          setQuery("")
          setTop(0)
        } else if (!picked.current) {
          preview(null)
        }
      }}
    >
      <Popover.Trigger
        render={
          <button
            type="button"
            aria-label="Font family"
            className="flex h-6 w-full min-w-0 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <span className={cn("truncate", family === null && "text-muted-foreground")}>{family ?? "Mixed"}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Positioner className="isolate z-50 outline-none" side="bottom" align="start" sideOffset={4}>
          <Popover.Popup
            initialFocus={search}
            className="z-50 flex w-(--anchor-width) min-w-60 flex-col rounded-2xl bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/5 outline-none dark:ring-foreground/10">
            <Greyed label="Apply variable" why="Applying a variable is not in StudCraft yet" className="h-6 rounded-[4px] px-2 text-left text-xs">
              Apply variable
            </Greyed>
            <div role="separator" className="-mx-1 my-1 h-px bg-border/50" />
            <input
              ref={search}
              role="combobox"
              aria-expanded
              aria-controls="font-picker-list"
              aria-activedescendant={hi !== null ? `font-row-${hi}` : undefined}
              aria-label="Search fonts"
              placeholder="Search fonts"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "ArrowDown" || e.key === "ArrowUp") {
                  e.preventDefault()
                  step(e.key === "ArrowDown" ? 1 : -1)
                } else if (e.key === "Enter") {
                  e.preventDefault()
                  const f = familyAt(hi) ?? rows?.find((r) => r.kind === "family")
                  if (f?.kind === "family") pick(f.family)
                }
              }}
              className="mb-1 h-6 shrink-0 rounded-[5px] bg-muted px-2 text-xs outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring"
            />
            {rows !== null && rows.length === 0 ? (
              <div className="px-2 py-1 text-xs text-muted-foreground">No fonts match</div>
            ) : (
              <div
                ref={list}
                id="font-picker-list"
                role="listbox"
                aria-label="Fonts"
                onScroll={(e) => setTop(e.currentTarget.scrollTop)}
                onPointerLeave={() => preview(hi !== null && familyAt(hi)?.source === null ? (familyAt(hi)?.family ?? null) : null)}
                className="overflow-y-auto"
                style={{ maxHeight: LIST_HEIGHT }}
              >
                <div className="relative" style={{ height: (rows?.length ?? 0) * ROW }}>
                  {shown.map(([i, r]) =>
                    r.kind === "header" ? (
                      <div key={`h${i}`} role="presentation" className="absolute inset-x-0 flex items-center px-2 text-[10.5px] font-semibold text-muted-foreground" style={{ top: i * ROW, height: ROW }}>
                        {r.label}
                      </div>
                    ) : (
                      <div
                        key={`f${i}`}
                        id={`font-row-${i}`}
                        role="option"
                        aria-selected={hi === i}
                        aria-label={r.source !== null ? `${r.family}, available to download from ${r.source}` : r.family}
                        onPointerEnter={() => preview(r.source === null ? r.family : null)}
                        onPointerDown={(e) => e.preventDefault()}
                        onClick={() => pick(r.family)}
                        className={cn(
                          "absolute inset-x-0 flex cursor-default items-center gap-1.5 rounded-lg pr-2 pl-1 hover:bg-accent hover:text-accent-foreground",
                          hi === i && "bg-accent text-accent-foreground",
                        )}
                        style={{ top: i * ROW, height: ROW }}
                      >
                        <span className="grid w-4 shrink-0 place-items-center">{same(family, r.family) && <Check className="size-(--icon-dense)" strokeWidth={2} />}</span>
                        <span className="flex min-w-0 flex-1 items-center overflow-hidden">
                          <FamilyName family={r.family} preview={r.source === null ? previews.get(r.family) : null} />
                        </span>
                        {r.source !== null && <span className="shrink-0 text-[10.5px] opacity-60">{r.source}</span>}
                      </div>
                    ),
                  )}
                </div>
              </div>
            )}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}
