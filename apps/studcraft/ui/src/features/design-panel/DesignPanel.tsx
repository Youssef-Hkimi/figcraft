// The design panel's place on the Canvas page (prototype v4's inspector width). Its sections are
// rebuilt from FigCraft's one by one in step 5; until then it says so.

import { SlidersHorizontal } from "lucide-react"

import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"

export function DesignPanel() {
  return (
    <aside className="flex w-80 shrink-0 flex-col border-l bg-background" aria-label="Design">
      <div className="flex items-center gap-2 border-b px-3 py-2.5">
        <SlidersHorizontal className="size-4 text-muted-foreground" />
        <h2 className="text-sm font-medium">Design</h2>
      </div>
      <div className="grid flex-1 place-items-center p-4">
        <Empty className="border-0 p-0">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <SlidersHorizontal />
            </EmptyMedia>
            <EmptyTitle>Not built yet</EmptyTitle>
            <EmptyDescription>Position, layout, fill, stroke and effects come here next, matching FigCraft's design panel.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      </div>
    </aside>
  )
}
