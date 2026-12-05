// The registered features, handed over once at start-up (`src/features/registry.ts`), so the shell
// and the Canvas page can place what each one adds without importing the list themselves.

import type { ComponentType } from "react"

import type { Feature } from "./feature"

let list: Feature[] = []

export function setFeatures(features: Feature[]) {
  list = features
}

export function features(): Feature[] {
  return list
}

/** The features' pages, in order. */
export function pages(place: "file" | "app") {
  return list.flatMap((f) => (f.page && f.page.place === place ? [f.page] : [])).sort((a, b) => a.order - b.order)
}

type Slot = "canvasPanel" | "canvasOverlay" | "topBar" | "sidebar" | "designSection"

/** What the features add to one place, in order (`side` for the Canvas page's panels). */
export function slot(kind: Slot, side?: "left" | "right"): { id: string; element: ComponentType }[] {
  return list
    .flatMap((f) => {
      const s = f[kind]
      if (!s || (kind === "canvasPanel" && side && (s as { side: string }).side !== side)) return []
      return [{ id: f.id, order: s.order, element: s.element }]
    })
    .sort((a, b) => a.order - b.order)
}

/** The Settings window's sections that features add, in order. */
export function settingsSections() {
  return list.flatMap((f) => (f.settingsSection && (f.settingsSection.shown?.() ?? true) ? [f.settingsSection] : [])).sort((a, b) => a.order - b.order)
}
