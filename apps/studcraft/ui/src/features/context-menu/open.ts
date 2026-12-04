// Opening the right-click menu from the canvas, a layer row or the keyboard. The bridge picks what
// is under the pointer and builds the menu (studcraft-bridge `context_menu/`); the menu shows at a
// window point. Points the bridge gets are from the canvas's top-left, as the canvas sends them.

import { toast } from "sonner"

import type { ContextMenu, MenuOpen } from "@/bridge"
import { getState, loop } from "@/app/store"

/** The menu on screen: at window point (`x`, `y`); `opener` gets the keyboard back when it closes. */
export interface Shown {
  menu: ContextMenu
  x: number
  y: number
  opener: HTMLElement | null
  /** A new menu each time it opens (one open elsewhere starts afresh). */
  key: number
}

let show: ((s: Shown | null) => void) | null = null
let opened = 0

/** The canvas's box on screen (set by the canvas while it shows). */
let canvasBox: () => DOMRect | null = () => null

export function setCanvasBox(box: () => DOMRect | null): () => void {
  canvasBox = box
  return () => {
    if (canvasBox === box) canvasBox = () => null
  }
}

/** A window point as a point from the canvas's top-left. */
export function toCanvas(x: number, y: number): [number, number] {
  const r = canvasBox()
  return r ? [x - r.left, y - r.top] : [x, y]
}

function toWindow([x, y]: [number, number]): { x: number; y: number } {
  const r = canvasBox()
  return r ? { x: x + r.left, y: y + r.top } : { x, y }
}

/** Open the menu `open` asks for, at window point `client` (else where the bridge says). */
export async function openContextMenu(open: MenuOpen, client?: { x: number; y: number }) {
  const engine = getState().engine
  if (!engine) return
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
  try {
    const menu = await engine.contextMenu(open)
    const at = client ?? toWindow(menu.at)
    show?.({ menu, x: at.x, y: at.y, opener, key: ++opened })
  } catch (e) {
    toast.error(String(e))
  }
  // The right-click may have changed the selection: the canvas and panels follow.
  loop.kick()
}

/** The menu shows through `fn` (the app's one menu). Returns the function that stops. */
export function onShow(fn: (s: Shown | null) => void): () => void {
  show = fn
  return () => {
    if (show === fn) show = null
  }
}
