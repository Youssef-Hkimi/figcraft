// Gallery: the open file's screens and components.

import { Images } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { GalleryPage } from "./GalleryPage"

export const gallery: Feature = {
  id: "gallery",
  page: { path: "/gallery", label: "Gallery", icon: Images, place: "file", order: 20, element: GalleryPage },
}
