// Icon packs: the person's own SVG and PNG icons and StudCraft's built-in library (Settings → Icon
// packs), imported from a folder, a zip or files, on or off per project, searchable, and offered to
// agents (`studcraft.icons.*`). Each project chooses its icon source; the first GUI an agent builds
// in a project without a choice asks about it (`IconChoiceDialog`).

import { Shapes } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { IconChoiceDialog } from "./IconChoiceDialog"
import { IconPacksSection } from "./IconPacksSection"

export const iconPacks: Feature = {
  id: "icon-packs",
  settingsSection: {
    id: "icon-packs",
    label: "Icon packs",
    icon: Shapes,
    order: 30,
    element: IconPacksSection,
  },
  root: IconChoiceDialog,
}
