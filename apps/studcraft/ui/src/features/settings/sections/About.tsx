// About: what StudCraft is and the open-source projects it is built with (Settings → About).

import { useEffect, useState } from "react"
import { FolderOpen } from "@/components/icons"
import { toast } from "sonner"

import { ping } from "@/bridge"
import { getState } from "@/app/store"
import { BrandMark } from "@/components/brand-mark"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { OTHERS, PROJECTS } from "../licenses"
import { SectionTitle } from "../parts"

function useVersion() {
  const [version, setVersion] = useState<string | null>(null)
  useEffect(() => {
    ping()
      .then(setVersion)
      .catch(() => setVersion(null))
  }, [])
  return version
}

async function showLicenseFiles() {
  try {
    await getState().engine?.openFolder("licenses")
  } catch (e) {
    toast.error("Couldn't open the license files", { description: String(e) })
  }
}

export function About() {
  const version = useVersion()
  return (
    <div className="space-y-8">
      <SectionTitle title="About" text="The version of StudCraft and what it is built with." />
      <section className="flex items-center gap-4 rounded-2xl border bg-card p-5">
        <BrandMark className="size-12" />
        <div className="min-w-0">
          <h2 className="text-lg font-semibold">StudCraft</h2>
          <p className="text-sm text-muted-foreground">{version ?? "StudCraft Beta"}</p>
          <p className="mt-1 text-sm text-muted-foreground">Design Roblox interfaces on a real design canvas, with your AI agent.</p>
        </div>
      </section>

      <section className="space-y-3" aria-labelledby="open-source-licenses">
        <div className="flex flex-wrap items-end justify-between gap-2">
          <div>
            <h2 id="open-source-licenses" className="text-sm font-semibold">
              Open-source licenses
            </h2>
            <p className="text-sm text-muted-foreground">StudCraft is built with these open-source projects. Thank you to everyone who made them.</p>
          </div>
          <Button variant="outline" size="sm" onClick={() => void showLicenseFiles()}>
            <FolderOpen />
            Show license files
          </Button>
        </div>
        <ul className="divide-y rounded-2xl border bg-card">
          {PROJECTS.map((p) => (
            <li key={p.name} className="flex flex-wrap items-start justify-between gap-x-4 gap-y-1 px-4 py-3">
              <div className="min-w-0">
                <p className="text-sm font-medium">{p.name}</p>
                <p className="text-sm text-muted-foreground">{p.use}</p>
                {p.copyright && <p className="text-xs text-muted-foreground">{p.copyright}</p>}
              </div>
              <Badge variant="secondary">{p.license}</Badge>
            </li>
          ))}
        </ul>
        <p className="text-sm text-muted-foreground">{OTHERS}</p>
      </section>
    </div>
  )
}
