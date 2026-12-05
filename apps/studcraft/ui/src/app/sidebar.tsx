// The sidebar (prototype v4's): the mark, New file and Open, the open file's pages (Home, Canvas,
// Gallery, Style), what features add below them (the Files list) and the app's pages at the foot.

import { Link, useLocation } from "react-router-dom"
import { FolderOpen, Plus } from "@/components/icons"

import { BrandMark } from "@/components/brand-mark"
import { Badge } from "@/components/ui/badge"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarSeparator,
} from "@/components/ui/sidebar"
import { pages, slot } from "@/app/features"
import { newFile, openFile } from "@/app/files"
import { useApp } from "@/app/store"
import { cn } from "@/lib/utils"

const LABEL = "text-[11px] font-semibold tracking-wider uppercase"

export function AppSidebar() {
  const { pathname } = useLocation()
  const name = useApp((s) => s.file?.name ?? null)
  const unsaved = useApp((s) => s.file?.unsaved ?? false)

  return (
    <Sidebar>
      <SidebarHeader>
        <div className="flex items-center gap-2 px-2 pt-1.5">
          <BrandMark className="size-6" />
          <span className="font-semibold">StudCraft</span>
          <Badge variant="outline" className="ml-auto">
            beta
          </Badge>
        </div>
        <SidebarMenu className="mt-2">
          <SidebarMenuItem>
            <SidebarMenuButton onClick={() => void newFile()}>
              <Plus />
              <span>New file</span>
            </SidebarMenuButton>
          </SidebarMenuItem>
          <SidebarMenuItem>
            <SidebarMenuButton onClick={() => void openFile()}>
              <FolderOpen />
              <span>Open…</span>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel className={cn(LABEL, "gap-2")}>
            <span className="truncate">{name ?? "No file open"}</span>
            {unsaved && <span className="size-1.5 shrink-0 rounded-full bg-sidebar-foreground/60" aria-label="Unsaved changes" />}
          </SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu>
              {pages("file").map((p) => (
                <SidebarMenuItem key={p.path}>
                  <SidebarMenuButton isActive={pathname === p.path} render={<Link to={p.path} />}>
                    <p.icon />
                    <span>{p.label}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
        <SidebarSeparator className="mx-3" />
        {slot("sidebar").map(({ id, element: Part }) => (
          <Part key={id} />
        ))}
      </SidebarContent>
      <SidebarFooter>
        <SidebarMenu>
          {pages("app").map((p) => (
            <SidebarMenuItem key={p.path}>
              <SidebarMenuButton isActive={pathname === p.path} render={<Link to={p.path} />}>
                <p.icon />
                <span>{p.label}</span>
              </SidebarMenuButton>
            </SidebarMenuItem>
          ))}
        </SidebarMenu>
      </SidebarFooter>
    </Sidebar>
  )
}
