// The Design panel's Roblox section: the screen the selection is in, checked on every device
// (the bridge's `roblox/report.rs`): each device passes or lists its problems, a click selects the
// layer; then what the export can't convert exactly.

import { useEffect, useState } from "react"
import { ChevronDown, ChevronRight } from "@/components/icons"

import type { RobloxReport } from "@/bridge"
import { StatusDot } from "@/components/status-dot"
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

export function RobloxSection() {
  const r = useRobloxReport()
  const [open, setOpen] = useState<string | null>(null)
  if (!r) return null
  const shown = open ?? r.device
  return (
    <Section title="Roblox">
      <p className="truncate px-4 pb-2 text-xs text-muted-foreground">Checks for {r.screen.name}</p>
      <ul className="px-2">
        {r.devices.map((d) => {
          const fails = d.findings.filter((f) => f.severity === "fail").length
          const expanded = shown === d.id && d.findings.length > 0
          return (
            <li key={d.id}>
              <button
                type="button"
                aria-expanded={expanded}
                onClick={() => setOpen(expanded ? "" : d.id)}
                className="flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-xs hover:bg-accent"
              >
                {d.findings.length > 0 ? (expanded ? <ChevronDown className="size-(--icon)" /> : <ChevronRight className="size-(--icon)" />) : <span className="size-3" />}
                <StatusDot state={d.passed ? (d.findings.length ? "warn" : "pass") : "fail"} />
                <span className="font-medium">{d.name}</span>
                <span className="ml-auto text-muted-foreground">
                  {d.passed ? (d.findings.length ? `Passes, ${d.findings.length} to look at` : "Passes") : `${fails} ${fails === 1 ? "problem" : "problems"}`}
                </span>
              </button>
              {expanded && (
                <ul className="mb-1 ml-7 flex flex-col gap-1">
                  {d.findings.map((f, i) => (
                    <li key={i}>
                      <button
                        type="button"
                        onClick={() => void select(f.node)}
                        className="w-full rounded-md px-2 py-1 text-left text-xs hover:bg-accent"
                        title={`Select ${f.name}`}
                      >
                        <span className="flex items-center gap-1.5 font-medium">
                          <StatusDot state={f.severity === "fail" ? "fail" : "warn"} />
                          <span className="truncate">{f.name || "Layer"}</span>
                        </span>
                        <span className="block text-muted-foreground">{f.message}</span>
                        <span className="block text-muted-foreground">Fix: {f.fix}</span>
                      </button>
                    </li>
                  ))}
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
    </Section>
  )
}
