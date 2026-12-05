// The one list of features. Each is a folder in `src/features/` with an `index.ts`; adding or
// removing one is that folder and its line here (see `src/app/feature.ts` for what one can add).

import type { Feature } from "@/app/feature"
import { settings } from "./settings"
import { account } from "./account"
import { canvas } from "./canvas"
import { connections } from "./connections"
import { contextMenu } from "./context-menu"
import { designPanel } from "./design-panel"
import { file } from "./file"
import { gallery } from "./gallery"
import { home } from "./home"
import { iconPacks } from "./icon-packs"
import { layers } from "./layers"
import { measureRuns } from "./measure"
import { onboarding } from "./onboarding"
import { roblox } from "./roblox"
import { sendToStudio } from "./send-to-studio"
import { style } from "./style"
import { textEdit } from "./text-edit"
import { toolbar } from "./toolbar"
import { viewMode } from "./view-mode"

export const registry: Feature[] = [
  home,
  canvas,
  gallery,
  style,
  connections,
  file,
  viewMode,
  sendToStudio,
  layers,
  designPanel,
  roblox,
  toolbar,
  contextMenu,
  textEdit,
  measureRuns,
  settings,
  account,
  iconPacks,
  onboarding,
]
