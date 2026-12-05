// The top bar's Save button (Ctrl+S): FigCraft's `file.save`, or Save as for a file never saved.

import { Save } from "@/components/icons"

import { Button } from "@/components/ui/button"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { useApp } from "@/app/store"
import { save } from "@/app/files"

export function SaveButton() {
  const file = useApp((s) => s.file)
  if (!file) return null
  return (
    <Tooltip>
      <TooltipTrigger render={<Button variant={file.unsaved ? "secondary" : "ghost"} size="sm" onClick={() => void save()} />}>
        <Save data-icon="inline-start" />
        Save
      </TooltipTrigger>
      <TooltipContent>{file.saved ? "Save (Ctrl+S)" : "Save as… (Ctrl+S)"}</TooltipContent>
    </Tooltip>
  )
}
