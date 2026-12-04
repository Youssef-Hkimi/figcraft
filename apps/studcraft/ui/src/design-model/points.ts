// What the design panel's vector points' fields show: studcraft-bridge `design/points.rs` (null values: Mixed).

/** The Variable width tool's selected width point (fields keyed `points.<field>.<index>`). */
export interface WidthPoint {
  index: number
  /** Where it is along the path, in percent. */
  t: number
  width: number
  left: number
  right: number
}

export interface Points {
  /** "Point", "Points" or "Width point". */
  title: string
  /** The Variable width tool is on: `width` shows in place of the points' fields. */
  widthTool: boolean
  width: WidthPoint | null
  /** Points selected in every edited layer: alignment from one, distribute from three. */
  count: number
  /** No point of the edited layer is selected: a note shows instead of the fields. */
  empty: boolean
  x: number | null
  y: number | null
  /** The selected points' box (from two points). */
  size: { width: number; height: number } | null
  radius: number | null
  /** "none", "angle", "angleAndLength". */
  mirroring: string | null
  /** A key from `caps` / `joins` ("layer": the layer's own). */
  cap: string | null
  join: string | null
  mirrorings: [string, string][]
  caps: [string, string][]
  joins: [string, string][]
}
