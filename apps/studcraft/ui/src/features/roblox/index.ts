// Roblox mode: the device tabs and the chosen device over the canvas, and the Design panel's
// Roblox section (the bridge's `roblox/`). Out of Roblox mode (`studcraft.toml`) neither shows.

import type { Feature } from "@/app/feature"
import { DeviceTabs } from "./DeviceTabs"
import { RobloxSection } from "./RobloxSection"

export const roblox: Feature = {
  id: "roblox",
  canvasOverlay: { order: 5, element: DeviceTabs },
  designSection: { order: 10, element: RobloxSection },
}
