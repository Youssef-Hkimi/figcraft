// What the window knows about agents (`agents.rs`), shared by the Connections page and Home: the
// status, asked for again every few seconds while a page shows it, and the instructions to copy.

import { useEffect, useState } from "react"
import { toast } from "sonner"

import type { AgentsStatus } from "@/bridge"
import { getState } from "@/app/store"

/** The agents status, refreshed every 3 seconds while mounted. */
export function useAgentsStatus(): [AgentsStatus | null, (s: AgentsStatus) => void] {
  const [status, setStatus] = useState<AgentsStatus | null>(null)
  useEffect(() => {
    let live = true
    const ask = () =>
      void getState()
        .engine?.agentsStatus()
        .then((s) => live && setStatus(s))
        .catch(() => {})
    ask()
    const timer = setInterval(ask, 3000)
    return () => {
      live = false
      clearInterval(timer)
    }
  }, [])
  return [status, setStatus]
}

/** "just now", "5 min ago", "2 h ago", "3 days ago". */
export function ago(secs: number | null): string {
  if (secs === null) return "never"
  const d = Math.max(0, Date.now() / 1000 - secs)
  if (d < 45) return "just now"
  if (d < 3600) return `${Math.round(d / 60)} min ago`
  if (d < 86400) return `${Math.round(d / 3600)} h ago`
  return `${Math.round(d / 86400)} days ago`
}

/** Copy what an agent should read first (`studcraft.agent.instructions`). */
export async function copyInstructions() {
  try {
    const i = await getState().engine?.instructions()
    if (!i) return
    await navigator.clipboard.writeText(i.text)
    toast("Instructions copied: paste them to your agent")
  } catch (e) {
    toast.error(String(e))
  }
}

export async function copyText(text: string, said: string) {
  try {
    await navigator.clipboard.writeText(text)
    toast(said)
  } catch (e) {
    toast.error(String(e))
  }
}
