// Account: signing in arrives in a later step; this says so plainly.

import { UserRound } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { SectionTitle } from "../parts"

export function Account() {
  return (
    <div className="space-y-8">
      <SectionTitle title="Account" text="Your StudCraft account." />
      <Empty className="rounded-2xl border border-dashed py-14">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <UserRound />
          </EmptyMedia>
          <EmptyTitle className="flex items-center gap-2">
            Sign in <Badge variant="secondary">Coming soon</Badge>
          </EmptyTitle>
          <EmptyDescription>Signing in with Google to keep your projects and settings with you arrives in a later update.</EmptyDescription>
        </EmptyHeader>
      </Empty>
    </div>
  )
}
