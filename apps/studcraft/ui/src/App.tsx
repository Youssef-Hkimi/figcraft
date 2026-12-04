// Step 1 test screen: the canvas, a plain layers list, one corner-radius field and a meter, with a
// switch between the two ways of running FigCraft's engine (A: in the app's Rust side, B: as
// WebAssembly inside the interface). Everything goes through bridge.ts.

import { useEffect, useRef, useState } from "react"

import { connect, examples, onControl, saveReport, setWay as tellWay, startup, type Engine, type Example, type Way } from "@/bridge"
import { Button } from "@/components/ui/button"
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { CanvasView } from "@/features/canvas/CanvasView"
import { Loop } from "@/features/canvas/loop"
import { CornerRadius } from "@/features/corner-radius/CornerRadius"
import { LayersList } from "@/features/layers/LayersList"
import { measure } from "@/features/measure/measure"
import { Meter } from "@/features/meter/Meter"

type Source = Example | { name: string; bytes: Uint8Array }

/** The one refresh loop between the screen and the engine (outside React: it is not UI state). */
const loop = new Loop()
loop.start()

export function App() {
  const [way, setWay] = useState<Way>("A")
  const [engine, setEngine] = useState<Engine | null>(null)
  const [files, setFiles] = useState<Example[]>([])
  const [source, setSource] = useState<Source | null>(null)
  const [page, setPage] = useState({ background: "transparent", accent: "#00875f" })
  const [openMs, setOpenMs] = useState<number | null>(null)
  const [status, setStatus] = useState("Starting…")
  const [selection, setSelection] = useState<string[]>([])
  const [revision, setRevision] = useState("")
  // Counts files opened: a new file's edit counter can equal the last one's.
  const [opens, setOpens] = useState(0)
  const picker = useRef<HTMLInputElement>(null)
  const followed = useRef("")

  // Panels follow the selection and the document's revision.
  useEffect(
    () =>
      loop.listen((t) => {
        const next = `${t.revision}:${t.selection.join(",")}`
        if (next !== followed.current) {
          followed.current = next
          setRevision(next)
          setSelection(t.selection)
        }
        if (t.background) setPage((p) => (p.background === t.background && p.accent === t.accent ? p : { background: t.background, accent: t.accent }))
      }),
    []
  )

  // Agents' requests relayed to way B's engine (way A's are answered in Rust).
  useEffect(() => {
    const stop = onControl(async (r) => {
      const e = loop.engine
      if (!e?.control) throw new Error("way B is not running")
      const out = await e.control(r.method, r.params)
      loop.kick()
      return out
    })
    return () => {
      stop.then((f) => f())
    }
  }, [])

  const open = async (e: Engine, src: Source) => {
    setStatus(`Opening ${src.name}…`)
    // Wall time, the same for both ways: reading the file, opening it and fitting the view.
    const t0 = performance.now()
    const opened = await e.open(src)
    const ms = performance.now() - t0
    loop.push({ t: "reset" })
    loop.kick()
    setPage({ background: opened.background, accent: opened.accent })
    setOpenMs(ms)
    setOpens((n) => n + 1)
    setStatus(`${src.name} (way ${e.way})`)
    return { ...opened, ms }
  }

  const switchTo = async (w: Way, src: Source | null) => {
    try {
      setStatus(`Starting way ${w}…`)
      const e = await connect(w)
      loop.engine = e
      setEngine(e)
      setWay(w)
      await tellWay(w).catch(() => {})
      // The view size goes to the new engine before the file opens.
      const box = document.querySelector<HTMLElement>("[aria-label=Canvas]")?.getBoundingClientRect()
      if (box) await e.tick([{ t: "resize", w: box.width, h: box.height, dpr: window.devicePixelRatio || 1 }])
      if (src) await open(e, src)
      return e
    } catch (err) {
      setStatus(`Way ${w} could not start: ${String(err)}`)
      return null
    }
  }

  const canvasSize = () => {
    const r = document.querySelector<HTMLElement>("[aria-label=Canvas]")?.getBoundingClientRect()
    return r ? [r.width, r.height] : [800, 600]
  }

  const measureOne = async (e: Engine, src: Source) => {
    const opened = await open(e, src)
    const [w, h] = canvasSize()
    setStatus(`Measuring way ${e.way} on ${src.name}…`)
    const r = await measure(e, loop, w, h)
    return { way: e.way, file: src.name, open_ms: Math.round(opened.ms), canvas: [Math.round(w), Math.round(h)], dpr: window.devicePixelRatio, ...r }
  }

  const measureAll = async (list: Example[]) => {
    const results = []
    for (const w of ["A", "B"] as Way[]) {
      // Starting the engine: way B loads and compiles its WebAssembly here.
      const t0 = performance.now()
      const e = await switchTo(w, null)
      const start_ms = Math.round(performance.now() - t0)
      if (!e) {
        results.push({ way: w, error: "could not start" })
        continue
      }
      for (const f of list) results.push({ start_ms, ...(await measureOne(e, f)) })
    }
    const text = JSON.stringify(results, null, 2)
    await saveReport("results.json", text).catch(() => {})
    setStatus("Measured both ways")
    console.log(text)
  }

  // Start with way A and FigCraft's heaviest example; measure both ways if the app was started to.
  useEffect(() => {
    ;(async () => {
      const list = await examples().catch(() => [])
      const start = await startup().catch(() => ({ measure: false, way: "A" as Way, file: null }))
      setFiles(list)
      const want = start.file?.toLowerCase()
      const first = (want && list.find((f) => f.name.toLowerCase().includes(want))) || list[0] || null
      setSource(first)
      await switchTo(start.way, first)
      if (start.measure) await measureAll(list)
    })()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const measureHere = async () => {
    if (!engine || !source) return
    const r = await measureOne(engine, source)
    setStatus(`Way ${r.way}: pan ${r.pan.fps} fps, drag ${r.drag?.drag_ms ?? "–"} ms, open ${r.open_ms} ms`)
    await saveReport(`way-${r.way}.json`, JSON.stringify(r, null, 2)).catch(() => {})
  }

  return (
    <div className="flex h-svh flex-col bg-background text-foreground">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b px-3">
        <span className="mr-2 text-sm font-medium">StudCraft Beta · canvas test</span>
        <Tabs value={way} onValueChange={(v) => switchTo(v as Way, source)}>
          <TabsList>
            <TabsTrigger value="A">A: engine in Rust</TabsTrigger>
            <TabsTrigger value="B">B: engine in WebAssembly</TabsTrigger>
          </TabsList>
        </Tabs>
        <div className="mx-2 h-5 w-px bg-border" />
        {files.map((f) => (
          <Button
            key={f.path}
            size="sm"
            variant={source && "path" in source && source.path === f.path ? "secondary" : "ghost"}
            onClick={() => {
              setSource(f)
              if (engine) open(engine, f)
            }}
          >
            {f.name}
          </Button>
        ))}
        <Button size="sm" variant="ghost" onClick={() => picker.current?.click()}>
          Open file…
        </Button>
        <input
          ref={picker}
          type="file"
          accept=".figcraft,.fig,.svg,.pdf"
          className="hidden"
          onChange={async (e) => {
            const file = e.target.files?.[0]
            if (!file || !engine) return
            const src = { name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) }
            setSource(src)
            await open(engine, src)
          }}
        />
        <div className="ml-auto flex items-center gap-2">
          <span className="max-w-96 truncate text-xs text-muted-foreground">{status}</span>
          <Button size="sm" variant="outline" onClick={measureHere} disabled={!engine || !source}>
            Measure
          </Button>
        </div>
      </header>
      <div className="flex min-h-0 flex-1">
        <aside className="w-60 shrink-0 border-r">
          <LayersList engine={engine} loop={loop} revision={`${opens}:${revision}`} />
        </aside>
        <main className="min-w-0 flex-1">
          <CanvasView loop={loop} background={page.background} accent={page.accent} />
        </main>
        <aside className="flex w-64 shrink-0 flex-col gap-6 border-l p-3">
          <CornerRadius engine={engine} loop={loop} selection={selection} />
          <Meter loop={loop} way={way} openMs={openMs} />
        </aside>
      </div>
    </div>
  )
}

export default App
