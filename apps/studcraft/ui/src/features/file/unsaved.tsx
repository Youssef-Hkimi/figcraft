// "Save changes to …?" with Save, Don't save and Cancel, as FigCraft's app asks before a file with
// unsaved changes closes. It answers `askUnsaved` in `app/files.ts`.

import { useEffect, useState } from "react"

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { setUnsavedAsker, type Choice } from "@/app/files"

export function UnsavedDialog() {
  const [open, setOpen] = useState<{ name: string; done: (c: Choice) => void } | null>(null)

  useEffect(() => {
    setUnsavedAsker((name) => new Promise<Choice>((done) => setOpen({ name, done })))
    return () => setUnsavedAsker(null)
  }, [])

  const answer = (c: Choice) => {
    open?.done(c)
    setOpen(null)
  }

  return (
    <AlertDialog open={!!open} onOpenChange={(o) => !o && answer("cancel")}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Save changes to {open?.name}?</AlertDialogTitle>
          <AlertDialogDescription>Your changes are lost if you don't save them.</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button variant="ghost" onClick={() => answer("discard")}>
            Don't save
          </Button>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={() => answer("save")}>Save</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
