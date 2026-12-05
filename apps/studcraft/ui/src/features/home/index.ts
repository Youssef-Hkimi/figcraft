// Home: start or open a file; the open, recent and example files; agents; the newest screens.

import { House } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { HomePage } from "./HomePage"

export const home: Feature = {
  id: "home",
  page: { path: "/home", label: "Home", icon: House, place: "file", order: 0, element: HomePage },
}
