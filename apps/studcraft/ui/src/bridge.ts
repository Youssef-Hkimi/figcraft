// The one place the interface talks to FigCraft's engine. Panels call this file, never the engine.
// The engine runs in the app's Rust side (Tauri commands in src-tauri/src/main.rs, wrapping
// `studcraft_bridge::Bridge`); each screen refresh brings back only the changed parts of the picture.

import { invoke } from "@tauri-apps/api/core"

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
  /** Open an example (read from disk by the Rust side) or a picked file's bytes. */
  open(file: Example | { name: string; bytes: Uint8Array }): Promise<Opened>
  tick(inputs: Input[]): Promise<Tick>
  layers(depth: number): Promise<Layer[]>
  run(id: string, params: Record<string, unknown>): Promise<unknown>
}

/** Example files the Rust side found (FigCraft's examples and StudCraft's shop). */
export function examples(): Promise<Example[]> {
  return invoke<Example[]>("examples")
}

export function ping(): Promise<string> {
  return invoke<string>("ping")
}

/** How the app was started: to measure by itself, and on which file. */
export interface Startup {
  measure: boolean
  file: string | null
}

export function startup(): Promise<Startup> {
  return invoke<Startup>("startup")
}

/** Save a measurement result (only when the app was started to measure). */
export function saveReport(name: string, text: string): Promise<void> {
  return invoke("save_report", { name, text })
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

/** The engine; pixels come back as raw bytes (no JSON). */
export function connect(): Engine {
  return {
    open: async (file) =>
      "path" in file
        ? invoke<Opened>("open_path", { path: file.path })
        : invoke<Opened>("open_bytes", { name: file.name, bytes: Array.from(file.bytes) }),
    tick: async (inputs) => unpack(bytesOf(await invoke<ArrayBuffer>("tick", { inputs: JSON.stringify(inputs) }))),
    layers: (depth) => invoke<Layer[]>("layers", { depth }),
    run: (id, params) => invoke("run", { id, params }),
  }
}
