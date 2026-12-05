// Full-colour brand logos (agent apps, Google) on a white tile, so dark logos read in both themes.
// The pictures come from `brand-logos.ts` (generated, bundled: nothing is fetched online).

import { Icon, addCollection } from "@iconify/react"
import { Bot } from "@/components/icons"

import { cn } from "@/lib/utils"
import { BRAND_LOGOS } from "./brand-logos"

addCollection(BRAND_LOGOS)

/** App or brand id → its logo. Claude's desktop app and Claude Code share Claude's mark. */
const LOGOS: Record<string, string> = {
  claude: "logos:claude-icon",
  "claude-desktop": "logos:claude-icon",
  codex: "logos:codex",
  cursor: "logos:cursor-icon",
  google: "logos:google-icon",
}

export function hasBrandLogo(id: string): boolean {
  return id in LOGOS
}

/** The brand's logo alone, at the size `className` gives it. */
export function BrandMark({ id, className }: { id: string; className?: string }) {
  const name = LOGOS[id]
  return name ? <Icon icon={name} className={cn("size-5", className)} aria-hidden /> : <Bot className={cn("size-5", className)} aria-hidden />
}

/** The logo on a white rounded tile with a border, like an app icon. */
export function BrandLogo({ id, size = "md", className }: { id: string; size?: "sm" | "md" | "lg"; className?: string }) {
  const tile = { sm: "size-9 rounded-lg", md: "size-10 rounded-xl", lg: "size-12 rounded-2xl" }[size]
  const mark = { sm: "size-5", md: "size-5", lg: "size-6" }[size]
  return (
    <span className={cn("grid shrink-0 place-items-center border border-black/10 bg-white", tile, className)}>
      <BrandMark id={id} className={hasBrandLogo(id) ? mark : cn(mark, "text-neutral-700")} />
    </span>
  )
}
