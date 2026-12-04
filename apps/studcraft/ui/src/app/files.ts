// Files for every feature: open, save, new, switch and close, each through FigCraft's engine
// commands (`file.*`, `doc.*`) in bridge.ts, and the open and recent files as lists. Unsaved
// changes are never dropped without asking: the file feature's dialog answers `askUnsaved`
// (with no dialog mounted, the answer is Cancel).

import { useEffect, useState } from "react"
import { toast } from "sonner"

import type { Example, OpenFile, RecentFile } from "@/bridge"
import { go } from "@/app/nav"
import { filesChanged, fitWhenShown, getState, loop, useApp } from "@/app/store"

export type Choice = "save" | "discard" | "cancel"

let asker: (name: string) => Promise<Choice> = () => Promise.resolve("cancel")

/** The dialog that asks about unsaved changes (the file feature's). */
export function setUnsavedAsker(fn: ((name: string) => Promise<Choice>) | null) {
  asker = fn ?? (() => Promise.resolve("cancel"))
}

function askUnsaved(name: string): Promise<Choice> {
  return asker(name)
}

/** The open and recent files, reloaded whenever they may have changed. A recent file that is open
 * is listed once, among the open ones. */
export function useFiles() {
  const engine = useApp((s) => s.engine)
  const files = useApp((s) => s.files)
  const [open, setOpen] = useState<OpenFile[]>([])
  const [recent, setRecent] = useState<RecentFile[]>([])
  useEffect(() => {
    if (!engine) return
    let live = true
    Promise.all([engine.openFiles(), engine.recentFiles()])
      .then(([o, r]) => {
        if (!live) return
        setOpen(o)
        const paths = new Set(o.map((f) => f.path).filter(Boolean))
        setRecent(r.filter((f) => !paths.has(f.path)))
      })
      .catch(() => {})
    return () => {
      live = false
    }
  }, [engine, files])
  return { open, recent }
}

const message = (e: unknown) => (e instanceof Error ? e.message : String(e))

function engine() {
  const e = getState().engine
  if (!e) throw new Error("The engine isn't running")
  return e
}

/** Something about the files changed: refresh the canvas and the lists, show the canvas. A file
 * that just opened (`fresh`) is fitted to the canvas once the canvas is on screen at its real size. */
function opened(show = true, fresh = false) {
  if (fresh) fitWhenShown()
  loop.kick()
  filesChanged()
  if (show) go("/canvas")
}

async function attempt<T>(what: string, fn: () => Promise<T>): Promise<T | null> {
  try {
    return await fn()
  } catch (e) {
    toast.error(`${what} failed`, { description: message(e) })
    return null
  }
}

export async function newFile() {
  await attempt("New file", () => engine().run("file.new", {}))
  opened(true, true)
}

/** The system's Open dialog. */
export async function openFile() {
  const done = await attempt("Open", () => engine().openDialog())
  if (done) opened(true, true)
}

/** The system's Import dialog: another StudCraft file's pages, a picture or another app's design,
 * added to the active file. */
export async function importFile() {
  const done = await attempt("Import", () => engine().importDialog())
  if (done) opened(true)
}

/** A recent file, by its path. One that is gone leaves the list. */
export async function openRecent(path: string) {
  const done = await attempt("Open", () => engine().run("file.openRecent", { path }))
  if (done) opened(true, true)
  else filesChanged()
}

export async function openExample(example: Example) {
  const done = await attempt("Open", () => engine().open(example))
  if (done) opened(true, true)
}

/** A starter template as a new file that isn't saved anywhere yet. */
export async function openTemplate(example: Example) {
  const name = example.name.replace(/\s*\(example\)$/i, "")
  const done = await attempt("New file", () => engine().openTemplate(example.path, name))
  if (done) opened(true, true)
}

/** Show an open file (by its place among the open files). */
export async function switchTo(index: number, show = true) {
  await attempt("Switch file", () => engine().run("doc.switch", { index }))
  opened(show)
}

/** Save; a file never saved goes through the Save dialog. Whether it was saved. */
export async function save(): Promise<boolean> {
  const out = await attempt("Save", () => engine().save())
  filesChanged()
  if (out?.saved) toast.success(`Saved ${getState().file?.name ?? ""}`.trim())
  return !!out?.saved
}

export async function saveAs(): Promise<boolean> {
  const out = await attempt("Save as", () => engine().saveAs())
  filesChanged()
  if (out?.saved) toast.success(`Saved ${getState().file?.name ?? ""}`.trim())
  return !!out?.saved
}

/** Ask about one open file's unsaved changes, showing it first. False: the user cancelled. */
async function settle(index: number, name: string): Promise<boolean> {
  await switchTo(index, false)
  const choice = await askUnsaved(name)
  if (choice === "cancel") return false
  if (choice === "save") return save()
  return true
}

/** Close an open file (the active one by default), asking first when it has unsaved changes. */
export async function closeFile(index?: number) {
  const files = (await attempt("Close", () => engine().openFiles())) ?? []
  const f = index === undefined ? files.find((x) => x.active) : files[index]
  if (!f) return
  let force = false
  if (f.dirty) {
    if (!(await settle(f.index, f.name))) return
    // Saved, or the changes are let go.
    force = true
  }
  await attempt("Close", () => engine().run("file.close", { index: f.index, force }))
  opened(false)
}

/** The window is closing: deal with every file's unsaved changes, then close it. */
export async function quit() {
  const files = (await attempt("Close", () => engine().openFiles())) ?? []
  for (const f of files.filter((x) => x.dirty)) {
    if (!(await settle(f.index, f.name))) return
  }
  await attempt("Close", () => engine().quit())
}
