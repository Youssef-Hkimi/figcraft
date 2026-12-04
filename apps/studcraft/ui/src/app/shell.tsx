// The window's frame (prototype v4's AppShell): sidebar, top bar and the page, plus what every
// feature keeps mounted (dialogs, shortcuts, the engine's requests).

import { useEffect } from "react"
import { Outlet, useNavigate } from "react-router-dom"

import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { features } from "@/app/features"
import { setNavigator } from "@/app/nav"
import { AppSidebar } from "./sidebar"
import { TopBar } from "./top-bar"

export function AppShell() {
  const navigate = useNavigate()
  useEffect(() => setNavigator((path) => navigate(path)), [navigate])

  return (
    <SidebarProvider className="h-svh overflow-hidden">
      <AppSidebar />
      <SidebarInset className="min-h-0 min-w-0">
        <TopBar />
        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto" id="main-scroll">
          <Outlet />
        </div>
      </SidebarInset>
      {features().map((f) => f.root && <f.root key={f.id} />)}
    </SidebarProvider>
  )
}
