// The file's pages above its layers: click shows a page (`page.select`), + adds one (`page.add`),
// a double-click renames it (`page.rename`). Delete, duplicate and reorder come with the
// right-click menu.

import { useEffect, useState } from "react"
import { ChevronRight, Plus } from "@/components/icons"

import type { PageEntry } from "@/bridge"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { loop, useApp } from "@/app/store"
import { cn } from "@/lib/utils"
import { toast } from "sonner"

export function PagesSection() {
  const engine = useApp((s) => s.engine)
  const revision = useApp((s) => s.revision)
  const page = useApp((s) => s.file?.page)
  const uid = useApp((s) => s.file?.uid)
  const [pages, setPages] = useState<PageEntry[]>([])
  const [open, setOpen] = useState(true)
  const [renaming, setRenaming] = useState<string | null>(null)

  useEffect(() => {
    if (!engine || uid === undefined) return
    let live = true
    engine
      .pages()
      .then((p) => live && setPages(p))
      .catch(() => {})
    return () => {
      live = false
    }
  }, [engine, revision, page, uid])

  const act = async (id: string, params: Record<string, unknown>) => {
    if (!engine) return
    try {
      await engine.run(id, params)
    } catch (e) {
      toast.error(String(e))
    }
    loop.kick()
  }

  return (
    <div className="border-b">
      <div className="flex h-9 items-center gap-1 pr-1.5 pl-2">
        <button
          type="button"
          className="flex min-w-0 flex-1 items-center gap-1 text-xs font-medium text-muted-foreground hover:text-foreground"
          aria-expanded={open}
          onClick={() => setOpen((o) => !o)}
        >
          <ChevronRight className={cn("size-(--icon-dense) transition-transform duration-200", open && "rotate-90")} />
          Pages
        </button>
        <Button variant="ghost" size="icon-sm" aria-label="Add page" title="Add page" onClick={() => void act("page.add", {})}>
          <Plus />
        </Button>
      </div>
      {open && (
        <ul className="max-h-40 overflow-y-auto px-1.5 pb-1.5" aria-label="Pages">
          {pages.map((p) => {
            const id = String(p.id)
            if (p.divider) return <li key={id} className="mx-2 my-1.5 h-px bg-border" role="separator" />
            return (
              <li key={id}>
                {renaming === id ? (
                  <Input
                    autoFocus
                    defaultValue={p.name}
                    aria-label="Page name"
                    className="h-7 text-sm"
                    onFocus={(e) => e.currentTarget.select()}
                    onBlur={(e) => {
                      const v = e.currentTarget.value.trim()
                      if (v && v !== p.name) void act("page.rename", { id: p.id, name: v })
                      setRenaming(null)
                    }}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") e.currentTarget.blur()
                      if (e.key === "Escape") setRenaming(null)
                    }}
                  />
                ) : (
                  <button
                    type="button"
                    aria-current={p.current ? "page" : undefined}
                    className={cn("flex h-7 w-full items-center rounded-lg px-2 text-left text-sm", p.current ? "bg-muted font-medium" : "text-muted-foreground hover:bg-muted hover:text-foreground")}
                    onClick={() => !p.current && void act("page.select", { id: p.id })}
                    onDoubleClick={() => setRenaming(id)}
                    title="Double-click to rename"
                  >
                    <span className="truncate">{p.name}</span>
                  </button>
                )}
              </li>
            )
          })}
        </ul>
      )}
    </div>
  )
}
