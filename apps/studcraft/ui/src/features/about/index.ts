// About: the version and the open-source licenses (an About page until Settings exists).

import { Info } from "lucide-react"

import type { Feature } from "@/app/feature"
import { AboutPage } from "./AboutPage"
import { AboutRoot } from "./AboutRoot"

export const about: Feature = {
  id: "about",
  page: { path: "/about", label: "About", icon: Info, place: "app", order: 90, element: AboutPage },
  root: AboutRoot,
}
