// Scripted test runs (step 1's measurement, kept for the zoom work): started with
// `STUDCRAFT_FILE=<part of an example's name>` the app opens that example; with
// `STUDCRAFT_MEASURE=<folder>` it measures every example on the Canvas page and saves the results
// there. Otherwise this does nothing and the meter stays hidden.

import { useEffect, useState } from "react"

import { examples, saveReport, startup, type Example } from "@/bridge"
import { go } from "@/app/nav"
import { openExample } from "@/app/files"
import { getState, loop } from "@/app/store"
import { measure } from "./measure"
import { Meter } from "./Meter"

let measuring = false
const listeners = new Set<(on: boolean) => void>()

const frame = () => new Promise<number>((r) => requestAnimationFrame(r))

/** The canvas element once the Canvas page shows it. */
async function canvasBox() {
  for (;;) {
    const el = document.querySelector<HTMLElement>("[aria-label=Canvas]")
    if (el) return el.getBoundingClientRect()
    await frame()
  }
}

async function measureAll(list: Example[]) {
  const engine = getState().engine
  if (!engine) return
  go("/canvas")
  const results = []
  for (const f of list) {
    await canvasBox()
    const t0 = performance.now()
    await engine.open(f)
    const open_ms = Math.round(performance.now() - t0)
    loop.push({ t: "reset" })
    loop.kick()
    const box = await canvasBox()
    const r = await measure(engine, loop, box.width, box.height)
    results.push({ file: f.name, open_ms, canvas: [Math.round(box.width), Math.round(box.height)], dpr: window.devicePixelRatio, ...r })
  }
  const text = JSON.stringify(results, null, 2)
  await saveReport("results.json", text).catch(() => {})
  console.log(text)
}

export function MeasureRoot() {
  useEffect(() => {
    ;(async () => {
      const start = await startup().catch(() => ({ measure: false, file: null }))
      const list = await examples().catch(() => [])
      const want = start.file?.toLowerCase()
      const first = want ? list.find((f) => f.name.toLowerCase().includes(want)) : undefined
      if (first) await openExample(first)
      if (start.measure) {
        measuring = true
        for (const fn of listeners) fn(true)
        await measureAll(list)
      }
    })()
  }, [])
  return null
}

/** The live meter beside the canvas, only while the app was started to measure. */
export function MeterPanel() {
  const [on, setOn] = useState(measuring)
  useEffect(() => {
    listeners.add(setOn)
    return () => {
      listeners.delete(setOn)
    }
  }, [])
  if (!on) return null
  return (
    <aside className="w-56 shrink-0 border-l p-3" aria-label="Meter">
      <Meter loop={loop} openMs={null} />
    </aside>
  )
}
