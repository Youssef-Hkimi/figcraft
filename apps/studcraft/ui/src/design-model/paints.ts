// What the design panel's Fill section and the colour picker show: studcraft-bridge
// `design/paints.rs` and `design/paints/color.rs` (null values: Mixed).

/** A colour as the picker and its fields show it (`ColorView`). */
export interface ColorView {
  /** 8-bit RGBA as `RRGGBBAA`: what the colour is (a swatch of it sends this back). */
  key: string
  /** `RRGGBB`. */
  hex: string
  /** Alpha in percent. */
  alpha: number
  /** CSS for the colour with and without its alpha, and for its pure hue. */
  css: string
  opaque: string
  hue: string
  /** Hue 0–360, saturation and brightness 0–1: where the square's and hue slider's knobs sit. */
  square: [number, number, number]
  rgb: [number, number, number]
  hsl: [number, number, number]
  hsb: [number, number, number]
  lch: [number, number, number]
  oklch: [number, number, number]
  /** The CSS field's text. */
  cssText: string
  outsideSrgb: boolean
}

export type PaintKind = "solid" | "linear" | "radial" | "angular" | "diamond" | "image" | "pattern"

export interface StopView {
  /** 0–1 along the bar. */
  position: number
  color: ColorView
}

export interface ImageView {
  hash: string
  scaleMode: "Fill" | "Fit" | "Crop" | "Tile"
  /** Exposure, contrast, saturation, temperature, tint, highlights, shadows: each −1…1. */
  filters: number[]
}

export interface PatternView {
  source: string
  tile: "grid" | "horizontalHex" | "verticalHex"
  align: "start" | "center" | "end"
  /** Percent. */
  scale: number
  spacing: [number, number]
}

/** A paint as a row's swatch and the picker show it (`PaintView`). */
export interface PaintView {
  kind: PaintKind
  /** The hex of a solid colour, else the kind's name. */
  label: string
  /** The paint's own opacity in percent. */
  opacity: number
  visible: boolean
  blend: string
  /** A CSS background for the swatch (null: an image or pattern, shown by its icon). */
  swatch: string | null
  /** A solid paint's colour (its opacity as the alpha). */
  color: ColorView | null
  stops: StopView[]
  /** A CSS gradient across the stop bar. */
  bar: string | null
  image: ImageView | null
  pattern: PatternView | null
}

export interface Bound {
  key: string
  name: string
  only: boolean
}

export interface PaintRow {
  /** Its index in the engine's list (bottom first). */
  index: number
  paint: PaintView
  bound: Bound | null
  crop: boolean
}

export interface StyleLink {
  id: string
  name: string
}

export interface RangeFill {
  id: string
  start: number
  end: number
  paint: PaintView | null
}

/** A Fill (or Stroke) section's paint list. */
export interface Paints {
  fills: boolean
  /** Top paint first; null: the layers' lists differ (Mixed). */
  rows: PaintRow[] | null
  empty: boolean
  region: boolean
  style: StyleLink | null
  canPaste: boolean
  range: RangeFill | null
}

export interface Swatch {
  key: string
  css: string
  hex: string
}

export interface ContrastView {
  shown: string
  name: string
  why: string
  pass: boolean | null
  aaa: boolean
}

export interface ImageInfo {
  profile: string
  preset: string
  /** Built-in presets: [id, label]. */
  presets: [string, string][]
  saved: string[]
  identity: boolean
  /** Image commands reach this paint (Upload, presets). */
  commands: boolean
}

/** What the colour picker shows (`act("paints", "picker")`). */
export interface Picker {
  paint: PaintView
  /** Number fields' key prefix (`paints.fill.0`). */
  key: string
  /** The paint type and blend mode rows show (paints, not an effect's colour). */
  types: boolean
  /** The blend modes a paint can have, in menu order. */
  blends: string[]
  pageColors: Swatch[]
  recent: Swatch[]
  contrast: ContrastView | null
  image: ImageInfo | null
  /** Layers a pattern can tile: [id, name]. */
  sources: [string, string][]
  sourceName: string | null
}

/** A colour style in the Styles picker. */
export interface StyleRow {
  id: string
  name: string
  paint: PaintView | null
}

/** A colour edit (`ColorEdit`): what isn't sent stays. */
export interface ColorEdit {
  hsb?: [number, number, number]
  alpha?: number
  hex?: string
  css?: string
  color?: string
}

/** An edit the picker makes to a paint (`PaintEdit`). */
export type PaintEdit =
  | { t: "color"; color: ColorEdit; stop?: number }
  | { t: "kind"; kind: Exclude<PaintKind, "image"> }
  | { t: "blend"; blend: string }
  | { t: "moveStop"; stop: number; position: number }
  | { t: "addStop"; position: number }
  | { t: "removeStop"; stop: number }
  | { t: "flip" }
  | { t: "rotate" }
  | { t: "scaleMode"; mode: string }
  | { t: "rotateImage" }
  | { t: "filter"; name: string; value: number }
  | { t: "source"; source: string }
  | { t: "tile"; tile: string }
  | { t: "align"; align: string }

/** While a drag goes on, "live" (one undo step when it ends with "done"); a click is "done". */
export type Phase = "live" | "done"
