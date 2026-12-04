// What the design panel's header shows: studcraft-bridge `design/header.rs` (null values: Mixed).

import type { DevStatus } from "./section-node"

/** A command a button or menu row runs, with its label and key ("" when it has none). */
export interface Command {
  id: string
  label: string
  keys: string
}

/** A frame size preset. */
export interface Preset {
  category: string
  name: string
  width: number
  height: number
  /** "402×874". */
  size: string
  /** A Roblox device's id: the preset makes that device's screen. */
  device: string | null
}

/** A row of the boolean menu: `on` null when no layer uses an operation (no row is checked). */
export interface BoolRow {
  op: string
  on: boolean | null
  command: Command
}

export interface Header {
  /** "Frame", "Rectangles", "Mixed", or a lone component's name. */
  label: string
  /** A lone component or component set: "component" | "componentSet". */
  icon: string | null
  /** Its type, for the name's hover. */
  kind: string | null
  /** The label is cut short at this width; null: a fixed 120 wide box. */
  maxWidth: number | null
  /** The label opens the type menu: "frame" (with the presets) or "group". */
  menu: "frame" | "group" | null
  presets: Preset[]
  /** A single frame: Swap orientation and Fit to contents. */
  frame: boolean
  fit: Command
  status: DevStatus | null
  create: Command
  /** Several layers: the component button's menu. */
  createMenu: Command[]
  mask: Command
  boolOp: string
  bools: BoolRow[]
  flatten: Command
  combine: Command | null
  /** Component panel parts StudCraft has no editor for yet. */
  notYet: string[]
}

/** The Frame tool's panel (`act("header", "frameTool")`). */
export interface FrameTool {
  canFrame: boolean
  presets: Preset[]
}
