// Scripted test runs and the speed meter (step 1's measurement), off unless the app is started
// with STUDCRAFT_FILE or STUDCRAFT_MEASURE.

import type { Feature } from "@/app/feature"
import { MeasureRoot, MeterPanel } from "./MeasureRoot"

export const measureRuns: Feature = {
  id: "measure",
  root: MeasureRoot,
  canvasPanel: { side: "right", order: 90, element: MeterPanel },
}
