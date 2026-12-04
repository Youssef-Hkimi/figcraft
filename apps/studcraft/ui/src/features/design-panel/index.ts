// The design panel (empty until step 5 fills it, section by section).

import type { Feature } from "@/app/feature"
import { DesignPanel } from "./DesignPanel"

export const designPanel: Feature = {
  id: "design-panel",
  canvasPanel: { side: "right", order: 10, element: DesignPanel },
}
