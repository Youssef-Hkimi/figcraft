// Connections (empty for now).

import { Plug } from "lucide-react"

import type { Feature } from "@/app/feature"
import { ConnectionsPage } from "./ConnectionsPage"

export const connections: Feature = {
  id: "connections",
  page: { path: "/connections", label: "Connections", icon: Plug, place: "app", order: 0, element: ConnectionsPage },
}
