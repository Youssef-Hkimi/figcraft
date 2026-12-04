// The top bar (prototype v4's): the sidebar toggle, the open file's name and the page, and what
// features add on the right (Save).

import { useLocation } from "react-router-dom"

import { Badge } from "@/components/ui/badge"
import { Separator } from "@/components/ui/separator"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { pages, slot } from "@/app/features"
import { useApp } from "@/app/store"

export function TopBar() {
  const { pathname } = useLocation()
  const name = useApp((s) => s.file?.name ?? null)
  const unsaved = useApp((s) => s.file?.unsaved ?? false)
  const appPage = pages("app").find((p) => p.path === pathname)
  const filePage = pages("file").find((p) => p.path === pathname)

  return (
    <header className="sticky top-0 z-20 flex h-14 shrink-0 items-center gap-3 border-b bg-background/90 px-4 backdrop-blur">
      <SidebarTrigger className="-ml-1" />
      <Separator orientation="vertical" className="h-5" />
      <div className="flex min-w-0 items-center gap-2">
        <h1 className="truncate text-sm font-semibold">{appPage ? appPage.label : (name ?? "StudCraft Beta")}</h1>
        {!appPage && unsaved && <Badge variant="secondary">Unsaved</Badge>}
        {!appPage && filePage && name && <span className="truncate text-sm text-muted-foreground">{filePage.label}</span>}
      </div>
      <div className="ml-auto flex items-center gap-2">
        {slot("topBar").map(({ id, element: Part }) => (
          <Part key={id} />
        ))}
      </div>
    </header>
  )
}
