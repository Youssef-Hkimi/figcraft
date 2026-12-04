// An empty page or panel that says plainly what will be there (nothing is pretended to work).

import type { LucideIcon } from "lucide-react"

import { PageMotion } from "@/components/page-motion"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"

export function ComingLater({ icon: Icon, title, text }: { icon: LucideIcon; title: string; text: string }) {
  return (
    <PageMotion className="grid flex-1 place-items-center p-6">
      <Empty className="max-w-md rounded-3xl border border-dashed">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Icon />
          </EmptyMedia>
          <EmptyTitle>{title}</EmptyTitle>
          <EmptyDescription>{text}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    </PageMotion>
  )
}
