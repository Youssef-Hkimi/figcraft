// StudCraft Beta's interface: prototype v4's shell around the registered features, on FigCraft's
// engine (everything goes through bridge.ts).

import { HashRouter, Navigate, Route, Routes } from "react-router-dom"
import { MotionConfig } from "motion/react"

import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import { pages, setFeatures } from "@/app/features"
import { AppShell } from "@/app/shell"
import { start } from "@/app/store"
import { registry } from "@/features/registry"

setFeatures(registry)
start()

export function App() {
  const routes = [...pages("file"), ...pages("app")]
  return (
    <MotionConfig reducedMotion="user">
      <TooltipProvider>
        <HashRouter>
          <Routes>
            <Route element={<AppShell />}>
              <Route index element={<Navigate to="/home" replace />} />
              {routes.map((p) => (
                <Route key={p.path} path={p.path} element={<p.element />} />
              ))}
              <Route path="*" element={<Navigate to="/home" replace />} />
            </Route>
          </Routes>
        </HashRouter>
        <Toaster position="bottom-right" />
      </TooltipProvider>
    </MotionConfig>
  )
}

export default App
