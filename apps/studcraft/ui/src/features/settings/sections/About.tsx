// About: StudCraft's logo, name, version, one line on what it does, and its website, support and
// privacy policy pages (Settings → About). Only StudCraft is shown here.

import { useEffect, useState } from "react"
import { toast } from "sonner"

import { ping } from "@/bridge"
import { LINKS } from "@/app/links"
import { getState } from "@/app/store"
import { BrandMark } from "@/components/brand-mark"
import { ExternalLink, Globe, LifeBuoy, ShieldCheck, type LucideIcon } from "@/components/icons"
import { Skeleton } from "@/components/ui/skeleton"
import { SectionTitle } from "../parts"

function useVersion() {
  const [version, setVersion] = useState<string | null | undefined>(undefined)
  useEffect(() => {
    ping()
      .then((v) => setVersion(v.replace(/^StudCraft Beta\s*/, "") || v))
      .catch(() => setVersion(null))
  }, [])
  return version
}

async function open(url: string) {
  try {
    await getState().engine?.openLink(url)
  } catch (e) {
    toast.error("The page didn't open", { description: String(e) })
  }
}

const PAGES: { label: string; url: string; icon: LucideIcon }[] = [
  { label: "Website", url: LINKS.website, icon: Globe },
  { label: "Support", url: LINKS.support, icon: LifeBuoy },
  { label: "Privacy policy", url: LINKS.privacy, icon: ShieldCheck },
]

export function About() {
  const version = useVersion()
  return (
    <div className="flex flex-col gap-8">
      <SectionTitle title="About" text="The version of StudCraft on this computer." />
      <section className="flex items-center gap-5 rounded-2xl border bg-card p-6">
        <BrandMark className="size-14" />
        <div className="min-w-0 flex flex-col gap-1">
          <h2 className="text-xl font-semibold tracking-tight">StudCraft</h2>
          <div className="text-sm text-muted-foreground">
            {version === undefined ? <Skeleton className="inline-block h-4 w-24 align-middle" /> : version ? `Version ${version} (beta)` : "Beta"}
          </div>
          <p className="text-sm">Design Roblox game screens on a real canvas, with an AI agent that builds them for you.</p>
        </div>
      </section>
      <nav aria-label="StudCraft pages" className="divide-y rounded-2xl border bg-card">
        {PAGES.map((p) => (
          <button
            key={p.label}
            type="button"
            onClick={() => void open(p.url)}
            className="flex h-14 w-full items-center gap-3 px-5 text-left text-sm font-medium transition-colors outline-none first:rounded-t-2xl last:rounded-b-2xl hover:bg-accent focus-visible:ring-3 focus-visible:ring-ring/30"
          >
            <p.icon className="size-(--icon) text-muted-foreground" />
            <span className="flex-1">{p.label}</span>
            <ExternalLink className="size-(--icon) text-muted-foreground" aria-hidden />
          </button>
        ))}
      </nav>
    </div>
  )
}
