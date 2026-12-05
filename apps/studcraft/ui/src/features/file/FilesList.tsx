// The sidebar's Files group (prototype v4's Projects list): the open files first, then the recent
// ones, with a find field. A click shows an open file or opens a recent one; × closes an open file.

import { useState } from "react"
import { AnimatePresence, motion } from "motion/react"
import { ChevronRight, File, FileX, Search, X } from "@/components/icons"

import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarInput,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar"
import { spring } from "@/lib/motion"
import { cn } from "@/lib/utils"
import { closeFile, openRecent, switchTo, useFiles } from "@/app/files"

const LABEL = "text-xs font-semibold tracking-wider uppercase"

export function FilesList() {
  const { open, recent } = useFiles()
  const [listOpen, setListOpen] = useState(true)
  const [query, setQuery] = useState("")
  const q = query.trim().toLowerCase()
  const match = (name: string) => !q || name.toLowerCase().includes(q)
  const shownOpen = open.filter((f) => match(f.name))
  const shownRecent = recent.filter((f) => match(f.name))
  const total = open.length + recent.length

  return (
    <SidebarGroup>
      <SidebarGroupLabel
        className={cn(LABEL, "cursor-pointer gap-1.5 hover:text-sidebar-foreground")}
        render={<button type="button" aria-expanded={listOpen} onClick={() => setListOpen((o) => !o)} />}
      >
        <ChevronRight className={cn("size-(--icon)! transition-transform duration-200", listOpen && "rotate-90")} />
        Files
        <span className="ml-auto font-medium tabular-nums">{total}</span>
      </SidebarGroupLabel>
      <AnimatePresence initial={false}>
        {listOpen && (
          <motion.div
            key="list"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={spring}
            className="overflow-hidden"
          >
            <SidebarGroupContent className="flex flex-col gap-1 pt-1">
              <div className="relative px-0.5 pb-1">
                <Search className="pointer-events-none absolute top-1/2 left-3 size-(--icon) -translate-y-[calc(50%+2px)] text-muted-foreground" />
                <SidebarInput
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => e.key === "Escape" && setQuery("")}
                  placeholder="Find a file"
                  aria-label="Find a file"
                  className="pl-8"
                />
              </div>
              <SidebarMenu>
                {shownOpen.map((f) => (
                  <SidebarMenuItem key={`open-${f.id}`}>
                    <SidebarMenuButton
                      className={cn(f.active ? "font-medium text-sidebar-foreground" : "text-sidebar-foreground/75")}
                      aria-current={f.active ? "true" : undefined}
                      title={f.path ?? "Not saved yet"}
                      onClick={() => switchTo(f.index)}
                    >
                      <File />
                      <span className="truncate">{f.name}</span>
                      {f.dirty ? (
                        <span className="ml-auto size-1.5 shrink-0 rounded-full bg-sidebar-foreground" aria-label="Unsaved changes" />
                      ) : (
                        f.active && <span className="ml-auto size-1.5 shrink-0 rounded-full bg-sidebar-foreground/40" aria-hidden="true" />
                      )}
                    </SidebarMenuButton>
                    <SidebarMenuAction showOnHover aria-label={`Close ${f.name}`} title="Close" onClick={() => closeFile(f.index)}>
                      <X />
                    </SidebarMenuAction>
                  </SidebarMenuItem>
                ))}
                {shownRecent.map((f) => (
                  <SidebarMenuItem key={`recent-${f.path}`}>
                    <SidebarMenuButton className="text-sidebar-foreground/60" title={f.exists ? f.path : `${f.path} (file not found)`} onClick={() => openRecent(f.path)}>
                      {f.exists ? <File /> : <FileX />}
                      <span className="truncate">{f.name}</span>
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
                {shownOpen.length + shownRecent.length === 0 && (
                  <li className="px-2 py-1.5 text-xs text-muted-foreground">{total ? `No file called "${query.trim()}"` : "No files yet"}</li>
                )}
              </SidebarMenu>
            </SidebarGroupContent>
          </motion.div>
        )}
      </AnimatePresence>
    </SidebarGroup>
  )
}
