// The top bar's View | Edit switch (prototype v4's). In View the engine refuses the person's edits
// (`view_mode.rs`, FigCraft's own read-only gate): selecting, inspecting and exporting still work,
// and agents work in either. Edit is the default; no key, as E is the Ellipse tool.

import { Eye, Pencil } from "@/components/icons"

import { loop, useApp } from "@/app/store"
import { cn } from "@/lib/utils"

function set(on: boolean) {
  loop.push({ t: "view", on })
  loop.kick()
}

export function ViewToggle() {
  const file = useApp((s) => s.file !== null)
  const view = useApp((s) => s.view)
  if (!file) return null
  const option = (on: boolean, label: string, Icon: typeof Eye, hint: string) => (
    <button
      type="button"
      role="radio"
      aria-checked={view === on}
      title={hint}
      onClick={() => set(on)}
      className={cn(
        "flex h-7 items-center gap-1.5 rounded-lg px-2.5 text-sm font-medium outline-none focus-visible:ring-3 focus-visible:ring-ring/30",
        view === on ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
      )}
    >
      <Icon className="size-(--icon)" />
      {label}
    </button>
  )
  return (
    <div role="radiogroup" aria-label="Mode" className="flex items-center rounded-xl bg-muted p-0.5">
      {option(true, "View", Eye, "Look without changing anything")}
      {option(false, "Edit", Pencil, "Change the design")}
    </div>
  )
}
