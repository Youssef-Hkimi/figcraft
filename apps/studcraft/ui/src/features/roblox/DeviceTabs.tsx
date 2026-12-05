// Roblox mode on the canvas (prototype v4's device tabs): PC | Phone | Console over the canvas,
// each with a dot for the screen the selection is in, and the chosen device drawn over that
// screen (the bridge's `roblox/`: its whole screen, the edges the game covers, the phone's
// thumbstick and jump button, the layers with problems on any of its screen sizes, each with its
// fix in plain words). Drawn only; the canvas keeps the pointer.

import { Gamepad2, Monitor, Smartphone } from "@/components/icons"

import type { Box, DeviceId, DeviceMarks, DeviceTabs as Tabs } from "@/bridge"
import { StatusDot } from "@/components/status-dot"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { loop, useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { ProjectDevicesButton } from "./ProjectDevices"

const ICON = { pc: Monitor, phone: Smartphone, console: Gamepad2 } satisfies Record<DeviceId, typeof Monitor>

function choose(id: DeviceId) {
  loop.push({ t: "device", id })
  loop.kick()
}

function tip(tabs: Tabs, t: Tabs["tabs"][number]) {
  if (!tabs.screen) return `${t.name}: select a layer in a screen to check it`
  if (t.dot === "fail") return `${t.name}: ${t.problems} ${t.problems === 1 ? "problem" : "problems"} in ${tabs.screen.name}`
  return `${t.name}: ${tabs.screen.name} passes every check`
}

function Rect({ b, className, dash }: { b: Box; className: string; dash?: boolean }) {
  return <rect x={b[0]} y={b[1]} width={Math.max(0, b[2])} height={Math.max(0, b[3])} className={className} strokeDasharray={dash ? "4 3" : undefined} />
}

function Marks({ m }: { m: DeviceMarks }) {
  const [x, y] = m.screen
  return (
    <svg className="pointer-events-none absolute inset-0 size-full overflow-hidden" aria-hidden>
      {m.covered.map((b, i) => (
        <Rect key={`c${i}`} b={b} className="fill-foreground/10" />
      ))}
      <Rect b={m.screen} className="fill-none stroke-muted-foreground" />
      <Rect b={m.safe} className="fill-none stroke-success" dash />
      {m.controls.map((z) => (
        <g key={z.label}>
          <rect x={z.rect[0]} y={z.rect[1]} width={z.rect[2]} height={z.rect[3]} rx={Math.min(z.rect[2], z.rect[3]) / 2} className="fill-warning/15 stroke-warning" />
          <text x={z.rect[0] + z.rect[2] / 2} y={z.rect[1] - 4} textAnchor="middle" className="fill-warning text-xs font-medium">
            {z.label}
          </text>
        </g>
      ))}
      {m.problems.map((p, i) => (
        <Rect key={`p${i}`} b={p.rect} className={cn("fill-none stroke-2", p.fail ? "stroke-destructive" : "stroke-warning")} />
      ))}
      <text x={x} y={y - 6} className="fill-muted-foreground text-xs font-medium">
        {m.label}
      </text>
    </svg>
  )
}

/** Each layer with a problem gets its fix in plain words, just above it (inside when at the top). */
function Fixes({ m }: { m: DeviceMarks }) {
  return (
    <div className="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden>
      {m.problems.map((p, i) => {
        const above = p.rect[1] > 30
        return (
          <div
            key={i}
            className={cn(
              "absolute max-w-72 truncate rounded-md border bg-background px-1.5 py-0.5 text-xs font-medium shadow-sm",
              p.fail ? "border-destructive text-destructive" : "border-warning text-foreground",
            )}
            style={{ left: p.rect[0], top: above ? p.rect[1] - 24 : p.rect[1] + 2 }}
          >
            {p.fix}
            {p.count > 1 && ` (+${p.count - 1} more)`}
          </div>
        )
      })}
    </div>
  )
}

export function DeviceTabs() {
  const tabs = useApp((s) => s.devices)
  const marks = useApp((s) => s.marks)
  if (!tabs) return null
  return (
    <>
      {marks && <Marks m={marks} />}
      {marks && <Fixes m={marks} />}
      <div className="absolute top-3 left-1/2 z-10 -translate-x-1/2">
        <div role="tablist" aria-label="Roblox device" className="flex items-center rounded-2xl border bg-background/95 p-0.5 shadow-sm backdrop-blur">
          {tabs.tabs.map((t) => {
            const Icon = ICON[t.id]
            const active = t.id === tabs.device
            return (
              <Tooltip key={t.id}>
                <TooltipTrigger
                  render={
                    <button
                      type="button"
                      role="tab"
                      aria-selected={active}
                      aria-label={tip(tabs, t)}
                      onClick={() => choose(t.id)}
                      className={cn(
                        "flex h-7 items-center gap-1.5 rounded-xl px-2.5 text-sm font-medium outline-none focus-visible:ring-3 focus-visible:ring-ring/30",
                        active ? "bg-muted text-foreground" : "text-muted-foreground hover:text-foreground",
                      )}
                    />
                  }
                >
                  <Icon className="size-(--icon)" />
                  <span>{t.name}</span>
                  <StatusDot state={t.dot} />
                </TooltipTrigger>
                <TooltipContent side="bottom">{tip(tabs, t)}</TooltipContent>
              </Tooltip>
            )
          })}
          <span className="mx-0.5 h-4 w-px bg-border" aria-hidden />
          <ProjectDevicesButton />
        </div>
      </div>
    </>
  )
}
