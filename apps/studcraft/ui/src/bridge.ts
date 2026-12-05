// The one place the interface talks to FigCraft's engine. Panels call this file, never the engine.
// The engine runs in the app's Rust side (Tauri commands in src-tauri/src/main.rs, wrapping
// `studcraft_bridge::Bridge`); each screen refresh brings back only the changed parts of the picture,
// the active file's state and the engine's requests for dialogs.

import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"

import type { Page } from "./design-model/page"
import type { Header } from "./design-model/header"
import type { SectionNode } from "./design-model/section-node"
import type { Scale } from "./design-model/scale"
import type { Points } from "./design-model/points"
import type { Layout } from "./design-model/layout"
import type { Shape } from "./design-model/shape"
import type { Appearance } from "./design-model/appearance"
import type { Modes } from "./design-model/modes"
import type { Typography } from "./design-model/typography"
import type { Paints } from "./design-model/paints"
import type { Stroke } from "./design-model/stroke"
import type { Effects } from "./design-model/effects"
import type { SelectionColors } from "./design-model/selection-colors"
import type { Grids } from "./design-model/grids"
import type { Export } from "./design-model/export"

export interface Keys {
  shift: boolean
  alt: boolean
  ctrl: boolean
  meta: boolean
}

export type PointerKind = "down" | "move" | "up" | "hover" | "double" | "triple" | "leave"

/** One input event, sent in order with the next tick. */
export type Input =
  | { t: "resize"; w: number; h: number; dpr: number }
  | { t: "pan"; dx: number; dy: number }
  | { t: "zoom"; f: number; x: number; y: number }
  | { t: "pointer"; kind: PointerKind; x: number; y: number; keys: Keys }
  /** `code`: where the key is (the browser's `Digit8`): a digit key's symbol counts as the digit. */
  | { t: "key"; key: string; code?: string; keys: Keys; repeat?: boolean }
  /** The modifier keys changed with the pointer still (Shift, Alt count at once). */
  | { t: "mods"; keys: Keys }
  /** The frame name labels as drawn: a press on one is on its frame. */
  | { t: "labels"; boxes: LabelBox[] }
  | { t: "reset" }
  /** A tool picked on the toolbar; from a group's flyout, the group remembers it. */
  | { t: "tool"; tool: string; group?: string }
  /** The toolbar's mode switcher. */
  | { t: "mode"; mode: "draw" | "design" }
  /** Fit the content in the view, after the inputs before it. */
  | { t: "fit" }
  /** Text typed into the text being edited. */
  | { t: "text"; text: string }
  /** The IME's composition so far, and its cursor in it (characters). */
  | { t: "preedit"; text: string; cursor: number | null }
  /** The IME's composition committed. */
  | { t: "commit"; text: string }
  /** StudCraft's View mode on or off. */
  | { t: "view"; on: boolean }
  /** Roblox mode's device tab. */
  | { t: "device"; id: DeviceId }

export type Pt = [number, number]
export type Quad = [Pt, Pt, Pt, Pt]

/** A frame name label's corners as drawn. */
export interface LabelBox {
  id: string
  q: Quad
}

/** A layer's outline (SVG path data), purple in a component. */
export interface Outline {
  d: string
  component: boolean
}

/** A line; `dashed`: dashed; both ends the same: a point marker; `label`: a distance to show. */
export interface Line {
  a: Pt
  b: Pt
  dashed?: boolean
  label?: string
}

/** A round handle: white ringed with the outline colour (`ring` wide), or `solid`: the colour
 * ringed in white; `centre`: a dot of the colour inside. */
export interface Dot {
  at: Pt
  r: number
  ring: number
  solid?: boolean
  centre?: boolean
}

/** One of the two paints the tools' previews use: white, or the overlay's accent green. */
export type Tone = "white" | "accent"

/** A round marker of the tools' previews: radius `r`, filled with `fill` (null: a ring only),
 * ringed `ring` wide in `edge`; `fill_alpha` and `edge_alpha` fade them (1 when left out). */
export interface Knot {
  at: Pt
  r: number
  ring: number
  fill: Tone | null
  edge: Tone
  fill_alpha?: number
  edge_alpha?: number
}

/** A Bezier handle: a 1 px accent line from its point to its end's knot. */
export interface BezHandle {
  from: Pt
  end: Knot
}

/** Polygons hatched (45° lines) and outlined; `danger`: in the danger colour, else the accent. */
export interface Hatch {
  lines: [Pt, Pt][]
  polys: Pt[][]
  danger: boolean
}

/** One layer in vector edit mode, drawn in this order. */
export interface VectorLayer {
  face: Hatch | null
  /** The selected and hovered regions' hatch lines. */
  regions: [Pt, Pt][]
  /** Cubic segments (start, two controls, end) and their stroke width. */
  segments: { c: [Pt, Pt, Pt, Pt]; w: number }[]
  handles: BezHandle[]
  knots: Knot[]
  /** The dashed band. */
  rubber: [Pt, Pt] | null
}

/** A width point: the bar across the stroke (accent at `alpha`), its handles and its point. */
export interface WidthMark {
  bar: [Pt, Pt]
  alpha: number
  knots: Knot[]
}

/** The Pen's path in progress: handles, anchors and the segment a click would make (a cubic). */
export interface PenPreview {
  handles: BezHandle[]
  anchors: Knot[]
  rubber: [Pt, Pt, Pt, Pt] | null
}

/** What to draw on top of the picture, in CSS pixels from the canvas's top-left. The rules for
 * what shows (FigCraft's canvas overlay) are the bridge's; this only draws. */
export interface Overlay {
  hover: Outline | null
  /** Each selected layer's outline. */
  outlines: string[]
  /** The selection is in a component: purple instead of the accent. */
  component: boolean
  operands: Outline[]
  /** The transform box (tl, tr, br, bl); drawn as a line when several layers are selected. */
  selection: Quad | null
  boxed: boolean
  /** How many of the box's corners get a square handle. */
  handles: number
  /** The size label's text, in FigCraft's wording ("120 × 48", "Hug × 48"). */
  size_text: string | null
  edges: [Pt, Pt][]
  dots: Dot[]
  /** The rotation origin while it shows. */
  origin: Pt | null
  /** A dragged handle's value: top-left at `at` (`centred`: top centre). */
  readout: { at: Pt; text: string; centred?: boolean } | null
  constraints: Line[]
  drop_target: Outline | null
  insert_line: [Pt, Pt] | null
  drop_cell: [number, number, number, number] | null
  /** Measuring (Alt): the box measured to. */
  measure_box: [number, number, number, number] | null
  /** Smart guides and measurements. */
  guides: Line[]
  marquee: [number, number, number, number] | null
  cursor: unknown
  labels: FrameLabel[]
  /** The connector tool's attach points. */
  attach: Knot[]
  /** Vector edit mode: the other edited layers, then the active one. */
  vector: VectorLayer[]
  /** Variable width tool: the width points. */
  width: WidthMark[]
  /** Shape builder: every region's edges, and the hovered or collected regions hatched. */
  builder: { edges: Pt[][]; hatch: Hatch[] } | null
  pen: PenPreview | null
  /** Pencil: the stroke being drawn, in its own colour (the document's) and width. */
  ink: { points: Pt[]; color: string; width: number } | null
  /** A straight 1.5 px band (a connector end being dragged). */
  band: [Pt, Pt] | null
  /** The placement crosshair. */
  crosshair: Pt | null
  /** The eraser brush. */
  brush: { at: Pt; r: number } | null
  /** The lasso (closed back to its start). */
  lasso: Pt[]
  /** The text being typed in. */
  text: TextOverlay | null
}

/** The text being typed in, as FigCraft draws it instead of the selection's box. */
export interface TextOverlay {
  /** The layer's box (1 px in the accent). */
  outline: Quad | null
  /** The selected characters, one quad per line (the accent at 30%). */
  selection: Quad[]
  /** The caret's top and bottom. */
  caret: [Pt, Pt]
  /** The colour the next character gets (else black or white against what's behind). */
  caret_color: string
  /** Characters are selected: the caret doesn't blink. */
  steady: boolean
  /** An IME composition's underline, one segment per line. */
  underline: [Pt, Pt][]
  /** The layer's name. */
  name: string
}

/** A top-level frame's or section's name label: text from `corner` along `angle` (radians). */
export interface FrameLabel {
  id: string
  name: string
  kind: "frame" | "section" | "component"
  corner: [number, number]
  angle: number
  /** The frame edge's length: a longer name is cut to it. */
  len: number
  selected: boolean
  hovered: boolean
  /** The hand-off status badge after the name. */
  status: "ready" | "changed" | "completed" | null
}

/** The picture's changed parts: shift the held image by `shift`, then draw `areas` from `rgba`. */
export interface Frame {
  origin: [number, number]
  scale: number
  /** Image pixels per logical pixel: the screen's ratio, or less for a draft drawn while zooming
   * (stretched to the canvas's size until the sharp frame comes). */
  density: number
  width: number
  height: number
  offset: [number, number]
  whole: boolean
  shift: [number, number]
  areas: [number, number, number, number][]
  ms: number
  rgba: Uint8ClampedArray<ArrayBuffer>
}

/** The active file (FigCraft's document). */
export interface FileState {
  uid: number
  name: string
  /** Unsaved changes. */
  unsaved: boolean
  /** Saved to disk before: Save writes there without asking. */
  saved: boolean
  /** Its place among the open files, and how many are open. */
  index: number
  count: number
  /** The page shown (its id). */
  page: string
}

/** The engine asks the interface for something: `dialog.saveAs`, `dialog.unsaved {index}`,
 * `dialog.open`, `layers.rename {ids}`… (FigCraft's app answers the same requests). */
export interface UiRequest {
  kind: string
  data: Record<string, unknown>
}

export interface Tick {
  frame: Frame | null
  overlay: Overlay
  zoom: number
  revision: number
  /** The page's colour and the overlay green for it. */
  background: string
  accent: string
  selection: string[]
  file: FileState | null
  ui: UiRequest[]
  ran: string[]
  errors: string[]
  /** Time spent in the engine for this tick, ms. */
  ms: number
  /** Tick again at the next refresh even with no input (a drag held at the edge keeps panning). */
  again: boolean
  /** The toolbar, when it changed. */
  toolbar: Toolbar | null
  /** StudCraft's View mode is on: the person's edits are refused. */
  view: boolean
  /** Roblox mode's device tabs, when they changed (`null` also out of Roblox mode). */
  devices: DeviceTabs | null
  /** The chosen device drawn over the screen the selection is in. */
  marks: DeviceMarks | null
}

export type DeviceId = "pc" | "phone" | "console"

/** A Roblox screen: a top-level frame. */
export interface ScreenRef {
  id: string
  name: string
}

/** A device tab's dot: nothing selected in a screen, all passed, or problems. */
export type TabDot = "none" | "pass" | "fail"

export interface DeviceTabs {
  device: DeviceId
  screen: ScreenRef | null
  tabs: { id: DeviceId; name: string; dot: TabDot; problems: number }[]
}

/** `[x, y, w, h]` in canvas pixels. */
export type Box = [number, number, number, number]

export interface DeviceMarks {
  device: DeviceId
  label: string
  screen: Box
  safe: Box
  covered: Box[]
  controls: { label: string; rect: Box }[]
  /** Layers with a problem on any of the device's sizes, each with its first plain-words fix. */
  problems: { rect: Box; fail: boolean; fix: string; count: number }[]
}

/** One problem of a screen on one device (`studcraft-core`'s checks): at one screen size, or of
 * the design itself (`size` null: every size). */
export interface Finding {
  device: DeviceId
  size: string | null
  rule: "tapSize" | "textSize" | "textMax" | "safeArea" | "tvEdge" | "controls" | "panelSize" | "offset" | "noMaxSize" | "noAspect" | "textFit" | "overlap" | "spill"
  severity: "fail" | "warn"
  node: number
  name: string
  message: string
  fix: string
}

/** The Roblox section: the selection's screen checked on every device, and the export's notes. */
export interface RobloxReport {
  screen: ScreenRef
  device: DeviceId
  devices: {
    id: DeviceId
    name: string
    passed: boolean
    findings: Finding[]
    /** The screen sizes the device is checked at. */
    sizes: { id: string; name: string; width: number; height: number; passed: boolean; problems: number }[]
  }[]
  warnings: string[]
}

/** A picture of a screen at one Roblox screen size (`studcraft.roblox.preview`). */
export interface ScreenPreview {
  size: string
  name: string
  width: number
  height: number
  /** PNG, base64. */
  png: string
}

/** StudCraft's Studio plugin in Roblox Studio's plugins folder. */
export interface StudioPlugin {
  folder: string | null
  installed: boolean
  current: boolean
}

/** What the window knows about agents. */
export interface AgentsStatus {
  on: boolean
  port: number | null
  problem: string | null
  folder: string | null
  connected: number
  agent: string | null
  /** Seconds since 1970. */
  lastSeen: number | null
  lastAction: string | null
  /** What an agent starts: this program and `mcp`. */
  command: string[]
}

/** An agent app (Claude, Claude Code, Codex, Cursor), and whether StudCraft is set up in it. */
export interface AgentApp {
  id: "claude-desktop" | "claude" | "codex" | "cursor"
  name: string
  installed: boolean
  setUp: boolean
  /** How to set it up by hand: a command, or what to add to which file. */
  command: string
  /** What to do after setting up (restart, new session). */
  after: string
  /** The settings file StudCraft changes and backs up first. */
  config: string | null
}

/** A skill or rule (Markdown in `skills/` and `rules/`). */
export interface SkillItem {
  name: string
  description: string
  kind: "skill" | "rule"
  applies_to: string[]
  version: number
  enabled: boolean
  example: boolean
  /** Every agent building a GUI gets it: always on. */
  required: boolean
  file: string
}

/** A screen or component of the open file. */
export interface Card {
  id: string
  name: string
  kind: "screen" | "component"
  page: string
  page_id: string
  width: number
  height: number
  /** Larger is newer. */
  order: number
  dot: TabDot | null
}

export interface StyleCard {
  id: string
  name: string
  description: string
  kind: "paint" | "text" | "effect" | "grid"
  swatches: string[]
  font: { family: string; style: string; size: number } | null
  summary: string
}

export interface VariableCard {
  id: string
  name: string
  collection: string
  kind: "color" | "number" | "string" | "boolean"
  value: string
}

/** A tool as the toolbar shows it; `keys`: its shortcut as FigCraft writes it ("" when none). */
export interface ToolInfo {
  id: string
  label: string
  keys: string
  /** Why StudCraft can't use it yet (shown greyed), if so. */
  off: string | null
}

/** One button of the toolbar and its flyout (no flyout when `tools` is empty). */
export interface ToolGroup {
  key: string
  name: string
  /** The tool the button shows and picks. */
  shown: ToolInfo
  active: boolean
  tools: ToolInfo[]
}

/** The toolbar to draw (studcraft-bridge `toolbar.rs`, FigCraft's rules). */
export type Toolbar =
  | { bar: "main"; groups: ToolGroup[]; tool: string; mode: "draw" | "design"; places: boolean }
  | { bar: "edit"; tools: { id: string; label: string; tip: string; active: boolean }[]; done: string }
  | { bar: "builder"; remove: boolean; hint: string; done: string }
  | { bar: "view"; tools: ToolInfo[]; tool: string; label: string; why: string }

export interface Layer {
  id: string
  name: string
  kind: string
  depth: number
  selected: boolean
  visible: boolean
  locked: boolean
}

/** A layers panel row, listed by FigCraft's rules (studcraft-bridge `layers.rs`). */
export interface LayerRow {
  id: string
  name: string
  /** FigCraft's icon for the layer: frame, layoutV, layoutH, layoutGrid, group, section, rectangle,
   * image, ellipse, polygon, star, line, arrow, vector, text, union, subtract, intersect, exclude,
   * component, componentSet, instance, slice, video, slot, page. */
  icon: string
  depth: number
  has_kids: boolean
  open: boolean
  selected: boolean
  /** The selected layer whose highlight this row shares (itself or an ancestor). */
  root: string | null
  root_component: boolean
  visible: boolean
  locked: boolean
  /** Hidden on the canvas because of an ancestor. */
  dimmed: boolean
  locked_above: boolean
  component: boolean
  slot: boolean
  /** A top-level frame or section (its name is bold). */
  top: boolean
  /** Layers can be dropped into it. */
  container: boolean
}

export interface LayerRows {
  rows: LayerRow[]
  /** The canvas selected a layer: scroll its row into view. */
  reveal: string | null
}

export interface LayerClick {
  id: string
  shift?: boolean
  /** Ctrl: add or remove the row. */
  toggle?: boolean
  filter?: string
}

/** One row of the right-click menu (studcraft-bridge `context_menu/`): `why` says why StudCraft
 * greys an item FigCraft runs. */
export type MenuEntry =
  | { t: "item"; id: string; label: string; shortcut: string; enabled: boolean; why: string | null }
  | { t: "separator" }
  | { t: "submenu"; label: string; enabled: boolean; why: string | null; items: MenuEntry[] }

/** A layer under the right-click, for the menu's Select layer list. */
export interface SelectLayerRow {
  id: string
  depth: number
  name: string
  locked: boolean
  checked: boolean
}

/** The right-click menu as it opens: `at` in logical pixels from the canvas's top-left. */
export interface ContextMenu {
  at: [number, number]
  selectLayer: SelectLayerRow[]
  items: MenuEntry[]
}

/** Where the right-click menu opens from (points from the canvas's top-left). */
export type MenuOpen =
  | { from: "canvas"; x: number; y: number; deep: boolean }
  | { from: "layer"; click: LayerClick; x: number; y: number }
  | { from: "keyboard"; row: [number, number] | null }

/** Rows dropped above (-1), into (0) or below (1) `target`. */
export interface LayerDrop {
  ids: string[]
  target: string
  zone: -1 | 0 | 1
  filter?: string
}

/** An open file (`doc.list`). */
export interface OpenFile {
  index: number
  id: number
  name: string
  path: string | null
  dirty: boolean
  active: boolean
}

/** A recently opened or saved file (`file.openRecent`). */
export interface RecentFile {
  path: string
  name: string
  exists: boolean
}

/** A page of the open file (`page.list`). */
export interface PageEntry {
  /** The engine sends ids as numbers here; pass them back as they are. */
  id: string | number
  name: string
  current: boolean
  children: number
  divider: boolean
}

export interface Saved {
  /** False when the Save dialog was cancelled. */
  saved: boolean
  result: unknown
}

export interface Opened {
  ms: number
  /** The page's colour, behind the picture. */
  background: string
  /** The green for overlays on this page (FigCraft picks the one that contrasts more). */
  accent: string
  result: unknown
}

export interface Example {
  name: string
  path: string
}

export interface Engine {
  /** Open an example (read from disk by the Rust side) or a picked file's bytes. */
  open(file: Example | { name: string; bytes: Uint8Array }): Promise<Opened>
  /** The system's Open dialog, then `file.open`; `null` when nothing was chosen. */
  openDialog(): Promise<Opened | null>
  /** `file.import` of a file chosen in the system's Import dialog (StudCraft files, pictures, other
   * design files) into the active file; null when nothing was chosen. */
  importDialog(): Promise<Record<string, unknown> | null>
  /** `file.save`; a file with no place yet goes through the system's Save dialog. */
  save(): Promise<Saved>
  /** `file.saveAs` to a place chosen in the system's Save dialog. */
  saveAs(): Promise<Saved>
  /** Close the window (after unsaved changes were dealt with). */
  quit(): Promise<void>
  tick(inputs: Input[]): Promise<Tick>
  layers(depth: number): Promise<Layer[]>
  layerRows(filter: string): Promise<LayerRows>
  layerClick(click: LayerClick): Promise<void>
  layerOpen(id: string, open: boolean, deep: boolean): Promise<void>
  /** Arrow keys in the layers panel; whether the key was used. */
  layerKey(key: string, shift: boolean, filter: string): Promise<boolean>
  layerDrop(drop: LayerDrop): Promise<unknown>
  openFiles(): Promise<OpenFile[]>
  recentFiles(): Promise<RecentFile[]>
  pages(): Promise<PageEntry[]>
  /** Any engine command by id: the same ids as FigCraft's menus, shortcuts and MCP. */
  run(id: string, params: Record<string, unknown>): Promise<unknown>
  /** The Actions palette's sections for a search (FigCraft's palette rules, in the bridge). */
  actions(query: string, tab: ActionTab): Promise<ActionSection[]>
  /** Run an Actions row; it becomes the first recent. */
  runAction(key: string): Promise<void>
  /** What the design panel shows for the selection. */
  design(): Promise<Design>
  /** A design panel number field's edit. */
  field(edit: FieldEdit): Promise<void>
  /** A design panel section's action (`section`: its bridge module, `design/<section>.rs`). */
  designAct(section: string, name: string, params: Record<string, unknown>): Promise<unknown>
  /** The design panel's Export buttons (`design/export.rs`): one file through the system's Save
   * dialog, several into a folder picked in its folder dialog; what to say after, or `null` when
   * nothing was exported (no file, or the dialog was cancelled). */
  exportDialog(params: { ids: string[] } | { page: true }): Promise<string | null>
  /** The right-click menu (FigCraft's), picking what's under the pointer first. */
  contextMenu(open: MenuOpen): Promise<ContextMenu>
  /** Run a right-click menu item; Paste here pastes at `at` (from the canvas's top-left). */
  contextMenuRun(id: string, at: [number, number]): Promise<void>
  /** The menu's Select layer: the picked layer becomes the selection. */
  contextMenuSelect(id: string): Promise<void>
  /** The Roblox section for the selection's screen (`null`: none, or Roblox mode off). */
  robloxReport(): Promise<RobloxReport | null>
  /** A picture of screen `id` at Roblox screen size `size`, at `scale` of its pixels. */
  robloxPreview(id: string, size: string, scale: number): Promise<ScreenPreview>
  /** Save screen `id` as the Studio plugin's file (the system's Save dialog); where, or `null`. */
  studioSave(id: string): Promise<string | null>
  /** Send screen `id` at once ("Send automatically"): into the export folder (`undo` then works),
   * else through the Save dialog; `null` when cancelled. */
  studioSend(id: string): Promise<{ path: string; undo: boolean } | null>
  /** Undo for `studioSend`: delete the file it just saved. */
  studioUnsend(path: string): Promise<void>
  /** Copy screen `id`'s Luau script. */
  studioCopyLuau(id: string): Promise<void>
  studioPlugin(): Promise<StudioPlugin>
  /** Copy StudCraft's plugin into Roblox Studio's plugins folder. */
  studioInstallPlugin(): Promise<StudioPlugin>
  agentsStatus(): Promise<AgentsStatus>
  /** "Let agents use StudCraft" on or off. */
  agentsSet(on: boolean): Promise<AgentsStatus>
  agentApps(): Promise<AgentApp[]>
  agentSetup(id: AgentApp["id"]): Promise<AgentApp>
  agentRemove(id: AgentApp["id"]): Promise<AgentApp>
  /** An agent's whole way in, tested; what it found. */
  agentsTest(): Promise<string>
  /** A real test of one agent app: what it will run reaches this window. */
  agentTest(id: AgentApp["id"]): Promise<string>
  openFolder(which: "agents" | "skills"): Promise<void>
  skills(): Promise<{ root: string | null; items: SkillItem[]; warnings: string[] }>
  reloadSkills(): Promise<{ loaded: number; warnings: string[] }>
  /** Turn a skill or rule on or off (its file's `enabled:`), then load them again. */
  skillSetEnabled(name: string, kind: "skill" | "rule", enabled: boolean): Promise<void>
  /** What an agent reads first (`studcraft.agent.instructions`). */
  instructions(): Promise<{ text: string; skills: string[]; rules: string[] }>
  gallery(): Promise<Card[]>
  /** A picture of layer `id`, `width` pixels wide (a PNG data URL). */
  thumbnail(id: string, width: number): Promise<string>
  /** Show layer `id` on the canvas (its page, selected, zoomed to). */
  reveal(id: string): Promise<void>
  styles(): Promise<{ styles: StyleCard[]; variables: VariableCard[] }>
  styleDescription(): Promise<string>
  /** Save the style description (the system's Save dialog); where, or `null`. */
  styleSave(): Promise<string | null>
  /** The person's settings (one file, `studcraft-core`'s `user.rs`). */
  settings(): Promise<UserSettings>
  /** Change some settings; saved at once. Returns them all as they are now. */
  setSettings(patch: Partial<UserSettings>): Promise<UserSettings>
  /** The system's folder picker; `null` when nothing was chosen. */
  pickFolder(title: string, start?: string | null): Promise<string | null>
  /** Bytes StudCraft keeps: settings and the cache. */
  storage(): Promise<{ settings: number; cache: number }>
  /** Empty the cache; the bytes freed. */
  clearCache(): Promise<number>
  /** The icon packs, each with a few icons to preview. */
  iconPacks(): Promise<IconPackCard[]>
  /** Import a pack (the system's picker opens); `null` when nothing was picked. */
  iconImport(how: "folder" | "zip" | "files", name: string | null, rights: boolean): Promise<IconPackCard | null>
  iconRename(id: string, name: string): Promise<IconPackCard>
  iconDelete(id: string): Promise<void>
  /** Icons whose names match every word of `query` (all packs and the built-in library, or `pack`). */
  iconSearch(query: string, pack?: string | null, limit?: number): Promise<IconRef[]>
  /** Home: the recent files with their last change. */
  recentCards(): Promise<RecentCard[]>
  /** The picture the engine saved inside a file (a PNG data URL), `null` without one. */
  fileThumbnail(path: string): Promise<string | null>
  /** Rename a file on disk (refused while it's open); its new path. */
  fileRename(path: string, name: string): Promise<string>
  /** Copy a file next to itself; the copy's path. */
  fileDuplicate(path: string): Promise<string>
  /** Show the file in its folder. */
  fileShow(path: string): Promise<void>
  /** Open one of StudCraft's own web pages (https only) in the browser. */
  openLink(url: string): Promise<void>
  /** Open a starter template as a new, unsaved file called `name`. */
  openTemplate(path: string, name: string): Promise<Opened>
}

/** One icon, with a picture to show (`url`). */
export interface IconRef {
  pack: string
  /** The icon's name in its pack (the built-in library: its catalog id). */
  name: string
  /** What the person reads. */
  title: string
  url: string
}

export interface IconPackCard {
  id: string
  name: string
  count: number
  preview: IconRef[]
  /** StudCraft's own library: always there, can't be renamed or deleted. */
  builtIn: boolean
  /** The packs inside the built-in library. */
  parts: { name: string; category: string; count: number }[]
}

/** Where a project's icons come from (`studcraft.project.iconSource`). */
export type IconSource = "mine" | "builtin" | "both"

/** What the Settings window keeps (`crates/studcraft-core/src/user.rs`). */
export interface UserSettings {
  startWithWindows: boolean
  theme: "dark" | "light" | "system"
  exportFolder: string | null
  agentsFolder: string | null
  autosave: boolean
  sendMode: "review" | "auto"
  autoUpdate: boolean
  /** The welcome tour was finished or skipped. */
  onboardingDone: boolean
  /** First-time tips already shown (`canvas`, `gallery`, `style`, `connections`). */
  tipsSeen: string[]
  /** Home: files pinned at the top (paths). */
  pinned: string[]
}

/** A recent file on Home: `modified` in seconds since 1970 (`null`: unknown). */
export interface RecentCard {
  path: string
  name: string
  exists: boolean
  modified: number | null
}

/** One Actions palette row: `hint` is its shortcut. */
export interface ActionRow {
  key: string
  label: string
  hint: string
}

/** How a number field changed (studcraft-bridge `design/field.rs`). */
export type FieldHow =
  | { t: "typed"; text: string }
  | { t: "step"; steps: number; big: boolean }
  | { t: "scrub"; dx: number; rise: number; shift?: boolean; alt?: boolean; done?: boolean }

/** A number field's edit: `node.set` on `ids` of `key`, with FigCraft's field maths. */
export interface FieldEdit {
  ids: string[]
  key: string
  value: number | null
  scale?: number
  step?: number
  percent?: boolean
  min?: number
  max?: number
  how: FieldHow
}

/** The Position section (null values: Mixed). */
export interface Position {
  nested: boolean
  in_instance: boolean
  can_align: boolean
  align_why: string | null
  distribute: boolean
  can_tidy: boolean
  x: number | null
  y: number | null
  rotation: number | null
  parent_auto_layout: boolean
  absolute: boolean | null
  in_frame: boolean
  horizontal: string | null
  vertical: string | null
}

/** What the design panel shows (studcraft-bridge `design/`), in FigCraft's order; each section's
 * model is in `design-model/` (null: the section doesn't show). */
export interface Design {
  ids: string[]
  page: Page | null
  header: Header | null
  sectionNode: SectionNode | null
  scale: Scale | null
  points: Points | null
  layout: Layout | null
  shape: Shape | null
  appearance: Appearance | null
  modes: Modes | null
  typography: Typography | null
  fill: Paints | null
  stroke: Stroke | null
  effects: Effects | null
  selectionColors: SelectionColors | null
  grids: Grids | null
  export: Export | null
  position: Position | null
  /** The Prototype tab shows (greyed); StudCraft can hide it (`studcraft.toml`). */
  prototype: boolean
}
export type { Page, Header, SectionNode, Scale, Points, Layout, Shape, Appearance, Modes, Typography, Paints, Stroke, Effects, SelectionColors, Grids, Export }


/** The Actions palette's tabs. */
export type ActionTab = "all" | "assets" | "plugins"

export interface ActionSection {
  name: string
  rows: ActionRow[]
}

/** Example files the Rust side found (FigCraft's examples and StudCraft's shop). */
export function examples(): Promise<Example[]> {
  return invoke<Example[]>("examples")
}

export function ping(): Promise<string> {
  return invoke<string>("ping")
}

/** The signed-in person (Google sign-in; `src-tauri/src/auth.rs`). */
export interface Account {
  id: string
  email: string
  name: string | null
  picture: string | null
  /** When the account was made (ISO 8601). */
  createdAt: string
  /** "Send me StudCraft news and updates". */
  news: boolean
}

export interface AuthState {
  /** Sign-in is built into this copy (without it, nothing about accounts is shown). */
  configured: boolean
  account: Account | null
  /** The account is the saved copy: the sign-in service couldn't be reached. */
  offline: boolean
  /** The saved session was no longer valid: sign in again. */
  ended: boolean
}

/** Sign-in: these don't need an open file, so they sit outside the engine. */
export const auth = {
  status: () => invoke<AuthState>("auth_status"),
  /** Opens the browser and waits (up to 5 minutes) for Google sign-in to come back. */
  signIn: (news: boolean) => invoke<Account>("auth_sign_in", { news }),
  cancel: () => invoke<void>("auth_cancel"),
  setNews: (news: boolean) => invoke<Account>("auth_set_news", { news }),
  signOut: () => invoke<void>("auth_sign_out"),
  deleteAccount: () => invoke<void>("auth_delete_account"),
}

/** How the app was started: to measure by itself, and on which file. */
export interface Startup {
  measure: boolean
  file: string | null
}

export function startup(): Promise<Startup> {
  return invoke<Startup>("startup")
}

/** Save a measurement result (only when the app was started to measure). */
export function saveReport(name: string, text: string): Promise<void> {
  return invoke("save_report", { name, text })
}

/** The window's close button was pressed while files have unsaved changes. Returns the
 * function that stops listening. */
export async function onCloseRequested(handler: () => void): Promise<() => void> {
  return listen("close-requested", () => handler())
}

/** A packed tick: 4 bytes JSON length (little-endian), the JSON, then the pixels. */
function unpack(buf: ArrayBuffer): Tick {
  const n = new DataView(buf).getUint32(0, true)
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, n))) as Omit<Tick, "frame"> & {
    frame: Omit<Frame, "rgba"> | null
  }
  const frame = head.frame ? { ...head.frame, rgba: new Uint8ClampedArray(buf, 4 + n) } : null
  return { ...head, frame }
}

function bytesOf(data: ArrayBuffer | Uint8Array | number[]): ArrayBuffer {
  if (data instanceof ArrayBuffer) return data
  const u8 = data instanceof Uint8Array ? data : new Uint8Array(data)
  return u8.buffer.slice(u8.byteOffset, u8.byteOffset + u8.byteLength) as ArrayBuffer
}

/** The engine; pixels come back as raw bytes (no JSON). */
export function connect(): Engine {
  return {
    open: async (file) =>
      "path" in file
        ? invoke<Opened>("open_path", { path: file.path })
        : invoke<Opened>("open_bytes", { name: file.name, bytes: Array.from(file.bytes) }),
    openDialog: () => invoke<Opened | null>("open_dialog"),
    importDialog: () => invoke<Record<string, unknown> | null>("import_dialog"),
    save: () => invoke<Saved>("save"),
    saveAs: () => invoke<Saved>("save_as_dialog"),
    quit: () => invoke("quit"),
    tick: async (inputs) => unpack(bytesOf(await invoke<ArrayBuffer>("tick", { inputs: JSON.stringify(inputs) }))),
    layers: (depth) => invoke<Layer[]>("layers", { depth }),
    layerRows: (filter) => invoke<LayerRows>("layer_rows", { filter }),
    layerClick: (click) => invoke("layer_click", { click }),
    layerOpen: (id, open, deep) => invoke("layer_open", { id, open, deep }),
    layerKey: (key, shift, filter) => invoke<boolean>("layer_key", { key, shift, filter }),
    layerDrop: (drop) => invoke("layer_drop", { drop }),
    openFiles: () => invoke<OpenFile[]>("run", { id: "doc.list", params: {} }),
    recentFiles: async () => (await invoke<{ files: RecentFile[] }>("recent_files")).files,
    pages: () => invoke<PageEntry[]>("run", { id: "page.list", params: {} }),
    run: (id, params) => invoke("run", { id, params }),
    actions: (query, tab) => invoke<ActionSection[]>("actions", { query, tab }),
    runAction: (key) => invoke("run_action", { key }),
    design: () => invoke<Design>("design"),
    field: (edit) => invoke("field", { edit }),
    designAct: (section, name, params) => invoke("design_act", { section, name, params }),
    exportDialog: (params) => invoke<string | null>("export_dialog", { params }),
    contextMenu: (open) => invoke<ContextMenu>("context_menu", { open }),
    contextMenuRun: (id, at) => invoke("context_menu_run", { id, at }),
    contextMenuSelect: (id) => invoke("context_menu_select", { id }),
    robloxReport: () => invoke<RobloxReport | null>("roblox_report"),
    robloxPreview: (id, size, scale) => invoke<ScreenPreview>("run", { id: "studcraft.roblox.preview", params: { id, size, scale } }),
    studioSave: (id) => invoke<string | null>("studio_save", { id }),
    studioSend: (id) => invoke<{ path: string; undo: boolean } | null>("studio_send", { id }),
    studioUnsend: (path) => invoke("studio_unsend", { path }),
    studioCopyLuau: (id) => invoke("studio_copy_luau", { id }),
    studioPlugin: () => invoke<StudioPlugin>("studio_plugin"),
    studioInstallPlugin: () => invoke<StudioPlugin>("studio_install_plugin"),
    agentsStatus: () => invoke<AgentsStatus>("agents_status"),
    agentsSet: (on) => invoke<AgentsStatus>("agents_set", { on }),
    agentApps: () => invoke<AgentApp[]>("agent_apps"),
    agentSetup: (id) => invoke<AgentApp>("agent_setup", { id }),
    agentRemove: (id) => invoke<AgentApp>("agent_remove", { id }),
    agentsTest: () => invoke<string>("agents_test"),
    agentTest: (id) => invoke<string>("agent_test", { id }),
    openFolder: (which) => invoke("open_folder", { which }),
    skills: () => invoke("run", { id: "studcraft.skills.list", params: { include_disabled: true } }),
    skillSetEnabled: (name, kind, enabled) => invoke("skill_set_enabled", { name, kind, enabled }),
    reloadSkills: () => invoke("run", { id: "studcraft.skills.reload", params: {} }),
    instructions: () => invoke("run", { id: "studcraft.agent.instructions", params: {} }),
    gallery: () => invoke<Card[]>("gallery"),
    thumbnail: (id, width) => invoke<string>("thumbnail", { id, width }),
    reveal: (id) => invoke("reveal", { id }),
    styles: () => invoke("styles"),
    styleDescription: () => invoke<string>("style_description"),
    styleSave: () => invoke<string | null>("style_save"),
    settings: () => invoke<UserSettings>("settings_get"),
    setSettings: (patch) => invoke<UserSettings>("settings_set", { patch }),
    pickFolder: (title, start) => invoke<string | null>("pick_folder", { title, start: start ?? null }),
    storage: () => invoke<{ settings: number; cache: number }>("storage"),
    clearCache: () => invoke<number>("clear_cache"),
    iconPacks: () => invoke<IconPackCard[]>("icon_packs"),
    iconImport: (how, name, rights) => invoke<IconPackCard | null>("icon_import", { how, name, rights }),
    iconRename: (id, name) => invoke<IconPackCard>("icon_rename", { id, name }),
    iconDelete: (id) => invoke("icon_delete", { id }),
    recentCards: async () => (await invoke<{ files: RecentCard[] }>("recent_cards")).files,
    fileThumbnail: (path) => invoke<string | null>("file_thumbnail", { path }),
    fileRename: (path, name) => invoke<string>("file_rename", { path, name }),
    fileDuplicate: (path) => invoke<string>("file_duplicate", { path }),
    fileShow: (path) => invoke("file_show", { path }),
    openLink: (url) => invoke("open_link", { url }),
    openTemplate: (path, name) => invoke<Opened>("open_template", { path, name }),
    iconSearch: (query, pack, limit) => invoke<IconRef[]>("icon_search", { query, pack: pack ?? null, limit: limit ?? null }),
  }
}
