// Send to Studio: checks the screen the selection is in on every device and exports it (the
// bridge's `roblox/`), then saves the file StudCraft's Studio plugin imports, or copies the Luau
// script that builds the same GUI. "Install the Studio plugin" copies the plugin into Roblox
// Studio's plugins folder, after asking.

import { useEffect, useState } from "react"
import { Copy, Download, Puzzle, Send } from "lucide-react"
import { toast } from "sonner"

import type { RobloxReport, StudioPlugin } from "@/bridge"
import { StatusDot } from "@/components/status-dot"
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
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { getState, useApp } from "@/app/store"

function Checks({ r }: { r: RobloxReport }) {
  return (
    <div className="space-y-3">
      <ul className="divide-y rounded-xl border">
        {r.devices.map((d) => {
          const fails = d.findings.filter((f) => f.severity === "fail")
          return (
            <li key={d.id} className="flex items-start gap-3 px-3 py-2 text-sm">
              <StatusDot state={d.passed ? "pass" : "fail"} className="mt-1.5" />
              <div className="min-w-0">
                <p className="font-medium">
                  {d.name}: {d.passed ? "passes" : `${fails.length} ${fails.length === 1 ? "problem" : "problems"}`}
                </p>
                {fails.slice(0, 3).map((f, i) => (
                  <p key={i} className="truncate text-xs text-muted-foreground" title={`${f.message} Fix: ${f.fix}`}>
                    {f.name}: {f.message}
                  </p>
                ))}
                {fails.length > 3 && <p className="text-xs text-muted-foreground">and {fails.length - 3} more (the Design panel's Roblox section lists them)</p>}
              </div>
            </li>
          )
        })}
      </ul>
      {r.warnings.length > 0 && (
        <div>
          <p className="text-sm font-medium">What won't look exactly the same in Roblox</p>
          <ul className="mt-1 max-h-28 list-disc space-y-1 overflow-auto pl-5 text-xs text-muted-foreground [overflow-wrap:anywhere]">
            {r.warnings.map((w, i) => (
              <li key={i}>{w}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  )
}

function PluginRow() {
  const [plugin, setPlugin] = useState<StudioPlugin | null>(null)
  const [asking, setAsking] = useState(false)
  useEffect(() => {
    void getState()
      .engine?.studioPlugin()
      .then(setPlugin)
      .catch(() => setPlugin(null))
  }, [])
  const install = async () => {
    try {
      const p = await getState().engine?.studioInstallPlugin()
      if (p) setPlugin(p)
      toast("Studio plugin installed. Restart Roblox Studio to see it.")
    } catch (e) {
      toast.error(String(e))
    }
  }
  if (!plugin) return null
  const state = plugin.installed ? (plugin.current ? "Installed" : "An older version is installed") : "Not installed"
  return (
    <div className="flex items-center gap-3 rounded-xl border px-3 py-2 text-sm">
      <Puzzle className="size-4 text-muted-foreground" />
      <div className="min-w-0 flex-1">
        <p className="font-medium">StudCraft's Studio plugin</p>
        <p className="text-xs text-muted-foreground">{state}. In Studio: Plugins, StudCraft, Import GUI, then pick the saved file.</p>
      </div>
      {!plugin.current && (
        <Button size="sm" variant="outline" onClick={() => setAsking(true)} disabled={!plugin.folder}>
          {plugin.installed ? "Update…" : "Install…"}
        </Button>
      )}
      <AlertDialog open={asking} onOpenChange={setAsking}>
        <AlertDialogContent className="grid-cols-[minmax(0,1fr)]">
          <AlertDialogHeader>
            <AlertDialogTitle>Install the Studio plugin?</AlertDialogTitle>
            <AlertDialogDescription className="[overflow-wrap:anywhere]">
              This copies one file, StudCraftImport.lua, into Roblox Studio's plugins folder ({plugin.folder}). Restart Studio to see it.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction onClick={() => void install()}>Install</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}

/** Ask for the dialog for the screen the selection is in (after selecting it elsewhere). */
export const SEND_EVENT = "studcraft:send-to-studio"

export function SendToStudio() {
  const roblox = useApp((s) => s.devices !== null)
  const screen = useApp((s) => s.devices?.screen ?? null)
  const [open, setOpen] = useState(false)
  const [report, setReport] = useState<RobloxReport | null>(null)

  const start = async () => {
    setReport(null)
    setOpen(true)
    try {
      setReport((await getState().engine?.robloxReport()) ?? null)
    } catch (e) {
      toast.error(String(e))
    }
  }
  const save = async () => {
    if (!report) return
    try {
      const where = await getState().engine?.studioSave(report.screen.id)
      if (where) toast(`Saved ${where.replace(/^.*[\\/]/, "")} for Roblox Studio`)
    } catch (e) {
      toast.error(String(e))
    }
  }
  const copy = async () => {
    if (!report) return
    try {
      await getState().engine?.studioCopyLuau(report.screen.id)
      toast("Luau script copied: paste it in Studio's command bar")
    } catch (e) {
      toast.error(String(e))
    }
  }

  // The Gallery's Send to Studio selects the screen first, then asks for this dialog.
  useEffect(() => {
    const ask = () => void start()
    window.addEventListener(SEND_EVENT, ask)
    return () => window.removeEventListener(SEND_EVENT, ask)
  })
  if (!roblox) return null

  return (
    <>
      <Button size="sm" variant="outline" onClick={() => void start()} disabled={!screen} title={screen ? `Send ${screen.name} to Roblox Studio` : "Select a layer in a screen first"}>
        <Send data-icon="inline-start" />
        Send to Studio
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="grid-cols-[minmax(0,1fr)] sm:max-w-lg">
          <DialogHeader>
            <DialogTitle>Send {report?.screen.name ?? screen?.name ?? "screen"} to Roblox Studio</DialogTitle>
            <DialogDescription>Checked on every device. Problems don't stop the export, but players will see them.</DialogDescription>
          </DialogHeader>
          {report ? <Checks r={report} /> : <p className="text-sm text-muted-foreground">Checking…</p>}
          <PluginRow />
          <DialogFooter>
            <Button variant="outline" onClick={() => void copy()} disabled={!report}>
              <Copy data-icon="inline-start" />
              Copy Luau script
            </Button>
            <Button onClick={() => void save()} disabled={!report}>
              <Download data-icon="inline-start" />
              Save file for Studio…
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </>
  )
}
