// What the design panel's Layout section shows: studcraft-bridge `design/layout.rs` (null values: Mixed).

export type Sizing = "fixed" | "hug" | "fill"
export type LayoutMode = "horizontal" | "vertical" | "grid"
export type MainAlign = "min" | "center" | "max" | "spaceBetween" | "spaceAround" | "spaceEvenly"
export type CellAlign = "auto" | "min" | "center" | "max"

export interface Layout {
  /** "Auto layout" when the selection shares one, else "Layout". */
  title: string
  /** The header's + (add auto layout) or − (remove it), with its tooltip; null: none. */
  button: { add: boolean; tip: string } | null
  /** Why the direction, track and layout settings rows are greyed (an instance). */
  instanceWhy: string | null
  /** Why the proportion lock and a grid child's cell are greyed (layers inside an instance). */
  nestedWhy: string | null
  auto: Auto | null
  dimensions: Dimensions
  spacing: Spacing | null
  cell: Cell | null
  /** Clip content (frames only; null: the row doesn't show). */
  clip: boolean | null
}

export interface Dimensions {
  width: number | null
  height: number | null
  locked: boolean
  lockWhy: string | null
  /** Horizontal then vertical (null: the sizing row doesn't show). */
  sizing: [SizingAxis, SizingAxis] | null
}

export interface SizingAxis {
  sizing: Sizing | null
  /** A layer has a min or max: tick marks on the icon. */
  limited: boolean
  /** The menu offers Hug contents and Fill container. */
  hug: boolean
  fill: boolean
  addMin: boolean
  addMax: boolean
  remove: boolean
  /** What an added limit starts at. */
  current: number
  /** The min and max row (null: it doesn't show). */
  limits: { hasMin: boolean; min: number | null; hasMax: boolean; max: number | null } | null
}

export interface Auto {
  mode: LayoutMode
  wrap: boolean
  /** The alignment picker's cells, row by row: which light. */
  cells: boolean[]
  /** Lit cells draw as upright bars, else lying ones. */
  horizontal: boolean
  /** null: Auto (an auto gap). */
  gap: number | null
  mainAlign: MainAlign
  columnGap: number
  rowGap: number
  /** Top, right, bottom, left. */
  padding: [number, number, number, number]
  paddingH: number | null
  paddingV: number | null
  wrapGap: { vertical: boolean; value: number | null; spread: boolean } | null
  gridColumns: number
  gridRows: number
  tracks: { columns: Track[]; rows: Track[] } | null
  strokesIncluded: boolean
  reverseZ: boolean
  /** Align text baselines (horizontal flows only). */
  baseline: boolean | null
}

export interface Track {
  sizing: Sizing
  /** Fractions for Fill tracks (`fr`), else pixels. */
  value: number
  fr: boolean
}

export interface Spacing {
  horizontal: { value: number | null } | null
  vertical: { value: number | null } | null
}

export interface Cell {
  /** One layer: its column and row (from 1), pinned or automatic. */
  at: { column: number; row: number; anchored: boolean } | null
  columnSpan: number | null
  rowSpan: number | null
  alignH: CellAlign | null
  alignV: CellAlign | null
}
