// What the design panel's Appearance section shows: studcraft-bridge `design/appearance.rs` (null values: Mixed).

import type { Choice } from "./section-node"

/** The variable a field is bound to. */
export interface Bound {
  name: string
  short: string
}

export interface Pick {
  current: string | null
  label: string
  options: Choice[]
}

export interface Corner {
  key: string
  label: string
  corner: "topLeft" | "topRight" | "bottomLeft" | "bottomRight"
  value: number | null
  bound: Bound | null
}

export interface Radius {
  value: number | null
  bound: Bound | null
  /** The corners button's tip, when it shows. */
  more: string | null
  style: Pick | null
  corners: Corner[]
  /** Every layer's corners are round: the smoothing row shows. */
  round: boolean
  smoothing: number | null
}

export interface Blend {
  value: string
  sep: boolean
}

export interface Appearance {
  visible: boolean
  visibleKeys: string
  visibleBound: Bound | null
  mask: Pick | null
  opacity: number | null
  opacityBound: Bound | null
  radius: Radius | null
  blend: string | null
  blendSet: boolean
  blends: Blend[]
}
