// Mounted for the app's life: the file shortcuts outside the canvas (inside it, FigCraft's keymap
// runs them and the engine asks for the dialogs below), the engine's dialog requests, and the
// unsaved-changes question when the window closes.

import { useEffect } from "react"

import { onCloseRequested } from "@/bridge"
import { onUiRequest } from "@/app/store"
import { closeFile, importFile, newFile, openFile, quit, saveAs, save } from "@/app/files"
import { UnsavedDialog } from "./unsaved"

const typing = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName))

export function FileRoot() {
  useEffect(() => {
    const stops = [
      onUiRequest("dialog.saveAs", () => void saveAs()),
      onUiRequest("dialog.open", () => void openFile()),
      onUiRequest("dialog.import", () => void importFile()),
      onUiRequest("dialog.unsaved", (d) => void closeFile(typeof d.index === "number" ? d.index : undefined)),
    ]
    // Ctrl+S, Ctrl+Shift+S, Ctrl+O, Ctrl+N anywhere but the canvas (it sends its keys to the engine).
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey || typing(e.target)) return
      const k = e.key.toLowerCase()
      const act = k === "s" ? (e.shiftKey ? saveAs : save) : k === "o" && !e.shiftKey ? openFile : k === "n" && !e.shiftKey ? newFile : null
      if (!act) return
      e.preventDefault()
      void act()
    }
    window.addEventListener("keydown", onKey)
    let unlisten: (() => void) | null = null
    let gone = false
    onCloseRequested(() => void quit())
      .then((u) => (gone ? u() : (unlisten = u)))
      .catch(() => {})
    return () => {
      gone = true
      for (const s of stops) s()
      window.removeEventListener("keydown", onKey)
      unlisten?.()
    }
  }, [])
  return <UnsavedDialog />
}
