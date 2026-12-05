// What a feature can add to the app. Each feature is one folder under `src/features/` whose
// `index.ts` exports one `Feature`; `src/features/registry.ts` lists them. Adding or removing a
// feature is that folder and one line there.

import type { ComponentType } from "react"
import type { LucideIcon } from "@/components/icons"

export interface Feature {
  /** Unique, also used to hide it later through settings. */
  id: string
  /** A page: its route and its sidebar entry. `file` pages sit under the open file's name, `app`
   * pages at the sidebar's foot. */
  page?: {
    path: string
    label: string
    icon: LucideIcon
    place: "file" | "app"
    order: number
    element: ComponentType
  }
  /** Something floating over the canvas on the Canvas page while a file is open (the toolbar). */
  canvasOverlay?: { order: number; element: ComponentType }
  /** A panel beside the canvas on the Canvas page. */
  canvasPanel?: { side: "left" | "right"; order: number; element: ComponentType }
  /** Buttons in the top bar, right side (every page). */
  topBar?: { order: number; element: ComponentType }
  /** A section at the end of the Design panel (the selection's, while it shows its sections). */
  designSection?: { order: number; element: ComponentType }
  /** A block in the sidebar below the page entries. */
  sidebar?: { order: number; element: ComponentType }
  /** A section of the Settings window (left menu entry and its content). */
  settingsSection?: {
    id: string
    label: string
    icon: LucideIcon
    order: number
    element: ComponentType
    /** Whether the section is listed right now (Account: only when sign-in is built in). */
    shown?: () => boolean
  }
  /** Mounted once for the app's whole life: dialogs, shortcuts, the engine's requests. */
  root?: ComponentType
}
