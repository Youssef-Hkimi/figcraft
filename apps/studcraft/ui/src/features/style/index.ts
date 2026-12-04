// Style: the open file's styles and variables, and its style description.

import { Palette } from "lucide-react"

import type { Feature } from "@/app/feature"
import { StylePage } from "./StylePage"

export const style: Feature = {
  id: "style",
  page: { path: "/style", label: "Style", icon: Palette, place: "file", order: 30, element: StylePage },
}
