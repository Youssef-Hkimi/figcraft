// What the design panel's Variable modes section shows: studcraft-bridge `design/modes.rs`.

export interface Mode {
  id: string
  name: string
}

export interface ModeRow {
  library: string | null
  name: string
  hover: string
  /** The mode's name, "Auto (Light)" or "Mixed". */
  label: string
  auto: string
  isAuto: boolean
  mode: string | null
  modes: Mode[]
  libraryId: string | null
  key: string | null
  local: string | null
}

export interface Modes {
  rows: ModeRow[]
}
