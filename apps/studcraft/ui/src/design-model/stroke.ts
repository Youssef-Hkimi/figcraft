// What the design panel's Stroke section shows: studcraft-bridge `design/stroke.rs` (null values: Mixed).

import type { Paints } from "./paints"

export interface Scatter {
  spacing: number
  scatter: number
  /** Percent. */
  sizeJitter: number
  rotationJitter: number
}

/** The advanced stroke settings (FigCraft's `stroke_settings`). */
export interface Advanced {
  /** Empty: a solid stroke. */
  dashes: number[]
  dashText: string
  dash: [number, number]
  dashCap: string | null
  profile: string | null
  canFlip: boolean
  brush: string | null
  scatter: Scatter | null
  join: "miter" | "bevel" | "round" | null
  miter: number | null
  openPaths: boolean
  startCap: string | null
  endCap: string | null
  /** The menus' choices: [id, label]. */
  caps: [string, string][]
  dashCaps: [string, string][]
  profiles: [string, string][]
  brushes: [string, string][]
}

export interface Settings {
  weight: number | null
  align: "inside" | "center" | "outside" | null
  sided: boolean
  sides: [number, number, number, number] | null
  advanced: Advanced
}

export interface Stroke {
  paints: Paints
  /** Shows once there is a stroke. */
  settings: Settings | null
}
