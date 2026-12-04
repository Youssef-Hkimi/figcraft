// What the design panel's Typography section shows: studcraft-bridge `design/typography.rs` (null values: Mixed),
// and what its lookups (`act("typography", …)`) answer.

export type TextAutoResize = "widthAndHeight" | "height" | "none" | "truncate"
export type TextAlignH = "left" | "center" | "right" | "justified"
export type TextAlignV = "top" | "middle" | "bottom"
export type TextDecoration = "none" | "underline" | "strikethrough"
export type DecorationStyle = "solid" | "dotted" | "wavy"
export type TextCase = "original" | "upper" | "lower" | "title" | "smallCaps"
export type ListStyle = "none" | "bulleted" | "numbered"
export type LeadingTrim = "none" | "capHeight"
export type WrapStyle = "auto" | "balance" | "pretty"
export type TextDirection = "auto" | "ltr" | "rtl"
export type TextPosition = "none" | "superscript" | "subscript"

export interface Typography {
  /** The text layers of the selection: what the section edits. */
  ids: string[]
  /** The variable the text itself is bound to (a row with its chip shows). */
  textVariable: string | null
  /** The text style chip: the chars link to one style, or to different ones (mixed). */
  textStyle: StyleChip | null
  /** The font rows; null while a text style stands for them. */
  font: FontRows | null
  paragraph: Paragraph
  settings: TypeSettings
  /** Text on a path (every text layer is on one). */
  path: PathRow | null
  /** One text and one path selected: the selection, for "Put text on path". */
  putOnPath: string[] | null
}

export interface StyleChip {
  name: string
  mixed: boolean
  style: string | null
  changes: number
}

export interface FontRows {
  family: string | null
  style: string | null
  size: number | null
  /** "Auto", "24" or "150%". */
  lineHeight: string | null
  lineHeightValue: number | null
  /** "1.5" or "2%". */
  letterSpacing: string | null
  letterSpacingValue: number | null
  bound: {
    fontFamily: string | null
    fontStyle: string | null
    fontSize: string | null
    lineHeight: string | null
    letterSpacing: string | null
  }
}

export interface Paragraph {
  spacing: number | null
  resize: TextAutoResize | null
  alignH: TextAlignH | null
  alignV: TextAlignV | null
}

export interface PathRow {
  /** 0..1 along the path. */
  start: number | null
  flip: boolean
}

export interface TypeSettings {
  decoration: TextDecoration | null
  look: DecorationLook | null
  case: TextCase | null
  list: ListStyle | null
  listSpacing: number | null
  indent: number | null
  indentOff: boolean
  hangingPunctuation: boolean
  hangingList: boolean
  keepWords: boolean
  trim: LeadingTrim | null
  wrap: WrapStyle | null
  directionShown: boolean
  direction: TextDirection | null
  truncating: boolean | null
  /** 0: no limit ("Auto"). */
  maxLines: number | null
  position: TextPosition | null
  features: { tag: string; label: string; on: boolean | null }[]
}

export interface DecorationLook {
  style: DecorationStyle | null
  thickness: DecorationLength
  /** Underlines only. */
  offset: DecorationLength | null
  /** Underlines only. */
  skipInk: boolean | null
  /** "#RRGGBB", "" for Auto; null: Mixed. */
  color: string | null
}

export interface DecorationLength {
  px: number | null
  percent: number | null
  auto: boolean
  mixed: boolean
}

/** A row of the font picker (`act("typography", "fonts")`). */
export type PickRow = { kind: "header"; label: string } | { kind: "family"; family: string; source: string | null }

/** A family's name drawn in its own font (`act("typography", "previews")`): a white PNG. */
export interface FontPreview {
  src: string
  width: number
  height: number
}

/** Type settings ▸ Details and Variable (`act("typography", "face")`). */
export interface FaceInfo {
  name: string
  /** null: mixed fonts, every feature offered. */
  features: string[] | null
  variable: VariableFace | null
}

export interface VariableFace {
  family: string
  /** null: Mixed. */
  instance: string | null
  instances: string[]
  axes: AxisRow[]
  custom: boolean
}

export interface AxisRow {
  tag: string
  name: string
  min: number
  max: number
  default: number
  step: number
  value: number | null
  tip: string
}
