// The layers panel on the Canvas page: the file's pages and layers, FigCraft's behaviour.

import type { Feature } from "@/app/feature"
import { LayersPanel } from "./LayersPanel"

export const layers: Feature = {
  id: "layers",
  canvasPanel: { side: "left", order: 10, element: LayersPanel },
}
