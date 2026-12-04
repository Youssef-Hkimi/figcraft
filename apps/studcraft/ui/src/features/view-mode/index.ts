// View and Edit: the top bar's switch; the engine holds the person's edits back in View.

import type { Feature } from "@/app/feature"
import { ViewToggle } from "./ViewToggle"

export const viewMode: Feature = {
  id: "view-mode",
  topBar: { order: 5, element: ViewToggle },
}
