// What the design panel's Selection colours section shows: studcraft-bridge `design/selection_colors.rs`.

import type { PaintView } from "./paints"

/** One colour of the selection. */
export interface SelectionColorRow {
  /** The paint slots that use it, written out: every edit sends it back. */
  slots: string
  paint: PaintView
  /** The linked style's or variable's name, or "Gradient": shown in place of the hex. */
  name: string | null
  /** The Detach button's tip when the row is linked to a style or variable. */
  detach: string | null
}

export interface SelectionColors {
  rows: SelectionColorRow[]
}
