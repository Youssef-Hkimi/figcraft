// Mounted for the app's whole life: shows the welcome tour until it is finished or skipped (or
// when Help ▸ Replay the tour asks), and a small tip the first time the canvas, Gallery, Style and
// Connections open.

import { useEffect, useState } from "react"
import { useLocation } from "react-router-dom"
import { AnimatePresence, motion } from "motion/react"
import { Lightbulb, X } from "@/components/icons"

import { setSettings, getSettings, useSettings } from "@/app/settings"
import { Button } from "@/components/ui/button"
import { spring } from "@/lib/motion"
import { Tour } from "./Tour"

/** Help ▸ Replay the tour sends this. */
export const TOUR_EVENT = "studcraft:tour"

const TIPS: Record<string, { id: string; title: string; text: string }> = {
  "/canvas": { id: "canvas", title: "Your canvas", text: "Pick PC, Phone or Console at the top to see your screen on that device. A red dot means something needs fixing." },
  "/gallery": { id: "gallery", title: "Gallery", text: "Every screen and component in this file. Click one to jump to it, or send it to Roblox Studio." },
  "/style": { id: "style", title: "Style", text: "Your colours, text styles and variables, with a description your agent follows." },
  "/connections": { id: "connections", title: "Connections", text: "Set up your agent here, test it, and choose the skills and rules it follows." },
}

export function OnboardingRoot() {
  const done = useSettings((s) => s.onboardingDone)
  const [replay, setReplay] = useState(false)

  useEffect(() => {
    const open = () => setReplay(true)
    window.addEventListener(TOUR_EVENT, open)
    return () => window.removeEventListener(TOUR_EVENT, open)
  }, [])

  const showTour = replay || done === false
  return (
    <>
      <AnimatePresence>{showTour && <Tour key="tour" onClose={() => setReplay(false)} />}</AnimatePresence>
      {done === true && !replay && <FirstTimeTip />}
    </>
  )
}

function FirstTimeTip() {
  const { pathname } = useLocation()
  const seen = useSettings((s) => s.tipsSeen)
  const tip = TIPS[pathname]
  const show = tip && seen && !seen.includes(tip.id)

  function dismiss() {
    if (!tip) return
    const already = getSettings()?.tipsSeen ?? []
    void setSettings({ tipsSeen: [...new Set([...already, tip.id])] })
  }

  return (
    <AnimatePresence>
      {show && (
        <motion.aside
          key={tip.id}
          role="status"
          aria-label={`Tip: ${tip.title}`}
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 8 }}
          transition={spring}
          className="fixed bottom-6 left-[calc(var(--sidebar-width,16rem)+1.5rem)] z-40 w-80 rounded-2xl border bg-popover p-4 text-popover-foreground shadow-lg"
        >
          <div className="flex items-start gap-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-primary text-primary-foreground">
              <Lightbulb className="size-(--icon)" />
            </span>
            <div className="min-w-0 flex-1 flex flex-col gap-1">
              <p className="text-sm font-semibold">{tip.title}</p>
              <p className="text-sm text-muted-foreground">{tip.text}</p>
            </div>
            <Button variant="ghost" size="icon-sm" aria-label="Close the tip" className="-mt-1 -mr-1" onClick={dismiss}>
              <X />
            </Button>
          </div>
          <div className="mt-3 flex justify-end">
            <Button size="sm" onClick={dismiss}>
              Got it
            </Button>
          </div>
        </motion.aside>
      )}
    </AnimatePresence>
  )
}
