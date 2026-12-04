// Connections: an empty page for now (prototype v4's Connections comes in step 8).

import { Plug } from "lucide-react"

import { ComingLater } from "@/components/coming-later"

export function ConnectionsPage() {
  return <ComingLater icon={Plug} title="Connections" text="The AI agents you build with (Claude, Codex and others) will connect here. Not built yet: it comes with the StudCraft features." />
}
