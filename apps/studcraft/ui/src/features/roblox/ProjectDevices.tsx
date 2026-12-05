// Project devices: which Roblox devices this file designs for (PC, Phone, Console), kept in the
// file (`studcraft.project.devices`). A device turned off loses its tab and its checks, and agents
// are told to design only for the devices that are on. At least one stays on. The same dialog
// holds the project's icon choice (`IconSourcePicker`, from the icon-packs feature).

import { useCallback, useEffect, useState } from "react"
import { Gamepad2, Monitor, Settings2, Smartphone } from "@/components/icons"
import { toast } from "sonner"

import type { DeviceId } from "@/bridge"
import { getState, loop, useApp } from "@/app/store"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import { IconSourcePicker } from "@/features/icon-packs/IconSource"
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip"

const DEVICES: {
  id: DeviceId
  name: string
  text: string
  icon: typeof Monitor
}[] = [
  {
    id: "pc",
    name: "PC",
    text: "Computers and laptops, with a mouse and keyboard.",
    icon: Monitor,
  },
  {
    id: "phone",
    name: "Phone",
    text: "Mobile phones and tablets, played by touch.",
    icon: Smartphone,
  },
  {
    id: "console",
    name: "Console",
    text: "Xbox and PlayStation on a TV, played with a controller.",
    icon: Gamepad2,
  },
]

/** The devices that are on, from the engine (`null` while reading). */
async function readDevices(): Promise<DeviceId[]> {
  const out = (await getState().engine?.run(
    "studcraft.project.devices",
    {}
  )) as { devices: { id: DeviceId }[] } | undefined
  return out?.devices.map((d) => d.id) ?? []
}

export function ProjectDevicesDialog({
  open,
  onOpenChange,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const name = useApp((s) => s.file?.name ?? "this project")
  const close = useCallback(() => onOpenChange(false), [onOpenChange])
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Settings for {name}</DialogTitle>
          <DialogDescription>
            The devices your game supports and where its icons come from. Your
            agent follows both.
          </DialogDescription>
        </DialogHeader>
        <DeviceSwitches onFail={close} />
        <section className="flex flex-col gap-2" aria-label="Icons">
          <h3 className="text-sm font-medium">Icons</h3>
          <IconSourcePicker stacked />
        </section>
        <p className="text-sm text-muted-foreground">
          Saved in the file: undo works, and the choice travels with it.
        </p>
      </DialogContent>
    </Dialog>
  )
}

/** The three switches; read fresh each time the dialog opens (mounted with it). */
function DeviceSwitches({ onFail }: { onFail: () => void }) {
  const [on, setOn] = useState<DeviceId[] | null>(null)

  useEffect(() => {
    readDevices()
      .then(setOn)
      .catch((e) => {
        toast.error("Couldn't read this project's devices", {
          description: String(e),
        })
        onFail()
      })
  }, [onFail])

  async function toggle(id: DeviceId, wanted: boolean) {
    if (!on) return
    const next = wanted
      ? DEVICES.map((d) => d.id).filter((d) => d === id || on.includes(d))
      : on.filter((d) => d !== id)
    const before = on
    setOn(next)
    try {
      await getState().engine?.run("studcraft.project.devices", {
        devices: next,
      })
      loop.kick()
    } catch (e) {
      setOn(before)
      toast.error("That device wasn't changed", { description: String(e) })
    }
  }

  return (
    <div className="divide-y rounded-2xl border">
      {DEVICES.map((d) => {
        const checked = on?.includes(d.id) ?? false
        const last = checked && on?.length === 1
        return (
          <div key={d.id} className="flex items-center gap-4 px-4 py-3.5">
            <span className="grid size-9 shrink-0 place-items-center rounded-xl bg-muted">
              <d.icon className="size-4.5" />
            </span>
            <label
              htmlFor={`device-${d.id}`}
              className="min-w-0 flex-1 flex flex-col gap-0.5"
            >
              <span className="block text-sm font-medium">{d.name}</span>
              <span className="block text-sm text-muted-foreground">
                {last ? "At least one device stays on." : d.text}
              </span>
            </label>
            {on ? (
              <Switch
                id={`device-${d.id}`}
                checked={checked}
                disabled={last}
                onCheckedChange={(v) => void toggle(d.id, v)}
              />
            ) : (
              <Skeleton className="h-5 w-8 rounded-full" />
            )}
          </div>
        )
      })}
    </div>
  )
}

/** The gear at the end of the device tabs. */
export function ProjectDevicesButton() {
  const [open, setOpen] = useState(false)
  return (
    <>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label="Settings for this project"
              className="rounded-xl"
              onClick={() => setOpen(true)}
            />
          }
        >
          <Settings2 />
        </TooltipTrigger>
        <TooltipContent side="bottom">Devices and icons for this project</TooltipContent>
      </Tooltip>
      <ProjectDevicesDialog open={open} onOpenChange={setOpen} />
    </>
  )
}
