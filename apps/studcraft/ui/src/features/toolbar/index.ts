// The canvas toolbar (FigCraft's floating bottom pill, step 4) and its Actions palette.

import type { Feature } from "@/app/feature"
import { Toolbar } from "./Toolbar"

export const toolbar: Feature = {
  id: "toolbar",
  canvasOverlay: { order: 10, element: Toolbar },
}
