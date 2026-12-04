// Mounted for the app's whole life: reads the settings at start, applies the theme, saves by itself
// when Autosave is on, and answers the engine's About request (Help ▸ About) with Settings → About.

import { useEffect } from "react"
import { toast } from "sonner"

import { go } from "@/app/nav"
import { loadSettings, useSettings } from "@/app/settings"
import { filesChanged, getState, onUiRequest, useApp } from "@/app/store"
import { useTheme } from "@/components/theme-provider"

/** How long after the last change Autosave waits. */
const AUTOSAVE_AFTER_MS = 4000

export function SettingsRoot() {
  const engine = useApp((s) => s.engine)
  useEffect(() => {
    if (engine) void loadSettings()
  }, [engine])
  useEffect(() => onUiRequest("dialog.about", () => go("/settings?s=about")), [])
  useThemeFromSettings()
  useAutosave()
  return null
}

function useThemeFromSettings() {
  const wanted = useSettings((s) => s.theme)
  const { theme, setTheme } = useTheme()
  useEffect(() => {
    if (wanted && wanted !== theme) setTheme(wanted)
  }, [wanted, theme, setTheme])
}

function useAutosave() {
  const on = useSettings((s) => s.autosave) ?? false
  const revision = useApp((s) => s.revision)
  const unsaved = useApp((s) => s.file?.unsaved ?? false)
  const onDisk = useApp((s) => s.file?.saved ?? false)
  useEffect(() => {
    // Only a file that already has a place on disk: a new one would open the Save dialog.
    if (!on || !unsaved || !onDisk) return
    const timer = window.setTimeout(() => {
      const { engine, file } = getState()
      if (!engine || !file?.unsaved || !file.saved) return
      engine
        .save()
        .then(() => filesChanged())
        .catch((e) => toast.error("Autosave couldn't save the file", { description: String(e) }))
    }, AUTOSAVE_AFTER_MS)
    return () => window.clearTimeout(timer)
  }, [on, unsaved, onDisk, revision])
}
