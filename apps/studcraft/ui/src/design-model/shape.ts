// What the design panel's arc and points section shows: studcraft-bridge `design/shape.rs` (null values: Mixed).

import type { Bound } from "./appearance"

export interface Arc {
  start: number | null
  sweep: number | null
  ratio: number | null
  startBound: Bound | null
  sweepBound: Bound | null
  ratioBound: Bound | null
}

export interface ShapePoints {
  title: string
  count: number | null
  stars: boolean
  ratio: number | null
}

export interface Shape {
  arc: Arc | null
  points: ShapePoints | null
}
