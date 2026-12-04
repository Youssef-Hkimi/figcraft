// About: a page at the sidebar's foot until Settings exists, then its About section.

import { PageMotion } from "@/components/page-motion"
import { AboutSection } from "./AboutSection"

export function AboutPage() {
  return (
    <PageMotion className="mx-auto w-full max-w-4xl space-y-8 px-6 pt-8 pb-12">
      <header>
        <h1 className="text-2xl font-semibold tracking-tight">About</h1>
        <p className="mt-1 text-sm text-muted-foreground">The version of StudCraft and what it is built with.</p>
      </header>
      <AboutSection />
    </PageMotion>
  )
}
