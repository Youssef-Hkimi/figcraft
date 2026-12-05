// Settings: General, Files and storage, Agents and About, saved at
// once in one settings file (`crates/studcraft-core/src/user.rs`). Other features add sections with
// `settingsSection`.

import { Settings } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { SettingsPage } from "./SettingsPage"
import { SettingsRoot } from "./SettingsRoot"

export const settings: Feature = {
  id: "settings",
  page: { path: "/settings", label: "Settings", icon: Settings, place: "app", order: 90, element: SettingsPage },
  root: SettingsRoot,
}
