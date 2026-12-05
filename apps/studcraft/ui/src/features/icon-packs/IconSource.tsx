// Where a project's icons come from: the person's own packs, StudCraft's built-in icons, or both
// (their packs first). Kept in the file (`studcraft.project.iconSource`); agents follow it. Shown in
// Settings → Icon packs and in the project's settings.

import { useCallback, useEffect, useState } from "react"
import { toast } from "sonner"

import type { IconSource } from "@/bridge"
import { getState, loop, useApp } from "@/app/store"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import { Skeleton } from "@/components/ui/skeleton"
import { cn } from "@/lib/utils"

export const SOURCES: { id: IconSource; label: string; text: string }[] = [
  { id: "mine", label: "My icon packs", text: "Only the packs you imported." },
  {
    id: "builtin",
    label: "Built-in",
    text: "StudCraft's own icons, ready offline.",
  },
  {
    id: "both",
    label: "Both",
    text: "Your packs first, built-in icons when nothing fits.",
  },
]

/** Set the open file's icon source. */
export async function chooseIconSource(source: IconSource) {
  await getState().engine?.run("studcraft.project.iconSource", { source })
  loop.kick()
}

/** The open file's icon source and whether someone chose it (`null` without a file). */
export function useIconSource() {
  const uid = useApp((s) => s.file?.uid ?? null)
  const revision = useApp((s) => s.revision)
  const [state, setState] = useState<{
    source: IconSource
    chosen: boolean
  } | null>(null)
  const read = useCallback(() => {
    if (uid === null) return
    getState()
      .engine?.run("studcraft.project.iconSource", {})
      .then((r) => setState(r as { source: IconSource; chosen: boolean }))
      .catch(() => setState(null))
  }, [uid])
  useEffect(read, [read, revision])
  return { state: uid === null ? null : state, read }
}

/** Three choices as cards (`stacked`: one under the other); `onChanged` after a change is saved. */
export function IconSourcePicker({ onChanged, stacked = false }: { onChanged?: () => void; stacked?: boolean }) {
  const hasFile = useApp((s) => s.file !== null)
  const { state, read } = useIconSource()

  async function pick(source: IconSource) {
    try {
      await chooseIconSource(source)
      read()
      onChanged?.()
    } catch (e) {
      toast.error("The icon choice wasn't saved", { description: String(e) })
    }
  }

  if (!hasFile)
    return (
      <p className="text-sm text-muted-foreground">
        Open a file to choose where its icons come from.
      </p>
    )
  if (!state) return <Skeleton className="h-24 w-full rounded-xl" />
  return (
    <div className="flex flex-col gap-2">
      <RadioGroup
        aria-label="Icons for this project"
        value={state.chosen ? state.source : ""}
        onValueChange={(v) => void pick(v as IconSource)}
        className={cn("grid grid-cols-1 gap-2", !stacked && "sm:grid-cols-3")}
      >
        {SOURCES.map((s) => (
          <label
            key={s.id}
            className={cn(
              "flex cursor-pointer flex-col gap-1.5 rounded-xl border p-3 transition-colors hover:bg-accent/50",
              state.chosen &&
                state.source === s.id &&
                "border-primary bg-accent/40"
            )}
          >
            <span className="flex items-center justify-between gap-2">
              <span className="text-sm font-medium">{s.label}</span>
              <RadioGroupItem value={s.id} />
            </span>
            <span className="text-[13px] leading-snug text-muted-foreground">
              {s.text}
            </span>
          </label>
        ))}
      </RadioGroup>
      {!state.chosen && (
        <p className="text-[13px] text-muted-foreground">
          Not chosen yet: your agent will ask you before it builds. Until then
          it uses both.
        </p>
      )}
    </div>
  )
}
