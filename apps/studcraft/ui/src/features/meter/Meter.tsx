// Live speed numbers for the step 1 comparison: pictures drawn per second, drag delay (pointer
// event to the frame showing it), engine and round-trip time, and how long the file took to open.

import { useEffect, useState } from "react"

import type { Way } from "@/bridge"
import type { Loop, Stats } from "@/features/canvas/loop"

const f1 = (v: number) => v.toFixed(1)

export function Meter({ loop, way, openMs }: { loop: Loop; way: Way; openMs: number | null }) {
  const [s, setS] = useState<Stats | null>(null)
  useEffect(() => {
    const id = setInterval(() => setS(loop.stats()), 500)
    return () => clearInterval(id)
  }, [loop])

  const rows: [string, string][] = s
    ? [
        ["Way", way === "A" ? "A: engine in Rust" : "B: engine in WebAssembly"],
        ["Canvas updates /s", String(s.fps)],
        ["Ticks /s", String(s.ticks)],
        ["Drag delay (ms)", s.dragMs ? `${f1(s.dragMs)} (worst ${f1(s.dragMaxMs)})` : "–"],
        ["Engine per tick (ms)", f1(s.engineMs)],
        ["Round trip (ms)", f1(s.roundMs)],
        ["Pixels sent (MB/s)", f1(s.mbps)],
        ["Radius to canvas (ms)", s.editMs ? f1(s.editMs) : "–"],
        ["File open (ms)", openMs === null ? "–" : String(Math.round(openMs))],
      ]
    : []

  return (
    <div className="flex flex-col gap-1.5">
      <div className="text-xs font-medium text-muted-foreground">Meter</div>
      <dl className="grid grid-cols-[1fr_auto] gap-x-3 gap-y-1 text-xs tabular-nums">
        {rows.map(([k, v]) => (
          <div key={k} className="contents">
            <dt className="text-muted-foreground">{k}</dt>
            <dd className="text-right">{v}</dd>
          </div>
        ))}
      </dl>
    </div>
  )
}
