// Import an icon pack: from a folder, a zip or single SVG and PNG files, with a name and the
// person's word that they have the rights to the icons (required).

import { useState } from "react"
import { FileArchive, Files, FolderOpen } from "@/components/icons"
import { toast } from "sonner"

import type { IconPackCard } from "@/bridge"
import { getState } from "@/app/store"
import { Spinner } from "@/components/ui/spinner"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import { cn } from "@/lib/utils"

type How = "folder" | "zip" | "files"

const SOURCES: { id: How; label: string; text: string; icon: typeof FolderOpen }[] = [
  { id: "folder", label: "A folder", text: "Every SVG and PNG inside it", icon: FolderOpen },
  { id: "zip", label: "A zip file", text: "As downloaded from an icon site", icon: FileArchive },
  { id: "files", label: "Single files", text: "Pick one or more SVG or PNG files", icon: Files },
]

export function ImportDialog({ open, onOpenChange, onImported }: { open: boolean; onOpenChange: (open: boolean) => void; onImported: (pack: IconPackCard) => void }) {
  const [how, setHow] = useState<How>("folder")
  const [name, setName] = useState("")
  const [rights, setRights] = useState(false)
  const [busy, setBusy] = useState(false)

  async function run() {
    const engine = getState().engine
    if (!engine || !rights) return
    setBusy(true)
    try {
      const pack = await engine.iconImport(how, name.trim() || null, rights)
      if (!pack) return
      toast.success(`Imported ${pack.count} ${pack.count === 1 ? "icon" : "icons"} into ${pack.name}`)
      onImported(pack)
      setName("")
      setRights(false)
      onOpenChange(false)
    } catch (e) {
      toast.error("The icons weren't imported", { description: String(e) })
    } finally {
      setBusy(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={(o) => !busy && onOpenChange(o)}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Import an icon pack</DialogTitle>
          <DialogDescription>SVG and PNG icons. They stay on this computer, and your agent can use them in your designs.</DialogDescription>
        </DialogHeader>
        <RadioGroup aria-label="Import from" value={how} onValueChange={(v) => setHow(v as How)} className="grid grid-cols-1 gap-2 sm:grid-cols-3">
          {SOURCES.map((s) => (
            <label
              key={s.id}
              className={cn("flex cursor-pointer flex-col gap-2 rounded-xl border p-3 transition-colors hover:bg-accent/50", how === s.id && "border-primary bg-accent/40")}
            >
              <span className="flex items-center justify-between">
                <s.icon className="size-4.5 text-muted-foreground" />
                <RadioGroupItem value={s.id} />
              </span>
              <span className="text-sm font-medium">{s.label}</span>
              <span className="text-[13px] leading-snug text-muted-foreground">{s.text}</span>
            </label>
          ))}
        </RadioGroup>
        <div className="flex flex-col gap-2">
          <Label htmlFor="pack-name">Pack name</Label>
          <Input id="pack-name" value={name} onChange={(e) => setName(e.target.value)} placeholder="Named after the folder or zip when left empty" maxLength={60} />
        </div>
        <label htmlFor="pack-rights" className="flex cursor-pointer items-start gap-3 rounded-xl border p-3">
          <Checkbox id="pack-rights" checked={rights} onCheckedChange={(v) => setRights(v === true)} className="mt-0.5" />
          <span className="flex flex-col gap-0.5">
            <span className="block text-sm font-medium">I have the rights to use these icons.</span>
            <span className="block text-[13px] text-muted-foreground">They're mine, free to use, or licensed to me for my games.</span>
          </span>
        </label>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={busy}>
            Cancel
          </Button>
          <Button onClick={() => void run()} disabled={!rights || busy}>
            {busy && <Spinner data-icon="inline-start" />}
            {busy ? "Importing…" : "Choose and import"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
