// What the design panel's section and top-level frame rows show: studcraft-bridge
// `design/section_node.rs` (null values: Mixed).

export interface Choice {
  value: string
  label: string
}

/** The handoff status, as its dropdown or a frame header's icon shows it. */
export interface DevStatus {
  /** "Ready for dev", "Changed", "Mixed"… */
  label: string
  /** The status every layer has; null: Mixed. */
  current: string | null
  tone: "plain" | "ready" | "changed"
  options: Choice[]
}

export interface Swatch {
  name: string
  /** The tone the canvas draws. */
  shown: string
  /** What a click sets. */
  value: string
  on: boolean
}

export interface SectionNode {
  colors: Swatch[]
  /** Sections only: every one hides its contents. */
  hidden: boolean | null
  status: DevStatus | null
  changed: boolean
  note: string | null
  resize: boolean
  /** Resize to fit's key ("" when it has none). */
  fitKeys: string
}
