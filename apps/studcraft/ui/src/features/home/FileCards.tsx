// Home's file browser: a card per file with the picture the engine saved in it, its name and last
// change; click to open, right-click (or the ⋯ button) to pin, rename, duplicate, show in folder or
// remove from recent. Templates use the same card and open as new, unsaved files.

import { useEffect, useState, type ReactNode } from "react"
import { Copy, ExternalLink, FileX, FolderOpen, ImageOff, MoreHorizontal, Pencil, Pin, PinOff, Sparkles, X } from "@/components/icons"
import { toast } from "sonner"

import type { Example, RecentCard } from "@/bridge"
import { openRecent, openTemplate } from "@/app/files"
import { getSettings, setSettings } from "@/app/settings"
import { filesChanged, getState } from "@/app/store"
import { Button } from "@/components/ui/button"
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/components/ui/context-menu"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import { cn } from "@/lib/utils"

/** "Edited just now", "Edited 5 minutes ago", "Edited yesterday", "Edited 4 Dec". */
export function edited(secs: number | null): string {
  if (secs === null) return "Not on this computer"
  const ago = Date.now() / 1000 - secs
  if (ago < 60) return "Edited just now"
  if (ago < 3600) return `Edited ${Math.floor(ago / 60)} min ago`
  if (ago < 86400) return `Edited ${Math.floor(ago / 3600)} h ago`
  if (ago < 2 * 86400) return "Edited yesterday"
  if (ago < 7 * 86400) return `Edited ${Math.floor(ago / 86400)} days ago`
  return `Edited ${new Date(secs * 1000).toLocaleDateString([], { day: "numeric", month: "short" })}`
}

function useThumbnail(path: string, enabled: boolean) {
  const [url, setUrl] = useState<string | null | undefined>(enabled ? undefined : null)
  useEffect(() => {
    if (!enabled) return
    let live = true
    getState()
      .engine?.fileThumbnail(path)
      .then((u) => live && setUrl(u))
      .catch(() => live && setUrl(null))
    return () => {
      live = false
    }
  }, [path, enabled])
  return url
}

function Picture({ path, exists, icon }: { path: string; exists: boolean; icon?: ReactNode }) {
  const url = useThumbnail(path, exists)
  return (
    <div className="grid aspect-[16/10] place-items-center overflow-hidden rounded-xl bg-muted">
      {url === undefined ? (
        <Skeleton className="size-full rounded-none" />
      ) : url ? (
        <img src={url} alt="" className="size-full object-contain" draggable={false} />
      ) : (
        <span className="flex flex-col items-center gap-2 text-muted-foreground">
          {icon ?? (exists ? <ImageOff className="size-6" /> : <FileX className="size-6" />)}
          <span className="text-[13px]">{exists ? "No picture yet" : "File not found"}</span>
        </span>
      )}
    </div>
  )
}

async function togglePin(path: string, pin: boolean) {
  const now = getSettings()?.pinned ?? []
  await setSettings({ pinned: pin ? [path, ...now.filter((p) => p !== path)] : now.filter((p) => p !== path) })
}

async function act(what: string, fn: () => Promise<unknown>, done?: string) {
  try {
    await fn()
    if (done) toast(done)
    filesChanged()
  } catch (e) {
    toast.error(`${what} didn't work`, { description: String(e) })
  }
}

export function FileCard({ file, pinned }: { file: RecentCard; pinned: boolean }) {
  const [renaming, setRenaming] = useState(false)
  const engine = () => getState().engine!

  const items = (Item: typeof ContextMenuItem | typeof DropdownMenuItem, Separator: typeof ContextMenuSeparator | typeof DropdownMenuSeparator) => (
    <>
      <Item onClick={() => void openRecent(file.path)} disabled={!file.exists}>
        <ExternalLink />
        Open
      </Item>
      <Item onClick={() => void togglePin(file.path, !pinned)}>
        {pinned ? <PinOff /> : <Pin />}
        {pinned ? "Unpin" : "Pin to the top"}
      </Item>
      <Separator />
      <Item onClick={() => setRenaming(true)} disabled={!file.exists}>
        <Pencil />
        Rename…
      </Item>
      <Item disabled={!file.exists} onClick={() => void act("Duplicate", () => engine().fileDuplicate(file.path), `Made a copy of ${file.name}`)}>
        <Copy />
        Duplicate
      </Item>
      <Item disabled={!file.exists} onClick={() => void act("Show in folder", () => engine().fileShow(file.path))}>
        <FolderOpen />
        Show in folder
      </Item>
      <Separator />
      <Item
        variant="destructive"
        onClick={() =>
          void act("Remove from recent", async () => {
            await engine().run("file.openRecent", { remove: file.path })
            if (pinned) await togglePin(file.path, false)
          })
        }
      >
        <X />
        Remove from recent
      </Item>
    </>
  )

  return (
    <>
      <ContextMenu>
        <ContextMenuTrigger
          render={
            <div className="group relative rounded-2xl border bg-card p-2 transition-colors hover:border-foreground/20 focus-within:ring-3 focus-within:ring-ring/30" />
          }
        >
          <button type="button" onClick={() => void openRecent(file.path)} title={file.path} className="block w-full text-left outline-none" aria-label={`Open ${file.name}`}>
            <Picture path={file.path} exists={file.exists} />
            <span className="flex items-center gap-1.5 px-1.5 pt-2.5">
              {pinned && <Pin className="size-(--icon) shrink-0 text-muted-foreground" aria-label="Pinned" />}
              <span className="truncate text-sm font-medium">{file.name}</span>
            </span>
            <span className="block truncate px-1.5 pb-1 text-[13px] text-muted-foreground">{file.exists ? edited(file.modified) : "File not found"}</span>
          </button>
          <div className="absolute top-3.5 right-3.5 flex gap-1 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
            <DropdownMenu>
              <DropdownMenuTrigger render={<Button variant="secondary" size="icon-sm" aria-label={`More for ${file.name}`} className="shadow-sm" />}>
                <MoreHorizontal />
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" className="w-52">
                <DropdownMenuGroup>
                  {items(DropdownMenuItem, DropdownMenuSeparator)}
                </DropdownMenuGroup>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent className="w-52">{items(ContextMenuItem, ContextMenuSeparator)}</ContextMenuContent>
      </ContextMenu>
      <RenameDialog file={file} open={renaming} onOpenChange={setRenaming} pinned={pinned} />
    </>
  )
}

function RenameDialog({ file, open, onOpenChange, pinned }: { file: RecentCard; open: boolean; onOpenChange: (o: boolean) => void; pinned: boolean }) {
  const [name, setName] = useState(file.name)
  const [busy, setBusy] = useState(false)

  async function rename() {
    const wanted = name.trim()
    if (!wanted || wanted === file.name) return onOpenChange(false)
    setBusy(true)
    try {
      const to = await getState().engine!.fileRename(file.path, wanted)
      if (pinned) {
        const now = getSettings()?.pinned ?? []
        await setSettings({ pinned: now.map((p) => (p === file.path ? to : p)) })
      }
      filesChanged()
      toast(`Renamed to ${wanted}`)
      onOpenChange(false)
    } catch (e) {
      toast.error("The file wasn't renamed", { description: String(e) })
    } finally {
      setBusy(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-sm">
        <DialogHeader>
          <DialogTitle>Rename file</DialogTitle>
          <DialogDescription>The file is renamed on your computer, in the same folder.</DialogDescription>
        </DialogHeader>
        <Input
          autoFocus
          value={name}
          maxLength={120}
          aria-label="File name"
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && void rename()}
          className="h-10"
        />
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={busy}>
            Cancel
          </Button>
          <Button onClick={() => void rename()} disabled={busy || !name.trim()}>
            Rename
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}

export function TemplateCard({ template }: { template: Example }) {
  const name = template.name.replace(/\s*\(example\)$/i, "")
  return (
    <button
      type="button"
      onClick={() => void openTemplate(template)}
      className="group rounded-2xl border bg-card p-2 text-left transition-colors outline-none hover:border-foreground/20 focus-visible:ring-3 focus-visible:ring-ring/30"
    >
      <Picture path={template.path} exists icon={<Sparkles className="size-6" />} />
      <span className="block truncate px-1.5 pt-2.5 text-sm font-medium">{name}</span>
      <span className="block px-1.5 pb-1 text-[13px] text-muted-foreground">Starter template</span>
    </button>
  )
}

/** A grid of cards, from two to four across. */
export function CardGrid({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={cn("grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-4", className)}>{children}</div>
}
