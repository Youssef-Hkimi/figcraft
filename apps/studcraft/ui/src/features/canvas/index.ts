// The Canvas page: FigCraft's canvas from step 1 (picture, overlays, input to the engine's tools)
// between the panels other features add.

import { Frame } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { CanvasPage } from "./CanvasPage"

export const canvas: Feature = {
  id: "canvas",
  page: { path: "/canvas", label: "Canvas", icon: Frame, place: "file", order: 10, element: CanvasPage },
}
