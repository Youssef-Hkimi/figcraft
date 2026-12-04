// The open file's screens and components (the bridge's `library.rs`), shared by the Gallery and
// Home: asked for again when the document changes, with a picture of each from the engine.

import { useEffect, useState } from "react"

import type { Card } from "@/bridge"
import { getState, useApp } from "@/app/store"

/** The cards, `null` while loading; reloaded when the document or the open file changes. */
export function useCards(): Card[] | null {
  const revision = useApp((s) => s.revision)
  const uid = useApp((s) => s.file?.uid ?? null)
  const [cards, setCards] = useState<Card[] | null>(null)
  useEffect(() => {
    let live = true
    if (uid === null) return
    void getState()
      .engine?.gallery()
      .then((c) => live && setCards(c))
      .catch(() => live && setCards([]))
    return () => {
      live = false
    }
  }, [revision, uid])
  return uid === null ? [] : cards
}

/** A picture of layer `id` (a PNG data URL), made again when the document changes. */
export function useThumbnail(id: string, width: number): string | null {
  const revision = useApp((s) => s.revision)
  const [src, setSrc] = useState<string | null>(null)
  useEffect(() => {
    let live = true
    const timer = setTimeout(() => {
      void getState()
        .engine?.thumbnail(id, width)
        .then((s) => live && setSrc(s))
        .catch(() => live && setSrc(null))
    }, 150)
    return () => {
      live = false
      clearTimeout(timer)
    }
  }, [id, width, revision])
  return src
}
