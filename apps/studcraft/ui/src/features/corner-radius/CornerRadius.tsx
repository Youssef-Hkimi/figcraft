// One property for the step 1 test: the selection's corner radius. Typing sets it through the
// engine's `node.set` command on every keystroke, so the canvas follows at once.

import { useEffect, useState } from "react"

import type { Engine } from "@/bridge"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import type { Loop } from "@/features/canvas/loop"

interface Props {
  engine: Engine | null
  loop: Loop
  selection: string[]
}

export function CornerRadius({ engine, loop, selection }: Props) {
  // The field's text for one layer: what was typed, or the radius the engine reported.
  const [field, setField] = useState({ id: "", text: "" })
  const first = selection[0] ?? ""
  const value = field.id === first ? field.text : ""

  // Show the first selected layer's radius when the selection changes.
  useEffect(() => {
    if (!engine || !first) return
    let live = true
    engine
      .run("node.get", { id: first })
      .then((n) => {
        const r = (n as { cornerRadius?: number | number[] }).cornerRadius
        if (live) setField({ id: first, text: r === undefined ? "0" : Array.isArray(r) ? "Mixed" : String(r) })
      })
      .catch(() => {})
    return () => {
      live = false
    }
  }, [engine, first])

  const change = async (text: string, stamp: number) => {
    setField({ id: first, text })
    const r = Number(text)
    if (!engine || !selection.length || text.trim() === "" || !Number.isFinite(r) || r < 0) return
    try {
      await engine.run("node.set", { ids: selection, props: { cornerRadius: r } })
    } catch (e) {
      console.warn("corner radius:", e)
    }
    loop.kick(stamp)
  }

  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor="corner-radius" className="text-xs text-muted-foreground">
        Corner radius
      </Label>
      <Input
        id="corner-radius"
        inputMode="decimal"
        disabled={!selection.length}
        placeholder={selection.length ? "" : "Select a layer"}
        value={value}
        onChange={(e) => change(e.target.value, e.timeStamp)}
        className="h-8"
      />
    </div>
  )
}
