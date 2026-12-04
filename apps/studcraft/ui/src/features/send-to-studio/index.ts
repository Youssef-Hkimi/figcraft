// Send to Studio: the top bar's button and its dialog (check, save the plugin's file, copy the
// Luau script, install the Studio plugin).

import type { Feature } from "@/app/feature"
import { SendToStudio } from "./SendToStudio"

export const sendToStudio: Feature = {
  id: "send-to-studio",
  topBar: { order: 20, element: SendToStudio },
}
