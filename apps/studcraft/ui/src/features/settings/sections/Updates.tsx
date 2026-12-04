// Updates: the version, a check (simulated until updates are connected) and the auto-update switch.

import { useEffect, useState } from "react"
import { CheckCircle2, Loader2, RefreshCw } from "lucide-react"
import { AnimatePresence, motion } from "motion/react"

import { ping } from "@/bridge"
import { setSettings, useSettings } from "@/app/settings"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import { fadeUp } from "@/lib/motion"
import { Group, Row, SectionTitle } from "../parts"

type Check = { state: "idle" } | { state: "checking" } | { state: "done"; at: Date }

export function Updates() {
  const autoUpdate = useSettings((s) => s.autoUpdate)
  const [version, setVersion] = useState<string | null>(null)
  const [check, setCheck] = useState<Check>({ state: "idle" })

  useEffect(() => {
    ping()
      .then((v) => setVersion(v.replace(/^StudCraft Beta\s*/, "") || v))
      .catch(() => setVersion("unknown"))
  }, [])

  function checkNow() {
    setCheck({ state: "checking" })
    // Simulated: there is no update server yet, so this always finds the version installed.
    window.setTimeout(() => setCheck({ state: "done", at: new Date() }), 1200)
  }

  return (
    <div className="space-y-8">
      <SectionTitle title="Updates" text="Keep StudCraft up to date." />
      <Group>
        <Row title="Current version" text="StudCraft Beta">
          {version ? <span className="font-mono text-sm tabular-nums">{version}</span> : <Skeleton className="h-5 w-14" />}
        </Row>
        <Row
          title="Check for updates"
          text={
            <span className="flex flex-wrap items-center gap-2">
              <Badge variant="outline">Simulated</Badge>
              Updates aren't connected yet: this check only shows how it will work.
            </span>
          }
        >
          <Button variant="outline" size="sm" disabled={check.state === "checking"} onClick={checkNow}>
            {check.state === "checking" ? <Loader2 className="animate-spin" /> : <RefreshCw />}
            {check.state === "checking" ? "Checking…" : "Check for updates"}
          </Button>
        </Row>
        <AnimatePresence initial={false}>
          {check.state === "done" && (
            <motion.div {...fadeUp} className="flex items-center gap-2 px-5 py-3 text-sm">
              <CheckCircle2 className="size-4 text-primary" />
              You have the latest version (simulated check at {check.at.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}).
            </motion.div>
          )}
        </AnimatePresence>
        <Row htmlFor="auto-update" title="Update automatically" text="Download and install new versions by themselves, once updates are connected.">
          <Switch id="auto-update" checked={autoUpdate ?? false} disabled={autoUpdate === null} onCheckedChange={(on) => void setSettings({ autoUpdate: on })} />
        </Row>
      </Group>
    </div>
  )
}
