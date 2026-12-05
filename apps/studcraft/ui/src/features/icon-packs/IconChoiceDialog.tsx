// The first time an agent builds a GUI in a project without an icon choice, the engine asks the
// interface (`studcraft.iconChoice`) and this small dialog offers the same choice the agent asks
// about: upload an icon pack (the pack import opens; the new pack is then used first, built-in icons
// fill any gaps) or use StudCraft's built-in icons. The choice is saved in the file, so it's asked
// once; closing the dialog leaves it to the agent's question. It closes itself when the choice is
// saved elsewhere (the agent saved the person's answer).

import { useEffect, useRef, useState } from "react"
import { FolderOpen, Shapes } from "@/components/icons"
import { toast } from "sonner"

import { getState, onUiRequest } from "@/app/store"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { chooseIconSource } from "./IconSource"
import { ImportDialog } from "./ImportDialog"

const ASK =
  "Do you have your own icon pack for this game? Uploading it is recommended so the GUI matches your game. Otherwise I'll use StudCraft's built-in icons."

export function IconChoiceDialog() {
  const [open, setOpen] = useState(false)
  const [importing, setImporting] = useState(false)
  const [ask, setAsk] = useState(ASK)
  /** Files whose dialog was closed without a choice (asked again only after a restart). */
  const closed = useRef(new Set<number>())
  const busy = useRef(false)
  /** A pack was just imported from this dialog (its choice is being saved). */
  const justImported = useRef(false)

  // Chosen elsewhere (the agent saved the person's answer, or the project settings): close.
  useEffect(() => {
    if (!open) return
    const t = window.setInterval(() => {
      getState()
        .engine?.run("studcraft.project.iconSource", {})
        .then((r) => (r as { chosen: boolean }).chosen && setOpen(false))
        .catch(() => {})
    }, 1500)
    return () => window.clearInterval(t)
  }, [open])

  useEffect(
    () =>
      onUiRequest("studcraft.iconChoice", (data) => {
        const uid = getState().file?.uid
        if (uid === undefined || closed.current.has(uid) || busy.current) return
        busy.current = true
        getState()
          .engine?.run("studcraft.project.iconSource", {})
          .then((r) => {
            if ((r as { chosen: boolean }).chosen) return
            if (typeof data.ask === "string") setAsk(data.ask)
            setOpen(true)
          })
          .catch(() => {})
          .finally(() => (busy.current = false))
      }),
    []
  )

  function dismiss() {
    const uid = getState().file?.uid
    if (uid !== undefined) closed.current.add(uid)
    setOpen(false)
  }

  async function pickBuiltIn() {
    try {
      await chooseIconSource("builtin")
      setOpen(false)
      toast.success("This project uses StudCraft's built-in icons", {
        description: "Change it any time in the project's settings.",
      })
    } catch (e) {
      toast.error("The icon choice wasn't saved", { description: String(e) })
    }
  }

  async function imported() {
    try {
      await chooseIconSource("both")
      toast.success("Your icon pack is used for this project", {
        description:
          "Built-in icons only fill gaps. Change it any time in the project's settings.",
      })
    } catch (e) {
      toast.error("The icon choice wasn't saved", { description: String(e) })
    }
  }

  return (
    <>
      <Dialog open={open} onOpenChange={(o) => (o ? setOpen(true) : dismiss())}>
        <DialogContent className="sm:max-w-md">
          <DialogHeader>
            <DialogTitle>Icons for this game</DialogTitle>
            <DialogDescription>{ask}</DialogDescription>
          </DialogHeader>
          <p className="text-sm text-muted-foreground">
            Saved in this project, so you're asked once. You can change it later
            in the project's settings.
          </p>
          <DialogFooter>
            <Button variant="outline" onClick={() => void pickBuiltIn()}>
              <Shapes data-icon="inline-start" />
              Use built-in icons
            </Button>
            <Button
              onClick={() => {
                justImported.current = false
                setOpen(false)
                setImporting(true)
              }}
            >
              <FolderOpen data-icon="inline-start" />
              Upload my icon pack
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <ImportDialog
        open={importing}
        onOpenChange={(o) => {
          setImporting(o)
          // Closed without importing: the choice is still open.
          if (!o && !justImported.current) setOpen(true)
        }}
        onImported={() => {
          justImported.current = true
          void imported()
        }}
      />
    </>
  )
}
