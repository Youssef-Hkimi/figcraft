// The engine's About request (Help ▸ About, the Actions palette) shows the About page.

import { useEffect } from "react"

import { go } from "@/app/nav"
import { onUiRequest } from "@/app/store"

export function AboutRoot() {
  useEffect(() => onUiRequest("dialog.about", () => go("/about")), [])
  return null
}
