// The Canvas page (prototype v4's frame): the features' panels on the left (layers) and right
// (design panel), FigCraft's canvas between them. With no file open, a way to start one.

import { useEffect } from "react"
import { FolderOpen, Frame, Plus } from "@/components/icons"

import { Button } from "@/components/ui/button"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { slot } from "@/app/features"
import { newFile, openFile } from "@/app/files"
import { canvasVisible, loop, takeFit, useApp } from "@/app/store"
import { CanvasView } from "./CanvasView"

function NoFile() {
  return (
    <div className="absolute inset-0 grid place-items-center bg-muted/30 p-6">
      <Empty className="max-w-md rounded-3xl border bg-background shadow-sm">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Frame />
          </EmptyMedia>
          <EmptyTitle>No file open</EmptyTitle>
          <EmptyDescription>Start a new design file or open one from your computer.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent className="flex-row flex-wrap justify-center">
          <Button onClick={() => void newFile()}>
            <Plus data-icon="inline-start" />
            New file
          </Button>
          <Button variant="outline" onClick={() => void openFile()}>
            <FolderOpen data-icon="inline-start" />
            Open…
          </Button>
        </EmptyContent>
      </Empty>
    </div>
  )
}

export function CanvasPage() {
  const uid = useApp((s) => s.file?.uid ?? null)
  const page = useApp((s) => s.file?.page ?? null)
  const background = useApp((s) => s.background)
  const accent = useApp((s) => s.accent)

  useEffect(() => {
    canvasVisible(true)
    return () => canvasVisible(false)
  }, [])

  // A file that opens, or a page that is switched to, zooms to fit its content in the real canvas
  // with a margin (the engine's Zoom to fit, Shift+1), after the canvas has its size.
  useEffect(() => {
    if (uid !== null && page !== null && takeFit(uid, page)) {
      loop.push({ t: "fit" })
      loop.kick()
    }
  }, [uid, page])

  // The canvas takes the keyboard when a file opens or this page shows, so FigCraft's shortcuts
  // work at once (as in FigCraft), unless a text field has it.
  useEffect(() => {
    if (uid === null) return
    const a = document.activeElement
    if (a instanceof HTMLInputElement || a instanceof HTMLTextAreaElement || (a instanceof HTMLElement && a.isContentEditable)) return
    requestAnimationFrame(() => document.querySelector<HTMLElement>('[role="application"][aria-label="Canvas"]')?.focus({ preventScroll: true }))
  }, [uid])

  return (
    <div className="flex min-h-0 flex-1">
      {slot("canvasPanel", "left").map(({ id, element: Panel }) => (
        <Panel key={id} />
      ))}
      <div className="relative min-w-0 flex-1">
        {uid === null ? (
          <NoFile />
        ) : (
          <>
            <CanvasView loop={loop} background={background} accent={accent} />
            {slot("canvasOverlay").map(({ id, element: Over }) => (
              <Over key={id} />
            ))}
          </>
        )}
      </div>
      {slot("canvasPanel", "right").map(({ id, element: Panel }) => (
        <Panel key={id} />
      ))}
    </div>
  )
}
