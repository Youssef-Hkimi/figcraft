// Connections: agents in StudCraft, set up in Claude Code or Codex, and what they know.

import { Plug } from "@/components/icons"

import type { Feature } from "@/app/feature"
import { ConnectionsPage } from "./ConnectionsPage"

export const connections: Feature = {
  id: "connections",
  page: { path: "/connections", label: "Connections", icon: Plug, place: "app", order: 0, element: ConnectionsPage },
}
