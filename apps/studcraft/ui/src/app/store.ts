// The app's shared state: the engine connection, the refresh loop and what every feature follows
// (the active file, the selection, the document's revision, the page's colours). Features read it
// with `useApp` and answer the engine's requests (`onUiRequest`). Engine work stays in the engine:
// this only keeps what the last tick reported.

import { useSyncExternalStore } from "react"
import { toast } from "sonner"

import { connect, type DeviceMarks, type DeviceTabs, type Engine, type FileState, type Toolbar, type UiRequest } from "@/bridge"
import { Loop } from "@/app/loop"

export interface AppState {
  engine: Engine | null
  /** Why the engine isn't there. */
  error: string | null
  file: FileState | null
  selection: string[]
  /** The document's edit counter: lists that show the document reload when it changes. */
  revision: number
  /** The page's colour behind the canvas picture and the overlay green for it. */
  background: string
  accent: string
  /** Changes whenever the open or recent files may have (opened, closed, saved, renamed). */
  files: number
  /** The canvas toolbar as the engine last described it. */
  toolbar: Toolbar | null
  /** StudCraft's View mode is on. */
  view: boolean
  /** Roblox mode's device tabs (`null` out of Roblox mode). */
  devices: DeviceTabs | null
  /** The chosen device over the selection's screen. */
  marks: DeviceMarks | null
}

type UiHandler = (data: Record<string, unknown>) => void

/** The one refresh loop between the screen and the engine. */
export const loop = new Loop()

let state: AppState = {
  engine: null,
  error: null,
  file: null,
  selection: [],
  revision: 0,
  background: "transparent",
  accent: "#00875f",
  files: 0,
  toolbar: null,
  view: false,
  devices: null,
  marks: null,
}
const subscribers = new Set<() => void>()
const handlers = new Map<string, UiHandler>()
/** Documents opened while the canvas wasn't on screen: fit them when it shows. */
const fitLater = new Set<number>()
let fitOnShow = false
let canvasShown = false

function set(patch: Partial<AppState>) {
  const next = { ...state, ...patch }
  const changed = (Object.keys(patch) as (keyof AppState)[]).some((k) => next[k] !== state[k])
  if (!changed) return
  state = next
  for (const fn of subscribers) fn()
}

const fileKey = (f: FileState | null) => (f ? `${f.uid}:${f.count}:${f.index}:${f.unsaved}:${f.saved}:${f.name}` : "none")
const sameList = (a: string[], b: string[]) => a.length === b.length && a.every((x, i) => x === b[i])

/** Start the engine and the loop (once, at start-up). */
export function start() {
  if (state.engine) return state.engine
  try {
    const engine = connect()
    loop.engine = engine
    loop.listen((t) => {
      const patch: Partial<AppState> = {}
      if (t.revision !== state.revision) patch.revision = t.revision
      if (!sameList(t.selection, state.selection)) patch.selection = t.selection
      if (t.background && (t.background !== state.background || t.accent !== state.accent)) {
        patch.background = t.background
        patch.accent = t.accent
      }
      if (fileKey(t.file) !== fileKey(state.file)) {
        if (t.file && t.file.uid !== state.file?.uid && !canvasShown) fitLater.add(t.file.uid)
        patch.file = t.file
        patch.files = state.files + 1
      } else if (t.file && t.file.page !== state.file?.page) {
        patch.file = t.file
      }
      if (t.toolbar) patch.toolbar = t.toolbar
      if (t.view !== state.view) patch.view = t.view
      if (t.devices) patch.devices = t.devices
      if (JSON.stringify(t.marks) !== JSON.stringify(state.marks)) patch.marks = t.marks
      set(patch)
      for (const r of t.ui) answer(r)
    })
    loop.start()
    set({ engine })
    return engine
  } catch (e) {
    set({ error: String(e) })
    return null
  }
}

function answer(r: UiRequest) {
  const fn = handlers.get(r.kind)
  if (fn) fn(r.data ?? {})
  else if (r.kind === "note") toast(String(r.data?.text ?? ""))
  else {
    // Never nothing: say the part asked for isn't in StudCraft yet.
    console.info("engine asked for", r.kind, "(not handled yet)")
    const label = typeof r.data?.label === "string" ? r.data.label : nameOf(r.kind)
    toast(`${label} is not in StudCraft yet`)
  }
}

/** A request's kind as words: "dialog.exportSettings" → "Export settings". */
function nameOf(kind: string): string {
  const last = kind.split(".").pop() ?? kind
  const words = last.replace(/([a-z0-9])([A-Z])/g, "$1 $2").toLowerCase()
  return words.charAt(0).toUpperCase() + words.slice(1)
}

/** Answer the engine's `kind` requests (one handler per kind). Returns the function that stops. */
export function onUiRequest(kind: string, fn: UiHandler): () => void {
  handlers.set(kind, fn)
  return () => {
    if (handlers.get(kind) === fn) handlers.delete(kind)
  }
}

/** The files lists may have changed outside a tick (after a save). */
export function filesChanged() {
  set({ files: state.files + 1 })
}

/** The canvas is on screen (or not). A document opened meanwhile is fitted when it shows. */
export function canvasVisible(shown: boolean) {
  canvasShown = shown
}

/** A file was just opened from the interface. If the canvas is off screen, the engine fitted it to
 * the canvas's last size, which may be stale: fit it again when the canvas shows. */
export function fitWhenShown() {
  if (!canvasShown) fitOnShow = true
}

/** Documents fitted on the real canvas at least once, and the page each showed last there. */
const fittedOnce = new Set<number>()
const lastPage = new Map<number, string>()

/** Whether the active document should zoom to fit now: the first time it shows on the real canvas
 * (the engine fitted it to a size that may be stale), or when its page changed since the canvas
 * last showed it, so a file or page always opens with its content in view (and forget it). */
export function takeFit(uid: number, page: string): boolean {
  const before = lastPage.get(uid)
  const fit = fitOnShow || fitLater.has(uid) || !fittedOnce.has(uid) || (before !== undefined && before !== page)
  fitOnShow = false
  fitLater.delete(uid)
  fittedOnce.add(uid)
  lastPage.set(uid, page)
  return fit
}

export function getState(): AppState {
  return state
}

function subscribe(fn: () => void) {
  subscribers.add(fn)
  return () => {
    subscribers.delete(fn)
  }
}

/** Read one part of the app's state; the component re-renders when that part changes. */
export function useApp<T>(pick: (s: AppState) => T): T {
  return useSyncExternalStore(subscribe, () => pick(state))
}
