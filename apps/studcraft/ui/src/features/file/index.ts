// Files: open, save, save as, new, switch and close (FigCraft's `file.*` and `doc.*` commands),
// the sidebar's Files list and the top bar's Save button.

import type { Feature } from "@/app/feature"
import { FileRoot } from "./FileRoot"
import { FilesList } from "./FilesList"
import { SaveButton } from "./SaveButton"

export const file: Feature = {
  id: "file",
  root: FileRoot,
  sidebar: { order: 10, element: FilesList },
  topBar: { order: 10, element: SaveButton },
}
