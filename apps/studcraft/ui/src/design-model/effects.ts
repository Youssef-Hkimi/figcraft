// What the design panel's Effects section shows: studcraft-bridge `design/effects.rs` (null values: Mixed).

import type { PaintView } from "./paints"

/** A variable bound to an effect's field: its binding key (`effects/<i>/<field>`) and name. */
export interface EffectBound {
  key: string
  name: string
}

/** A number field of an effect (its key is `effects.<i>.<field>`). */
export interface EffectField {
  key: string
  /** The label before the number ("X", "Blur"). */
  lead: string
  value: number
  suffix: string
  percent: boolean
  step: number
  bound: EffectBound | null
}

/** One row of an effect's settings, in FigCraft's order. */
export type EffectSetting =
  | { t: "fields"; fields: EffectField[]; wide: boolean }
  | { t: "color"; secondary: boolean; paint: PaintView; bound: EffectBound | null }
  | { t: "menu"; key: string; label: string; value: string; options: string[] }
  | { t: "check"; key: string; label: string; on: boolean }

export interface EffectRow {
  /** Its index in the engine's list (bottom first). */
  index: number
  /** Its type ("dropShadow") and label ("Drop shadow"). */
  kind: string
  label: string
  visible: boolean
  settings: EffectSetting[]
}

export interface Effects {
  /** No effects, or Mixed: the title shows dim and a click on the header adds one. */
  empty: boolean
  /** Top effect first; null: the layers' lists differ (no rows show). */
  rows: EffectRow[] | null
  /** The effect style every layer links to. */
  style: { id: string; name: string } | null
  canPaste: boolean
  /** The type menu: [type, label]. */
  types: [string, string][]
}
