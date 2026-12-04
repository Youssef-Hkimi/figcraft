// The Settings window: a menu of sections on the left, the chosen one on the right. Features add
// sections through `settingsSection` (Icon packs); `?s=<id>` opens one (Help ▸ About → `?s=about`).

import { useEffect, useState } from "react"
import { useSearchParams } from "react-router-dom"
import { AnimatePresence, motion } from "motion/react"
import { HardDrive, Info, RefreshCw, Bot, SlidersHorizontal, UserRound, type LucideIcon } from "lucide-react"
import type { ComponentType } from "react"

import { settingsSections } from "@/app/features"
import { loadSettings, useSettings } from "@/app/settings"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { spring } from "@/lib/motion"
import { cn } from "@/lib/utils"
import { About } from "./sections/About"
import { Account } from "./sections/Account"
import { Agents } from "./sections/Agents"
import { Files } from "./sections/Files"
import { General } from "./sections/General"
import { Updates } from "./sections/Updates"

interface Section {
  id: string
  label: string
  icon: LucideIcon
  order: number
  element: ComponentType
  soon?: boolean
}

const OWN: Section[] = [
  { id: "general", label: "General", icon: SlidersHorizontal, order: 10, element: General },
  { id: "account", label: "Account", icon: UserRound, order: 15, element: Account, soon: true },
  { id: "files", label: "Files and storage", icon: HardDrive, order: 20, element: Files },
  { id: "agents", label: "Agents", icon: Bot, order: 40, element: Agents },
  { id: "updates", label: "Updates", icon: RefreshCw, order: 50, element: Updates },
  { id: "about", label: "About", icon: Info, order: 90, element: About },
]

function sections(): Section[] {
  return [...OWN, ...settingsSections()].sort((a, b) => a.order - b.order)
}

/** The settings read from disk: `null` while reading, `false` when they couldn't be read. */
function useLoaded() {
  const ready = useSettings(() => true)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    if (!ready) void loadSettings().then((s) => setFailed(!s))
  }, [ready])
  return ready ? true : failed ? false : null
}

export function SettingsPage() {
  const [params, setParams] = useSearchParams()
  const list = sections()
  const active = list.find((s) => s.id === params.get("s")) ?? list[0]
  const loaded = useLoaded()

  return (
    <div className="flex min-h-0 flex-1">
      <nav aria-label="Settings sections" className="w-60 shrink-0 space-y-1 overflow-y-auto border-r px-3 py-6">
        <h1 className="px-3 pb-3 text-lg font-semibold tracking-tight">Settings</h1>
        {list.map((s) => (
          <button
            key={s.id}
            type="button"
            aria-current={s.id === active.id ? "page" : undefined}
            onClick={() => setParams({ s: s.id }, { replace: true })}
            className={cn(
              "flex w-full items-center gap-3 rounded-lg px-3 py-2 text-left text-sm transition-colors outline-none hover:bg-accent focus-visible:ring-3 focus-visible:ring-ring/30",
              s.id === active.id ? "bg-accent font-medium text-accent-foreground" : "text-muted-foreground"
            )}
          >
            <s.icon className="size-4 shrink-0" />
            <span className="flex-1 truncate">{s.label}</span>
            {s.soon && (
              <Badge variant="outline" className="text-[11px]">
                Soon
              </Badge>
            )}
          </button>
        ))}
      </nav>
      <div className="min-w-0 flex-1 overflow-y-auto">
        <div className="mx-auto w-full max-w-3xl px-8 pt-8 pb-16">
          {loaded === null ? (
            <Loading />
          ) : loaded === false ? (
            <Failed />
          ) : (
            <AnimatePresence mode="wait" initial={false}>
              <motion.div key={active.id} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={spring}>
                <active.element />
              </motion.div>
            </AnimatePresence>
          )}
        </div>
      </div>
    </div>
  )
}

function Loading() {
  return (
    <div className="space-y-6" aria-busy="true" aria-label="Loading settings">
      <Skeleton className="h-7 w-48" />
      <Skeleton className="h-4 w-80" />
      <Skeleton className="h-36 w-full rounded-2xl" />
      <Skeleton className="h-24 w-full rounded-2xl" />
    </div>
  )
}

function Failed() {
  return (
    <div className="space-y-3 rounded-2xl border border-destructive/40 bg-destructive/5 p-6">
      <p className="text-sm font-medium">Your settings couldn't be read.</p>
      <p className="text-sm text-muted-foreground">StudCraft is using its defaults for now. Try again, or restart StudCraft.</p>
      <Button variant="outline" size="sm" onClick={() => window.location.reload()}>
        Try again
      </Button>
    </div>
  )
}
