// The right-click menu (FigCraft's, step 6), opened from the canvas, a layer row or the keyboard.

import type { Feature } from "@/app/feature"
import { ContextMenuRoot } from "./ContextMenu"

export { openContextMenu, setCanvasBox, toCanvas } from "./open"

export const contextMenu: Feature = {
  id: "context-menu",
  root: ContextMenuRoot,
}
