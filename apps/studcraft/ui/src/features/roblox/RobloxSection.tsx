// The Design panel's Roblox section: the screen the selection is in, checked on every device and
// each of its screen sizes (the bridge's `roblox/report.rs`): problems of the design itself, then
// each size passes or lists its problems with a plain-words fix (a click selects the layer), and a
// picture of the screen at that size; then what the export can't convert exactly.

import { useEffect, useState, type ReactNode } from "react"
import { ChevronDown, ChevronRight, Eye } from "@/components/icons"

import type { Finding, RobloxReport, ScreenPreview } from "@/bridge"
import { StatusDot } from "@/components/status-dot"
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Spinner } from "@/components/ui/spinner"
import { getState, loop, useApp } from "@/app/store"
import { Section } from "@/features/design-panel/fields"

/** The report, asked for again when the selection, the document or the device changes. */
export function useRobloxReport(): RobloxReport | null {
  const selection = useApp((s) => s.selection)
  const revision = useApp((s) => s.revision)
  const device = useApp((s) => s.devices?.device ?? null)
  const roblox = useApp((s) => s.devices !== null)
  const [report, setReport] = useState<RobloxReport | null>(null)
  useEffect(() => {
    let live = true
    if (!roblox) return
    void getState()
      .engine?.robloxReport()
      .then((r) => live && setReport(r))
      .catch(() => live && setReport(null))
    return () => {
      live = false
    }
  }, [selection, revision, device, roblox])
  return roblox ? report : null
}

async function select(node: number) {
  await getState().engine?.run("select.set", { ids: [String(node)] })
  loop.kick()
}

/** The widest a preview is drawn, in pixels. */
const PREVIEW_WIDTH = 960

function Problems({ findings }: { findings: Finding[] }) {
  return (
    <ul className="mb-1 ml-7 flex flex-col gap-1">
      {findings.map((f, i) => (
        <li key={i}>
          <button type="button" onClick={() => void select(f.node)} className="w-full rounded-md px-2 py-1 text-left text-xs hover:bg-accent" title={`Select ${f.name}`}>
            <span className="flex items-center gap-1.5 font-medium">
              <StatusDot state={f.severity === "fail" ? "fail" : "warn"} />
              <span className="truncate">{f.name || "Layer"}</span>
            </span>
            <span className="block text-muted-foreground">{f.message}</span>
            <span className="block text-foreground">Fix: {f.fix}</span>
          </button>
        </li>
      ))}
    </ul>
  )
}

function count(fails: number) {
  return `${fails} ${fails === 1 ? "problem" : "problems"}`
}

/** A row that opens a list under it. */
function Row({ open, toggle, dot, name, status, action }: { open: boolean | null; toggle: () => void; dot: "pass" | "warn" | "fail"; name: string; status: string; action?: ReactNode }) {
  return (
    <div className="flex items-center gap-1">
      <button type="button" aria-expanded={open ?? undefined} onClick={toggle} className="flex h-8 min-w-0 flex-1 items-center gap-2 rounded-md px-2 text-left text-xs hover:bg-accent">
        {open === null ? <span className="size-3" /> : open ? <ChevronDown className="size-(--icon)" /> : <ChevronRight className="size-(--icon)" />}
        <StatusDot state={dot} />
        <span className="truncate font-medium">{name}</span>
        <span className="ml-auto shrink-0 text-muted-foreground">{status}</span>
      </button>
      {action}
    </div>
  )
}

export function RobloxSection() {
  const r = useRobloxReport()
  const [open, setOpen] = useState<string | null>(null)
  const [sizeOpen, setSizeOpen] = useState<string | null>(null)
  const [preview, setPreview] = useState<{ name: string; picture: ScreenPreview | null; error: string | null } | null>(null)
  if (!r) return null
  const shown = open ?? r.device
  async function show(size: { id: string; name: string; width: number }) {
    const engine = getState().engine
    if (!r || !engine) return
    setPreview({ name: size.name, picture: null, error: null })
    try {
      const picture = await engine.robloxPreview(r.screen.id, size.id, Math.min(1, PREVIEW_WIDTH / size.width))
      setPreview({ name: size.name, picture, error: null })
    } catch (e) {
      setPreview({ name: size.name, picture: null, error: String(e) })
    }
  }
  return (
    <Section title="Roblox">
      <p className="truncate px-4 pb-2 text-xs text-muted-foreground">Checks for {r.screen.name}</p>
      <ul className="px-2">
        {r.devices.map((d) => {
          const fails = d.findings.filter((f) => f.severity === "fail").length
          const expanded = shown === d.id
          const design = d.findings.filter((f) => f.size === null)
          return (
            <li key={d.id}>
              <Row
                open={expanded}
                toggle={() => setOpen(expanded ? "" : d.id)}
                dot={d.passed ? (d.findings.length ? "warn" : "pass") : "fail"}
                name={d.name}
                status={d.passed ? (d.findings.length ? `Passes, ${d.findings.length} to look at` : "Passes") : count(fails)}
              />
              {expanded && (
                <ul className="ml-4">
                  {design.length > 0 && (
                    <li>
                      <Row
                        open={sizeOpen === `${d.id}:design`}
                        toggle={() => setSizeOpen(sizeOpen === `${d.id}:design` ? null : `${d.id}:design`)}
                        dot="fail"
                        name="Every size"
                        status={count(design.filter((f) => f.severity === "fail").length)}
                      />
                      {sizeOpen === `${d.id}:design` && <Problems findings={design} />}
                    </li>
                  )}
                  {d.sizes.map((z) => {
                    const own = d.findings.filter((f) => f.size === z.id)
                    const key = `${d.id}:${z.id}`
                    return (
                      <li key={z.id}>
                        <Row
                          open={own.length ? sizeOpen === key : null}
                          toggle={() => setSizeOpen(sizeOpen === key ? null : key)}
                          dot={z.passed ? (own.length ? "warn" : "pass") : "fail"}
                          name={z.name}
                          status={z.passed ? "Passes" : count(z.problems)}
                          action={
                            <Button size="icon-xs" variant="ghost" aria-label={`See ${r.screen.name} on ${z.name}`} title={`See it on ${z.name}`} onClick={() => void show(z)}>
                              <Eye />
                            </Button>
                          }
                        />
                        {sizeOpen === key && own.length > 0 && <Problems findings={own} />}
                      </li>
                    )
                  })}
                </ul>
              )}
            </li>
          )
        })}
      </ul>
      {r.warnings.length > 0 && (
        <div className="px-4 pt-2">
          <p className="text-xs font-semibold">Export notes</p>
          <ul className="mt-1 list-disc flex flex-col gap-1 pl-4 text-xs text-muted-foreground [overflow-wrap:anywhere]">
            {r.warnings.map((w, i) => (
              <li key={i}>{w}</li>
            ))}
          </ul>
        </div>
      )}
      <Dialog open={preview !== null} onOpenChange={(o) => !o && setPreview(null)}>
        <DialogContent className="sm:max-w-[min(1000px,calc(100%-2rem))]">
          <DialogHeader>
            <DialogTitle>
              {r.screen.name} on {preview?.name}
            </DialogTitle>
            <DialogDescription>Each piece at the size and place Roblox gives it on this screen. Red outlines are problems; the dark band is the Roblox top bar.</DialogDescription>
          </DialogHeader>
          {preview?.picture ? (
            <img src={`data:image/png;base64,${preview.picture.png}`} alt={`${r.screen.name} on ${preview.name}`} className="h-auto w-full rounded-lg border" />
          ) : preview?.error ? (
            <p className="text-sm text-destructive">{preview.error}</p>
          ) : (
            <div className="grid h-48 place-items-center">
              <Spinner className="text-muted-foreground" />
            </div>
          )}
        </DialogContent>
      </Dialog>
    </Section>
  )
}
