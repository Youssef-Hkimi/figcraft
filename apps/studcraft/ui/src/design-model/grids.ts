// What the design panel's Layout grid section shows: studcraft-bridge `design/grids.rs` (null values: Mixed).

export type GridKind = "grid" | "columns" | "rows"
export type GridAlign = "stretch" | "min" | "center" | "max"

export interface Grids {
  /** No grid, or the layers' lists differ: the title dims. */
  empty: boolean
  /** The grid style every layer links to (its name). */
  style: string | null
  /** The common list in the document's order (shown last first; null: the lists differ). */
  list: Grid[] | null
}

export interface Grid {
  /** "Grid (10)", "5 columns", "Auto rows". */
  label: string
  kind: GridKind
  visible: boolean
  align: GridAlign
  /** null: Auto (as many fixed-size bands as fit). */
  count: number | null
  size: number
  gutter: number
  offset: number
  /** RRGGBB. */
  hex: string
  /** Percent. */
  alpha: number
}
