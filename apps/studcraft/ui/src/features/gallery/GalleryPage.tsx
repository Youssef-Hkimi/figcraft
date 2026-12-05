// Gallery (prototype v4's, with real data): the open file's screens (top-level frames) and
// components with pictures from the engine; filter, search and sort; open one on the canvas, send
// a screen to Studio, export a picture, or copy its name for an agent.

import { useMemo, useState } from "react"
import { Component, Copy, Frame, Images, MoreHorizontal, Search, Send, SquareArrowOutUpRight, Image as ImageIcon } from "@/components/icons"
import { toast } from "sonner"

import type { Card } from "@/bridge"
import { CardPicture } from "@/components/card-picture"
import { PageMotion } from "@/components/page-motion"
import { StatusDot } from "@/components/status-dot"
import { Button } from "@/components/ui/button"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Input } from "@/components/ui/input"
import { copyText } from "@/app/agents"
import { useCards } from "@/app/cards"
import { go } from "@/app/nav"
import { getState, loop, useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { exportWith } from "@/features/design-panel/sections/Export"
import { SEND_EVENT } from "@/features/send-to-studio/SendToStudio"

type Filter = "all" | "screen" | "component"
type Sort = "newest" | "name"

const DOT_WORDS = { pass: "Passes the Roblox checks", fail: "Has problems on a Roblox device", none: "Not checked" } as const

async function open(c: Card) {
  try {
    await getState().engine?.reveal(c.id)
    loop.kick()
    go("/canvas")
  } catch (e) {
    toast.error(String(e))
  }
}

async function send(c: Card) {
  try {
    await getState().engine?.reveal(c.id)
    loop.kick()
    // The tabs learn the selection's screen at the next tick; then the top bar's dialog opens.
    setTimeout(() => window.dispatchEvent(new Event(SEND_EVENT)), 120)
  } catch (e) {
    toast.error(String(e))
  }
}

function Tile({ c }: { c: Card }) {
  const roblox = useApp((s) => s.devices !== null)
  return (
    <li className="group relative flex flex-col gap-2 rounded-2xl border bg-card p-2">
      <button type="button" onClick={() => void open(c)} className="rounded-xl text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/30" title={`Open ${c.name} on the canvas`}>
        <CardPicture card={c} />
      </button>
      <div className="flex items-start gap-2 px-1 pb-1">
        <div className="min-w-0 flex-1">
          <p className="flex items-center gap-1.5 text-sm font-medium">
            {c.dot && <StatusDot state={c.dot} />}
            <span className="truncate">{c.name}</span>
          </p>
          <p className="truncate text-xs text-muted-foreground">
            {c.kind === "screen" ? "Screen" : "Component"} · {Math.round(c.width)} × {Math.round(c.height)} · {c.page}
            {c.dot && <span className="sr-only">. {DOT_WORDS[c.dot]}</span>}
          </p>
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button size="icon-xs" variant="ghost" aria-label={`More for ${c.name}`} />}>
            <MoreHorizontal />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuGroup>
              <DropdownMenuItem onClick={() => void open(c)}>
                <SquareArrowOutUpRight />
                Open on canvas
              </DropdownMenuItem>
              {c.kind === "screen" && roblox && (
                <DropdownMenuItem onClick={() => void send(c)}>
                  <Send />
                  Send to Studio
                </DropdownMenuItem>
              )}
              <DropdownMenuItem onClick={() => void exportWith({ ids: [c.id] })}>
                <ImageIcon />
                Export PNG…
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => void copyText(`${c.kind === "screen" ? "Screen" : "Component"} "${c.name}" (layer ${c.id}) on page "${c.page}"`, "Name copied for your agent")}>
                <Copy />
                Copy name for my agent
              </DropdownMenuItem>
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </li>
  )
}

export function GalleryPage() {
  const file = useApp((s) => s.file)
  const cards = useCards()
  const [filter, setFilter] = useState<Filter>("all")
  const [query, setQuery] = useState("")
  const [sort, setSort] = useState<Sort>("newest")
  const shown = useMemo(() => {
    const q = query.trim().toLowerCase()
    const list = (cards ?? []).filter((c) => (filter === "all" || c.kind === filter) && (!q || c.name.toLowerCase().includes(q)))
    return list.sort((a, b) => (sort === "name" ? a.name.localeCompare(b.name) : b.order - a.order))
  }, [cards, filter, query, sort])

  if (!file) {
    return (
      <PageMotion className="grid flex-1 place-items-center p-6">
        <Empty className="max-w-md rounded-3xl border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Images />
            </EmptyMedia>
            <EmptyTitle>No file open</EmptyTitle>
            <EmptyDescription>Open a design file to see its screens and components here.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      </PageMotion>
    )
  }
  const count = (k: Filter) => (cards ?? []).filter((c) => k === "all" || c.kind === k).length
  const filters: [Filter, string, typeof Frame][] = [
    ["all", "All", Images],
    ["screen", "Screens", Frame],
    ["component", "Components", Component],
  ]
  return (
    <PageMotion className="mx-auto w-full max-w-6xl flex flex-col gap-6 px-6 pt-8 pb-12">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Gallery</h1>
          <p className="mt-1 text-sm text-muted-foreground">The screens and components in {file.name}.</p>
        </div>
      </header>
      <div className="flex flex-wrap items-center gap-2">
        <div role="radiogroup" aria-label="Show" className="flex items-center rounded-xl bg-muted p-0.5">
          {filters.map(([k, label, Icon]) => (
            <button
              key={k}
              type="button"
              role="radio"
              aria-checked={filter === k}
              onClick={() => setFilter(k)}
              className={cn(
                "flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-sm font-medium outline-none focus-visible:ring-3 focus-visible:ring-ring/30",
                filter === k ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
              )}
            >
              <Icon className="size-(--icon)" />
              {label}
              <span className="text-xs text-muted-foreground tabular-nums">{count(k)}</span>
            </button>
          ))}
        </div>
        <div className="relative ml-auto w-full max-w-64">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-(--icon) -translate-y-1/2 text-muted-foreground" />
          <Input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search by name" aria-label="Search by name" className="pl-8" />
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="outline" size="sm" />}>Sort: {sort === "newest" ? "Newest" : "Name"}</DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuGroup>
              <DropdownMenuItem onClick={() => setSort("newest")}>Newest</DropdownMenuItem>
              <DropdownMenuItem onClick={() => setSort("name")}>Name</DropdownMenuItem>
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      {cards === null ? (
        <p className="text-sm text-muted-foreground">Loading…</p>
      ) : shown.length === 0 ? (
        <p className="rounded-2xl border border-dashed px-4 py-12 text-center text-sm text-muted-foreground">
          {cards.length === 0
            ? "No screens or components yet. Make a screen with the Frame tool (Roblox's devices come first), or turn a layer into a component."
            : "Nothing matches. Try another name or filter."}
        </p>
      ) : (
        <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {shown.map((c) => (
            <Tile key={c.id} c={c} />
          ))}
        </ul>
      )}
    </PageMotion>
  )
}
