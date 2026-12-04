// The one place the interface talks to FigCraft's engine. Panels call this file, never the engine.
// Two back-ends with the same shape, for the step 1 canvas test:
//   A: the engine runs in the app's Rust side (Tauri commands in src-tauri/src/main.rs)
//   B: the engine runs inside the interface as WebAssembly (apps/studcraft/engine-wasm)
// Both wrap the same Rust type, `studcraft_bridge::Bridge`, so they behave the same.

import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"

export type Way = "A" | "B"

export interface Keys {
  shift: boolean
  alt: boolean
  ctrl: boolean
  meta: boolean
}

export type PointerKind = "down" | "move" | "up" | "hover" | "double" | "leave"

/** One input event, sent in order with the next tick. */
export type Input =
  | { t: "resize"; w: number; h: number; dpr: number }
  | { t: "pan"; dx: number; dy: number }
  | { t: "zoom"; f: number; x: number; y: number }
  | { t: "pointer"; kind: PointerKind; x: number; y: number; keys: Keys }
  | { t: "key"; key: string; keys: Keys }
  | { t: "reset" }

type Quad = [[number, number], [number, number], [number, number], [number, number]]

/** What to draw on top of the picture, in CSS pixels from the canvas's top-left. */
export interface Overlay {
  selection: Quad | null
  resizable: boolean
  /** Corner handles to draw: 4, 2 on a line, 0 when locked or too small on screen. */
  handles: number
  /** The size label's text, in FigCraft's wording ("120 × 48", "Hug × 48"). */
  size_text: string | null
  size: [number, number] | null
  hover: Quad | null
  /** Draw the selection's and the hover's outlines in the component purple. */
  selection_component: boolean
  hover_component: boolean
  marquee: [number, number, number, number] | null
  guides: [number, number, number, number][]
  cursor: unknown
  labels: FrameLabel[]
}

/** A top-level frame's or section's name label: text from `corner` along `angle` (radians). */
export interface FrameLabel {
  id: string
  name: string
  kind: "frame" | "section" | "component"
  corner: [number, number]
  angle: number
  /** The frame edge's length: a longer name is cut to it. */
  len: number
  selected: boolean
  hovered: boolean
  /** The hand-off status badge after the name. */
  status: "ready" | "changed" | "completed" | null
}

/** The picture's changed parts: shift the held image by `shift`, then draw `areas` from `rgba`. */
export interface Frame {
  origin: [number, number]
  scale: number
  width: number
  height: number
  offset: [number, number]
  whole: boolean
  shift: [number, number]
  areas: [number, number, number, number][]
  ms: number
  rgba: Uint8ClampedArray<ArrayBuffer>
}

export interface Tick {
  frame: Frame | null
  overlay: Overlay
  zoom: number
  revision: number
  /** The page's colour and the overlay green for it. */
  background: string
  accent: string
  selection: string[]
  ran: string[]
  errors: string[]
  /** Time spent in the engine for this tick, ms. */
  ms: number
}

export interface Layer {
  id: string
  name: string
  kind: string
  depth: number
  selected: boolean
  visible: boolean
  locked: boolean
}

export interface Opened {
  ms: number
  /** The page's colour, behind the picture. */
  background: string
  /** The green for overlays on this page (FigCraft picks the one that contrasts more). */
  accent: string
  result: unknown
}

export interface Example {
  name: string
  path: string
}

export interface Engine {
  readonly way: Way
  /** Open a file; way A reads it from disk itself, way B gets its bytes. */
  open(file: Example | { name: string; bytes: Uint8Array }): Promise<Opened>
  tick(inputs: Input[]): Promise<Tick>
  layers(depth: number): Promise<Layer[]>
  run(id: string, params: Record<string, unknown>): Promise<unknown>
  /** A control-channel method relayed from an agent (way B only: way A answers in Rust). */
  control?(method: string, params: unknown): Promise<unknown>
}

/** Example files the Rust side found (FigCraft's examples and StudCraft's shop). */
export function examples(): Promise<Example[]> {
  return invoke<Example[]>("examples")
}

export function ping(): Promise<string> {
  return invoke<string>("ping")
}

/** How the app was started: to measure both ways by itself, and on which way and file. */
export interface Startup {
  measure: boolean
  way: Way
  file: string | null
}

export function startup(): Promise<Startup> {
  return invoke<Startup>("startup")
}

/** Save a measurement result (only when the app was started to measure). */
export function saveReport(name: string, text: string): Promise<void> {
  return invoke("save_report", { name, text })
}

/** Tell the Rust side which way shows, so agents' requests reach the engine that is on screen. */
export function setWay(way: Way): Promise<void> {
  return invoke("set_way", { way })
}

/** An agent's request relayed by the app's control channel (way B answers it here). */
export interface ControlRequest {
  id: number
  method: string
  params: unknown
}

/** Answer relayed requests with `answer`; returns the function that stops listening. */
export async function onControl(answer: (r: ControlRequest) => Promise<unknown>): Promise<() => void> {
  return listen<ControlRequest>("control", async (e) => {
    const r = e.payload
    try {
      const result = await answer(r)
      await invoke("control_reply", { id: r.id, ok: true, result: result ?? null })
    } catch (err) {
      await invoke("control_reply", { id: r.id, ok: false, result: String(err instanceof Error ? err.message : err) })
    }
  })
}

/** A packed tick: 4 bytes JSON length (little-endian), the JSON, then the pixels. */
function unpack(buf: ArrayBuffer): Tick {
  const n = new DataView(buf).getUint32(0, true)
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, n))) as Omit<Tick, "frame"> & {
    frame: Omit<Frame, "rgba"> | null
  }
  const frame = head.frame ? { ...head.frame, rgba: new Uint8ClampedArray(buf, 4 + n) } : null
  return { ...head, frame }
}

function bytesOf(data: ArrayBuffer | Uint8Array | number[]): ArrayBuffer {
  if (data instanceof ArrayBuffer) return data
  const u8 = data instanceof Uint8Array ? data : new Uint8Array(data)
  return u8.buffer.slice(u8.byteOffset, u8.byteOffset + u8.byteLength) as ArrayBuffer
}

async function readFile(path: string): Promise<Uint8Array> {
  return new Uint8Array(bytesOf(await invoke<ArrayBuffer>("read_file", { path })))
}

/** Way A: the engine in the Rust side; pixels come back as raw bytes (no JSON). */
function wayA(): Engine {
  return {
    way: "A",
    open: async (file) =>
      "path" in file
        ? invoke<Opened>("a_open_path", { path: file.path })
        : invoke<Opened>("a_open_bytes", { name: file.name, bytes: Array.from(file.bytes) }),
    tick: async (inputs) => unpack(bytesOf(await invoke<ArrayBuffer>("a_tick", { inputs: JSON.stringify(inputs) }))),
    layers: (depth) => invoke<Layer[]>("a_layers", { depth }),
    run: (id, params) => invoke("a_run", { id, params }),
  }
}

/** The WebAssembly module's exports (engine-wasm, built by wasm-bindgen --target web). */
interface WasmBridge {
  open_bytes(name: string, bytes: Uint8Array): string
  tick(inputs: string): Uint8Array
  layers(depth: number): string
  run(id: string, params: string): string
  control(method: string, params: string): string
  add_installed_fonts(list: string): string
  wanted_fonts(): Uint32Array
  load_font(id: number, bytes: Uint8Array): boolean
  free(): void
}
interface WasmModule {
  default: (input?: { module_or_path: string }) => Promise<unknown>
  WasmBridge: new () => WasmBridge
}

/** Way B: the engine inside the interface as WebAssembly; nothing crosses to Rust per frame. */
async function wayB(): Promise<Engine> {
  // The engine's loader is a build output in public/ (not source), so it is fetched and imported
  // as-is: the dev server won't transform files from public/.
  const res = await fetch("/engine/studcraft_engine_wasm.js")
  if (!res.ok) throw new Error("way B's engine is not built (run `npm run wasm` in apps/studcraft)")
  const url = URL.createObjectURL(new Blob([await res.text()], { type: "text/javascript" }))
  const mod = (await import(/* @vite-ignore */ url)) as WasmModule
  URL.revokeObjectURL(url)
  await mod.default({ module_or_path: new URL("/engine/studcraft_engine_wasm_bg.wasm", location.href).href })
  const b = new mod.WasmBridge()
  const parse = (text: string): unknown => {
    const v = JSON.parse(text) as { ok?: unknown; error?: string }
    if (v.error) throw new Error(v.error)
    return v.ok
  }
  // Fonts installed on this computer: their names from the Rust side (in the background), then a
  // font's file once text uses it. Text drawn before falls back and redraws when it arrives.
  void invoke<unknown[]>("installed_fonts")
    .then((list) => parse(b.add_installed_fonts(JSON.stringify(list))))
    .catch((e: unknown) => console.warn("installed fonts unavailable", e))
  const loadWantedFonts = () => {
    for (const id of b.wanted_fonts()) {
      invoke<ArrayBuffer>("font_file", { id })
        .then((buf) => new Uint8Array(bytesOf(buf)))
        .catch(() => new Uint8Array())
        .then((bytes) => b.load_font(id, bytes))
        .catch((e: unknown) => console.warn("font not loaded", e))
    }
  }
  return {
    way: "B",
    open: async (file) => {
      const t0 = performance.now()
      const bytes = "path" in file ? await readFile(file.path) : file.bytes
      // The file name tells the engine the format.
      const name = "path" in file ? (file.path.split(/[\\/]/).pop() ?? file.name) : file.name
      const opened = parse(b.open_bytes(name, bytes)) as Opened
      return { ...opened, ms: performance.now() - t0 }
    },
    tick: async (inputs) => {
      const out = b.tick(JSON.stringify(inputs))
      loadWantedFonts()
      return unpack(bytesOf(out))
    },
    layers: async (depth) => parse(b.layers(depth)) as Layer[],
    run: async (id, params) => parse(b.run(id, JSON.stringify(params))),
    control: async (method, params) => parse(b.control(method, JSON.stringify(params ?? {}))),
  }
}

export async function connect(way: Way): Promise<Engine> {
  return way === "A" ? wayA() : wayB()
}
