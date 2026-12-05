// Icon packs: the person's own SVG and PNG icons (Settings → Icon packs), imported from a folder, a
// zip or files, on or off per project, searchable, and offered to agents (`studcraft.icons.*`).

import { Shapes } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { IconPacksSection } from "./IconPacksSection"

export const iconPacks: Feature = {
  id: "icon-packs",
  settingsSection: { id: "icon-packs", label: "Icon packs", icon: Shapes, order: 30, element: IconPacksSection },
}
