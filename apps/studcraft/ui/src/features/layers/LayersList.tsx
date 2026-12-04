// A plain layers list for the step 1 test: the page's layers two levels deep; a click selects.

import { useEffect, useState } from "react"

import type { Engine, Layer } from "@/bridge"
import { ScrollArea } from "@/components/ui/scroll-area"
import { cn } from "@/lib/utils"
import type { Loop } from "@/features/canvas/loop"

interface Props {
  engine: Engine | null
  loop: Loop
  /** Changes when the document or selection may have: the list reloads. */
  revision: string
}

export function LayersList({ engine, loop, revision }: Props) {
  const [layers, setLayers] = useState<Layer[]>([])

  useEffect(() => {
    if (!engine) return
    let live = true
    engine.layers(1).then((l) => live && setLayers(l)).catch(() => {})
    return () => {
      live = false
    }
  }, [engine, revision])

  const select = async (id: string) => {
    if (!engine) return
    await engine.run("select.set", { ids: [id] })
    loop.kick()
  }

  return (
    <ScrollArea className="h-full">
      <div className="px-2 py-2 text-xs font-medium text-muted-foreground">Layers</div>
      <ul className="pb-2">
        {layers.map((l) => (
          <li key={l.id}>
            <button
              type="button"
              onClick={() => select(l.id)}
              className={cn(
                "flex h-7 w-full items-center gap-2 truncate pr-2 text-left text-xs hover:bg-muted",
                l.selected && "bg-accent text-accent-foreground",
                !l.visible && "text-muted-foreground"
              )}
              style={{ paddingLeft: 8 + l.depth * 14 }}
            >
              <span className="w-14 shrink-0 truncate text-muted-foreground">{l.kind}</span>
              <span className="truncate">{l.name}</span>
            </button>
          </li>
        ))}
      </ul>
    </ScrollArea>
  )
}
