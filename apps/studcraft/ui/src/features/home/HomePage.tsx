// Home: start a file (blank or from a template), the agent strip, the open file's newest screens,
// and a file browser of pinned and recent files with the pictures saved in them, plus templates.
// Everything opens through the engine (`app/files.ts`).

import { useEffect, useMemo, useState, type ReactNode } from "react"
import { Link } from "react-router-dom"
import { ArrowRight, Bot, ChevronDown, File, FilePlus2, FolderOpen, Frame, Plus, ScrollText, Search, Sparkles, X } from "@/components/icons"

import { examples, type Example, type RecentCard } from "@/bridge"
import { BrandMark } from "@/components/brand-mark"
import { CardPicture } from "@/components/card-picture"
import { StatusDot } from "@/components/status-dot"
import { PageMotion } from "@/components/page-motion"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { ago, copyInstructions, useAgentsStatus } from "@/app/agents"
import { useCards } from "@/app/cards"
import { newFile, openFile, openTemplate, switchTo, useFiles } from "@/app/files"
import { go } from "@/app/nav"
import { useSettings } from "@/app/settings"
import { getState, loop, useApp } from "@/app/store"
import { CardGrid, FileCard, TemplateCard } from "./FileCards"

function SectionHead({ id, title, count, children }: { id: string; title: string; count?: number; children?: ReactNode }) {
  return (
    <div className="flex min-h-9 flex-wrap items-center gap-2">
      <h2 id={id} className="text-base font-semibold">
        {title}
      </h2>
      {count !== undefined && count > 0 && <Badge variant="secondary" className="tabular-nums">{count}</Badge>}
      {children}
    </div>
  )
}

/** v4's agent strip: whether an agent is connected, when one was last heard from, what it did. */
function AgentStrip() {
  const [s] = useAgentsStatus()
  if (!s) return null
  const state = !s.on ? "Agents are turned off" : s.connected > 0 ? `${s.agent ?? "An agent"} is connected` : s.agent ? `${s.agent} was here ${ago(s.lastSeen)}` : "No agent has connected yet"
  return (
    <section aria-label="Agents" className="flex flex-wrap items-center gap-3 rounded-2xl border bg-card px-4 py-3">
      <span className="grid size-9 place-items-center rounded-xl border bg-background">
        <Bot className="size-(--icon)" />
      </span>
      <div className="min-w-0 flex-1">
        <p className="flex items-center gap-2 text-sm font-medium">
          <StatusDot state={!s.on ? "none" : s.connected > 0 ? "pass" : "none"} />
          {state}
        </p>
        <p className="truncate text-[13px] text-muted-foreground">{s.lastAction ? `Last action: ${s.lastAction}` : "Set an agent up on the Connections page, then ask it to design a screen."}</p>
      </div>
      <Button size="sm" variant="outline" onClick={() => void copyInstructions()}>
        <ScrollText data-icon="inline-start" />
        Copy instructions for my agent
      </Button>
      <Button size="sm" variant="ghost" nativeButton={false} render={<Link to="/connections" />}>
        Connections
      </Button>
    </section>
  )
}

/** The open file's newest screens with their Roblox check dots. */
function NewestScreens() {
  const cards = useCards()
  const screens = (cards ?? []).filter((c) => c.kind === "screen").sort((a, b) => b.order - a.order).slice(0, 4)
  if (screens.length === 0) return null
  const open = async (id: string) => {
    await getState().engine?.reveal(id)
    loop.kick()
    go("/canvas")
  }
  return (
    <section aria-labelledby="home-screens" className="flex flex-col gap-3">
      <SectionHead id="home-screens" title="Newest screens">
        <Link to="/gallery" className="ml-auto text-sm text-muted-foreground hover:text-foreground">
          Gallery
        </Link>
      </SectionHead>
      <ul className="grid grid-cols-2 gap-4 sm:grid-cols-4">
        {screens.map((c) => (
          <li key={c.id}>
            <button type="button" onClick={() => void open(c.id)} className="lift w-full rounded-2xl border bg-card p-2 text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/30">
              <CardPicture card={c} width={240} />
              <span className="mt-2 flex items-center gap-1.5 px-1 text-sm font-medium">
                {c.dot && <StatusDot state={c.dot} />}
                <span className="truncate">{c.name}</span>
                {c.dot && <span className="sr-only">{c.dot === "pass" ? "passes the Roblox checks" : "has problems on a Roblox device"}</span>}
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}

/** New file: blank, or from a starter template. */
function NewFileButton({ templates }: { templates: Example[] }) {
  return (
    <div className="flex">
      <Button onClick={() => void newFile()} className="rounded-r-none">
        <Plus data-icon="inline-start" />
        New file
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button aria-label="New file from a template" className="rounded-l-none border-l border-primary-foreground/20 px-2" />}>
          <ChevronDown />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-60">
          <DropdownMenuItem onClick={() => void newFile()}>
            <FilePlus2 />
            Blank file
          </DropdownMenuItem>
          {templates.length > 0 && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuGroup>
                <DropdownMenuLabel>Start from a template</DropdownMenuLabel>
                {templates.map((t) => (
                  <DropdownMenuItem key={t.path} onClick={() => void openTemplate(t)}>
                    <Sparkles />
                    {t.name.replace(/\s*\(example\)$/i, "")}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuGroup>
            </>
          )}
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  )
}

/** The recent files with their last change (`null` while reading). */
function useRecent(): RecentCard[] | null {
  const engine = useApp((s) => s.engine)
  const files = useApp((s) => s.files)
  const [list, setList] = useState<RecentCard[] | null>(null)
  useEffect(() => {
    if (!engine) return
    let live = true
    engine
      .recentCards()
      .then((r) => live && setList(r))
      .catch(() => live && setList([]))
    return () => {
      live = false
    }
  }, [engine, files])
  return list
}

export function HomePage() {
  const file = useApp((s) => s.file)
  const { open } = useFiles()
  const recent = useRecent()
  const pinnedPaths = useSettings((s) => s.pinned)
  const [templates, setTemplates] = useState<Example[]>([])
  const [query, setQuery] = useState("")
  useEffect(() => {
    examples()
      .then(setTemplates)
      .catch(() => setTemplates([]))
  }, [])

  const { pinned, rest } = useMemo(() => {
    const pins = pinnedPaths ?? []
    const all = recent ?? []
    const byPath = new Map(all.map((f) => [f.path, f]))
    const words = query.toLowerCase().split(/\s+/).filter(Boolean)
    const match = (f: RecentCard) => words.every((w) => f.name.toLowerCase().includes(w))
    const pinnedCards = pins.map((p) => byPath.get(p) ?? { path: p, name: p.replace(/^.*[\\/]/, "").replace(/\.[^.]+$/, ""), exists: false, modified: null })
    return { pinned: pinnedCards.filter(match), rest: all.filter((f) => !pins.includes(f.path)).filter(match) }
  }, [recent, pinnedPaths, query])

  const nothing = recent !== null && recent.length === 0 && (pinnedPaths ?? []).length === 0

  return (
    <PageMotion className="mx-auto w-full max-w-6xl flex flex-col gap-10 px-8 pt-8 pb-16">
      <header className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
        <div className="flex min-w-0 items-center gap-4">
          <BrandMark className="size-12" />
          <div className="min-w-0">
            <h1 className="truncate text-2xl font-semibold tracking-tight">StudCraft Beta</h1>
            <p className="mt-1 text-sm text-muted-foreground">Design Roblox interfaces on a real design canvas.</p>
          </div>
        </div>
        <div className="flex flex-wrap gap-2">
          <NewFileButton templates={templates} />
          <Button variant="outline" onClick={() => void openFile()}>
            <FolderOpen data-icon="inline-start" />
            Open…
          </Button>
          {file && (
            <Button variant="ghost" nativeButton={false} render={<Link to="/canvas" />}>
              <Frame data-icon="inline-start" />
              Back to {file.name}
            </Button>
          )}
        </div>
      </header>

      <AgentStrip />

      {file && <NewestScreens />}

      {open.length > 1 && (
        <section aria-labelledby="home-open" className="flex flex-col gap-3">
          <SectionHead id="home-open" title="Open files" count={open.length} />
          <div className="flex flex-wrap gap-2">
            {open.map((f) => (
              <Button key={f.id} variant="outline" size="sm" onClick={() => void switchTo(f.index)}>
                <File data-icon="inline-start" />
                {f.name}
                {f.dirty && <span className="size-1.5 rounded-full bg-foreground/60" aria-label="Unsaved changes" />}
                <ArrowRight data-icon="inline-end" className="text-muted-foreground" />
              </Button>
            ))}
          </div>
        </section>
      )}

      {nothing ? (
        <Empty className="rounded-3xl border border-dashed py-16">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Sparkles />
            </EmptyMedia>
            <EmptyTitle>Start your first game screen</EmptyTitle>
            <EmptyDescription>Start with a blank file or a template. Files you open or save show up here with a picture of their canvas.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent className="flex-row flex-wrap justify-center">
            <Button onClick={() => void newFile()}>
              <Plus data-icon="inline-start" />
              New file
            </Button>
            <Button variant="outline" onClick={() => void openFile()}>
              <FolderOpen data-icon="inline-start" />
              Open…
            </Button>
          </EmptyContent>
        </Empty>
      ) : (
        <section aria-labelledby="home-files" className="flex flex-col gap-4">
          <SectionHead id="home-files" title="Your files" count={recent === null ? undefined : pinned.length + rest.length}>
            <div className="relative ml-auto w-full max-w-xs">
              <Search className="pointer-events-none absolute top-1/2 left-3 size-(--icon) -translate-y-1/2 text-muted-foreground" />
              <Input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search files" aria-label="Search files" className="h-9 pl-9" />
              {query && (
                <Button variant="ghost" size="icon-sm" aria-label="Clear the search" className="absolute top-1/2 right-1 -translate-y-1/2" onClick={() => setQuery("")}>
                  <X />
                </Button>
              )}
            </div>
          </SectionHead>
          {recent === null ? (
            <CardGrid>
              {Array.from({ length: 4 }, (_, i) => (
                <div key={i} className="flex flex-col gap-2 rounded-2xl border p-2">
                  <Skeleton className="aspect-[16/10] rounded-xl" />
                  <Skeleton className="h-4 w-2/3" />
                  <Skeleton className="h-3 w-1/3" />
                </div>
              ))}
            </CardGrid>
          ) : pinned.length + rest.length === 0 ? (
            <p className="rounded-2xl border border-dashed p-10 text-center text-sm text-muted-foreground">No file is called “{query}”.</p>
          ) : (
            <div className="flex flex-col gap-8">
              {pinned.length > 0 && (
                <div className="flex flex-col gap-3">
                  <h3 className="text-sm font-medium text-muted-foreground">Pinned</h3>
                  <CardGrid>
                    {pinned.map((f) => (
                      <FileCard key={f.path} file={f} pinned />
                    ))}
                  </CardGrid>
                </div>
              )}
              {rest.length > 0 && (
                <div className="flex flex-col gap-3">
                  {pinned.length > 0 && <h3 className="text-sm font-medium text-muted-foreground">Recent</h3>}
                  <CardGrid>
                    {rest.map((f) => (
                      <FileCard key={f.path} file={f} pinned={false} />
                    ))}
                  </CardGrid>
                </div>
              )}
            </div>
          )}
        </section>
      )}

      {templates.length > 0 && (
        <section aria-labelledby="home-templates" className="flex flex-col gap-4">
          <SectionHead id="home-templates" title="Start from a template" />
          <CardGrid>
            {templates.map((t) => (
              <TemplateCard key={t.path} template={t} />
            ))}
          </CardGrid>
        </section>
      )}
    </PageMotion>
  )
}
