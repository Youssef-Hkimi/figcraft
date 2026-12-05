// Settings → Icon packs: where the open project's icons come from (my packs, built-in or both);
// StudCraft's built-in library and every imported pack with a preview grid and its count, on or off
// for the open project; imported packs can be renamed or deleted; a search across all icons (click
// one to put it on the canvas).

import { useCallback, useEffect, useState } from "react"
import { MoreHorizontal, Pencil, Plus, Search, Shapes, Trash2, X, TriangleAlert } from "@/components/icons"
import { toast } from "sonner"

import type { IconPackCard, IconRef } from "@/bridge"
import { go } from "@/app/nav"
import { getState, loop, useApp } from "@/app/store"
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Alert, AlertAction, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Spinner } from "@/components/ui/spinner"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { ImportDialog } from "./ImportDialog"
import { IconSourcePicker } from "./IconSource"

type Loaded = { state: "loading" } | { state: "failed"; error: string } | { state: "ready"; packs: IconPackCard[] }

/** Which packs the open file uses (`null` without a file). */
function useProjectPacks() {
  const uid = useApp((s) => s.file?.uid ?? null)
  const revision = useApp((s) => s.revision)
  const [on, setOn] = useState<Record<string, boolean> | null>(null)
  const read = useCallback(() => {
    if (uid === null) return
    getState()
      .engine?.run("studcraft.project.iconPacks", {})
      .then((r) => setOn(Object.fromEntries((r as { packs: { id: string; on: boolean }[] }).packs.map((p) => [p.id, p.on]))))
      .catch(() => setOn(null))
  }, [uid])
  useEffect(read, [read, revision])
  return { on: uid === null ? null : on, read }
}

export function IconPacksSection() {
  const [loaded, setLoaded] = useState<Loaded>({ state: "loading" })
  const [importing, setImporting] = useState(false)
  const [query, setQuery] = useState("")
  const project = useProjectPacks()

  const refresh = useCallback(() => {
    getState()
      .engine?.iconPacks()
      .then((packs) => setLoaded({ state: "ready", packs }))
      .catch((e) => setLoaded({ state: "failed", error: String(e) }))
  }, [])
  useEffect(refresh, [refresh])

  async function toggle(id: string, on: boolean) {
    try {
      await getState().engine?.run("studcraft.project.iconPacks", { pack: id, on })
      project.read()
      loop.kick()
    } catch (e) {
      toast.error("That pack wasn't changed", { description: String(e) })
    }
  }

  return (
    <div className="flex flex-col gap-8">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex flex-col gap-1">
          <h2 className="text-xl font-semibold tracking-tight">Icon packs</h2>
          <p className="text-sm text-muted-foreground">Real icons for your games: your own packs and StudCraft's built-in icons. Your agent uses the ones that are on, never emoji.</p>
        </div>
        <Button onClick={() => setImporting(true)}>
          <Plus data-icon="inline-start" />
          Import pack
        </Button>
      </header>

      <section className="flex flex-col gap-3" aria-label="Icons for this project">
        <h3 className="text-base font-semibold">Icons for this project</h3>
        <IconSourcePicker onChanged={project.read} />
      </section>

      {loaded.state === "ready" && loaded.packs.length > 0 && (
        <div className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-(--icon) -translate-y-1/2 text-muted-foreground" />
          <Input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search icons by name" aria-label="Search icons" className="h-10 pl-9" />
          {query && (
            <Button variant="ghost" size="icon-sm" aria-label="Clear the search" className="absolute top-1/2 right-1.5 -translate-y-1/2" onClick={() => setQuery("")}>
              <X />
            </Button>
          )}
        </div>
      )}

      {loaded.state === "loading" ? (
        <div className="flex flex-col gap-4" aria-busy="true" aria-label="Loading icon packs">
          <Skeleton className="h-44 w-full rounded-2xl" />
          <Skeleton className="h-44 w-full rounded-2xl" />
        </div>
      ) : loaded.state === "failed" ? (
        <Alert variant="destructive">
          <TriangleAlert />
          <AlertTitle>The icon packs couldn't be read.</AlertTitle>
          <AlertDescription>{loaded.error}</AlertDescription>
          <AlertAction>
            <Button variant="outline" size="sm" onClick={refresh}>
              Try again
            </Button>
          </AlertAction>
        </Alert>
      ) : query.trim() ? (
        <SearchResults query={query.trim()} />
      ) : (
        <div className="flex flex-col gap-4">
          {loaded.packs.map((p) => (
            <PackCard key={p.id} pack={p} on={project.on ? (project.on[p.id] ?? true) : null} onToggle={(v) => void toggle(p.id, v)} onChanged={refresh} />
          ))}
          {!loaded.packs.some((p) => !p.builtIn) && <NoPacks onImport={() => setImporting(true)} />}
        </div>
      )}

      <ImportDialog open={importing} onOpenChange={setImporting} onImported={refresh} />
    </div>
  )
}

function NoPacks({ onImport }: { onImport: () => void }) {
  return (
    <Empty className="rounded-2xl border border-dashed py-14">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Shapes />
        </EmptyMedia>
        <EmptyTitle>No icon packs of your own yet</EmptyTitle>
        <EmptyDescription>Import a folder, a zip or a few SVG and PNG files so your GUIs match your game. Your agent will use them in your designs.</EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button onClick={onImport}>
          <Plus data-icon="inline-start" />
          Import pack
        </Button>
      </EmptyContent>
    </Empty>
  )
}

function IconTile({ icon, onPick }: { icon: IconRef; onPick?: () => void }) {
  const [broken, setBroken] = useState(false)
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <button
            type="button"
            onClick={onPick}
            disabled={!onPick}
            aria-label={icon.title}
            className="grid aspect-square place-items-center rounded-xl border bg-muted p-2.5 transition-colors outline-none hover:border-primary focus-visible:ring-3 focus-visible:ring-ring/30 disabled:cursor-default disabled:hover:border-border dark:bg-foreground/90"
          />
        }
      >
        {broken ? <Shapes className="size-5 text-muted-foreground" /> : <img src={icon.url} alt="" className="size-full object-contain" onError={() => setBroken(true)} />}
      </TooltipTrigger>
      <TooltipContent>{icon.title}</TooltipContent>
    </Tooltip>
  )
}

function PackCard({ pack, on, onToggle, onChanged }: { pack: IconPackCard; on: boolean | null; onToggle: (on: boolean) => void; onChanged: () => void }) {
  const [renaming, setRenaming] = useState(false)
  const [name, setName] = useState(pack.name)
  const [deleting, setDeleting] = useState(false)

  async function rename() {
    setRenaming(false)
    if (!name.trim() || name.trim() === pack.name) return setName(pack.name)
    try {
      await getState().engine?.iconRename(pack.id, name)
      onChanged()
    } catch (e) {
      setName(pack.name)
      toast.error("The pack wasn't renamed", { description: String(e) })
    }
  }

  async function remove() {
    try {
      await getState().engine?.iconDelete(pack.id)
      toast(`Deleted ${pack.name}`)
      onChanged()
    } catch (e) {
      toast.error("The pack wasn't deleted", { description: String(e) })
    }
  }

  return (
    <section className="flex flex-col gap-4 rounded-2xl border bg-card p-5" aria-label={pack.name}>
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex min-w-0 flex-1 items-center gap-2">
          {renaming ? (
            <Input
              autoFocus
              value={name}
              maxLength={60}
              aria-label="Pack name"
              onChange={(e) => setName(e.target.value)}
              onBlur={() => void rename()}
              onKeyDown={(e) => {
                if (e.key === "Enter") void rename()
                if (e.key === "Escape") {
                  setName(pack.name)
                  setRenaming(false)
                }
              }}
              className="h-8 max-w-xs"
            />
          ) : (
            <h3 className="truncate text-base font-semibold">{pack.name}</h3>
          )}
          <Badge variant="secondary">
            {pack.count} {pack.count === 1 ? "icon" : "icons"}
          </Badge>
          {pack.builtIn && <Badge variant="outline">Built-in</Badge>}
        </div>
        <label className="flex items-center gap-2 text-sm text-muted-foreground">
          {on === null ? "Open a file to choose" : "On for this project"}
          <Switch checked={on ?? false} disabled={on === null} onCheckedChange={onToggle} aria-label={`${pack.name} on for this project`} />
        </label>
        {!pack.builtIn && (
          <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={`More for ${pack.name}`} />}>
              <MoreHorizontal />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuGroup>
                <DropdownMenuItem onClick={() => setRenaming(true)}>
                  <Pencil />
                  Rename
                </DropdownMenuItem>
              </DropdownMenuGroup>
              <DropdownMenuSeparator />
              <DropdownMenuGroup>
                <DropdownMenuItem variant="destructive" onClick={() => setDeleting(true)}>
                  <Trash2 />
                  Delete
                </DropdownMenuItem>
              </DropdownMenuGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
      {pack.builtIn && (
        <p className="text-sm text-muted-foreground">
          Ships with StudCraft and works offline: {pack.parts.map((p) => `${p.name} (${p.count})`).join(", ")}.
        </p>
      )}
      <div className="grid grid-cols-8 gap-2 sm:grid-cols-10 lg:grid-cols-12">
        {pack.preview.map((i) => (
          <IconTile key={`${i.pack}/${i.name}`} icon={i} />
        ))}
      </div>
      {pack.count > pack.preview.length && <p className="text-sm text-muted-foreground">And {pack.count - pack.preview.length} more: search to find them.</p>}
      <AlertDialog open={deleting} onOpenChange={setDeleting}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Delete {pack.name}?</AlertDialogTitle>
            <AlertDialogDescription>
              Its {pack.count} icons are removed from StudCraft. Icons already placed in your designs stay. Your original files aren't touched.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction variant="destructive" onClick={() => void remove()}>
              Delete pack
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </section>
  )
}

function SearchResults({ query }: { query: string }) {
  const hasFile = useApp((s) => s.file !== null)
  const [found, setFound] = useState<IconRef[] | null>(null)
  const [placing, setPlacing] = useState(false)

  useEffect(() => {
    let stale = false
    const t = window.setTimeout(() => {
      getState()
        .engine?.iconSearch(query, null, 120)
        .then((r) => !stale && setFound(r))
        .catch(() => !stale && setFound([]))
    }, 150)
    return () => {
      stale = true
      window.clearTimeout(t)
    }
  }, [query])

  async function place(icon: IconRef) {
    setPlacing(true)
    try {
      await getState().engine?.run("studcraft.icons.place", { pack: icon.pack, name: icon.name })
      loop.kick()
      toast.success(`Placed ${icon.title} on the canvas`, { action: { label: "Show", onClick: () => go("/canvas") } })
    } catch (e) {
      toast.error("The icon wasn't placed", { description: String(e) })
    } finally {
      setPlacing(false)
    }
  }

  if (!found) {
    return (
      <div className="grid grid-cols-8 gap-2 sm:grid-cols-10 lg:grid-cols-12" aria-busy="true">
        {Array.from({ length: 12 }, (_, i) => (
          <Skeleton key={i} className="aspect-square rounded-xl" />
        ))}
      </div>
    )
  }
  if (found.length === 0) {
    return <p className="rounded-2xl border border-dashed p-8 text-center text-sm text-muted-foreground">No icon is called “{query}”.</p>
  }
  return (
    <div className="flex flex-col gap-3">
      <p className="flex items-center gap-2 text-sm text-muted-foreground">
        {placing && <Spinner />}
        {found.length} {found.length === 1 ? "icon" : "icons"}
        {hasFile ? ": click one to put it on the canvas." : ". Open a file to put one on the canvas."}
      </p>
      <div className="grid grid-cols-8 gap-2 sm:grid-cols-10 lg:grid-cols-12">
        {found.map((i) => (
          <IconTile key={`${i.pack}/${i.name}`} icon={i} onPick={hasFile && !placing ? () => void place(i) : undefined} />
        ))}
      </div>
    </div>
  )
}
