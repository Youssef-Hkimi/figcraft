// What the design panel's Export section shows: studcraft-bridge `design/export.rs`.

/** One format in the format menu. */
export interface ExportFormatItem {
  /** What `export.update` takes ("png", "xml"). */
  ext: string
  /** What the menu shows ("PNG", "XML"). */
  label: string
  /** What the label doesn't say ("Android Vector Drawable"). */
  tip: string | null
}

/** An advanced option: `export.update` takes `{[key]: !on}`. */
export interface ExportToggle {
  key: string
  label: string
  on: boolean
}

/** A PDF setting's print settings. */
export interface ExportPrint {
  /** "3 mm bleed, crop marks, CMYK" (or "RGB, no bleed"). */
  summary: string
  /** The bleed as its field shows it ("3 mm"). */
  bleed: string
  cropMarks: boolean
  bleedMarks: boolean
  cmyk: boolean
  /** Bleed marks are on without a bleed. */
  needsBleed: boolean
}

/** One export setting. */
export interface ExportRow {
  /** "2x", "512w"; null for SVG, PDF and XML (vector: no size). */
  size: string | null
  suffix: string
  /** The format's key ("png"). */
  format: string
  /** "1: 2x PNG": the preview's setting menu. */
  short: string
  options: ExportToggle[]
  /** XML: the compatibility mode's key. */
  compat: string | null
  /** PNG, JPG and WebP: the colour profile's key. */
  profile: string | null
  print: ExportPrint | null
}

export interface Export {
  /** The settings every selected layer has (empty when they differ: `mixed`). */
  rows: ExportRow[]
  mixed: boolean
  /** The layer the preview shows; null: nothing to export (no preview, no button). */
  preview: string | null
  /** "Export Frame 1", "Export 3 layers". */
  button: string | null
  sizes: string[]
  formats: ExportFormatItem[]
  /** `[key, label]`. */
  profiles: [string, string][]
  compat: [string, string][]
}
