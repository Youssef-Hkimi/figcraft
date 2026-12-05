// The welcome tour: Welcome, Sign in (when sign-in is built in), Highlights, Connect your agent,
// Create your first project. Every step but Sign in can be skipped (skipping the tour still leads
// to the sign-in screen); finishing or skipping marks it done in the settings (Help ▸ Replay the tour).

import { useEffect, useState } from "react"
import { AnimatePresence, motion } from "motion/react"
import {
  ArrowLeft,
  ArrowRight,
  Bot,
  CheckCircle2,
  Gamepad2,
  Loader2,
  Monitor,
  MonitorSmartphone,
  PenTool,
  Send,
  Smartphone,
  type LucideIcon,
} from "@/components/icons"
import { toast } from "sonner"

import type { AgentApp, DeviceId } from "@/bridge"
import { BrandLogo } from "@/components/brand-logo"
import { go } from "@/app/nav"
import { setSettings } from "@/app/settings"
import { getState, loop } from "@/app/store"
import { BrandMark } from "@/components/brand-mark"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { spring } from "@/lib/motion"
import { cn } from "@/lib/utils"
import { SignIn } from "@/features/account/SignIn"
import { useAuth } from "@/features/account/auth"

// The steps, in order; "signin" only when sign-in is built into this copy.
const ALL = ["welcome", "signin", "highlights", "agent", "project"] as const
type Step = (typeof ALL)[number]

export function Tour({ onClose }: { onClose: () => void }) {
  const [step, setStep] = useState<Step>("welcome")
  const auth = useAuth()
  const STEPS = ALL.filter((s) => s !== "signin" || auth?.configured === true)
  const signedIn = !!auth?.account
  const index = STEPS.indexOf(step)
  const next = () => setStep(STEPS[Math.min(index + 1, STEPS.length - 1)])
  const back = () => setStep(STEPS[Math.max(index - 1, 0)])

  function finish() {
    void setSettings({ onboardingDone: true })
    onClose()
  }

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && finish()
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  })

  return (
    <motion.div
      role="dialog"
      aria-modal="true"
      aria-label="Welcome to StudCraft"
      className="fixed inset-0 z-50 grid place-items-center overflow-y-auto bg-background/95 p-6 backdrop-blur-sm"
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
    >
      <Button variant="ghost" size="sm" className="absolute top-4 right-4" onClick={finish}>
        Skip tour
      </Button>
      <div className="w-full max-w-2xl">
        <div className="rounded-3xl border bg-card p-8 shadow-xl sm:p-10">
          <AnimatePresence mode="wait" initial={false}>
            <motion.div key={step} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }} transition={spring}>
              {step === "welcome" && <Welcome onStart={next} />}
              {step === "signin" && (signedIn ? <SignedIn email={auth?.account?.email ?? ""} /> : <SignIn />)}
              {step === "highlights" && <Highlights />}
              {step === "agent" && <ConnectAgent />}
              {step === "project" && <FirstProject onDone={finish} />}
            </motion.div>
          </AnimatePresence>
          {step !== "welcome" && (
            <div className="mt-8 flex items-center justify-between gap-3">
              <Button variant="ghost" onClick={back}>
                <ArrowLeft />
                Back
              </Button>
              {step === "signin" && !signedIn ? null : step !== "project" ? (
                <Button onClick={next}>
                  {step === "agent" ? "Next" : "Continue"}
                  <ArrowRight />
                </Button>
              ) : (
                <Button variant="ghost" onClick={finish}>
                  Skip, I'll start later
                </Button>
              )}
            </div>
          )}
        </div>
        <div className="mt-6 flex justify-center gap-2" aria-label={`Step ${index + 1} of ${STEPS.length}`}>
          {STEPS.map((s, i) => (
            <span key={s} className={cn("h-1.5 rounded-full transition-all", i === index ? "w-6 bg-foreground" : "w-1.5 bg-muted-foreground/40")} />
          ))}
        </div>
      </div>
    </motion.div>
  )
}

function SignedIn({ email }: { email: string }) {
  return (
    <div className="flex flex-col items-center py-6 text-center">
      <CheckCircle2 className="size-12 text-primary" />
      <h1 className="mt-5 text-2xl font-semibold tracking-tight">You're signed in</h1>
      <p className="mt-2 text-[15px] text-muted-foreground">{email}</p>
    </div>
  )
}

function Welcome({ onStart }: { onStart: () => void }) {
  return (
    <div className="flex flex-col items-center py-6 text-center">
      <BrandMark className="size-16" />
      <h1 className="mt-6 text-2xl font-semibold tracking-tight">Welcome to StudCraft</h1>
      <p className="mt-3 max-w-md text-[15px] text-muted-foreground">Design Roblox game screens on a real canvas, with an AI agent that builds them for you.</p>
      <Button size="lg" className="mt-8 min-w-40" onClick={onStart} autoFocus>
        Start
        <ArrowRight />
      </Button>
    </div>
  )
}

const HIGHLIGHTS: { icon: LucideIcon; title: string; text: string }[] = [
  { icon: PenTool, title: "A real design canvas", text: "Frames, auto layout, text and images, like a professional design app." },
  { icon: Bot, title: "Your agent builds for you", text: "Ask Claude Code or Codex for a shop or a HUD and watch it appear." },
  { icon: MonitorSmartphone, title: "PC, phone and console checks", text: "See what's too small to tap or cut off on a TV before players do." },
  { icon: Send, title: "Send to Studio", text: "Your screen becomes a real ScreenGui in Roblox Studio." },
]

function Highlights() {
  return (
    <div>
      <h2 className="text-2xl font-semibold tracking-tight">What you can do</h2>
      <p className="mt-2 text-sm text-muted-foreground">Four things StudCraft is built for.</p>
      <div className="mt-6 grid gap-3 sm:grid-cols-2">
        {HIGHLIGHTS.map((h, i) => (
          <motion.div
            key={h.title}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ ...spring, delay: i * 0.05 }}
            className="space-y-3 rounded-2xl border bg-background p-5"
          >
            <span className="grid size-10 place-items-center rounded-xl bg-primary text-primary-foreground">
              <h.icon className="size-5" />
            </span>
            <p className="text-sm font-semibold">{h.title}</p>
            <p className="text-sm text-muted-foreground">{h.text}</p>
          </motion.div>
        ))}
      </div>
    </div>
  )
}

function ConnectAgent() {
  const [apps, setApps] = useState<AgentApp[] | null>(null)
  const [busy, setBusy] = useState<string | null>(null)

  useEffect(() => {
    getState()
      .engine?.agentApps()
      .then(setApps)
      .catch(() => setApps([]))
  }, [])

  async function setUp(app: AgentApp) {
    const engine = getState().engine
    if (!engine) return
    setBusy(app.id)
    try {
      const status = await engine.agentsStatus()
      if (!status.on) await engine.agentsSet(true)
      const done = await engine.agentSetup(app.id)
      setApps((list) => list?.map((a) => (a.id === done.id ? done : a)) ?? null)
      toast.success(`StudCraft is set up in ${app.name}`, { description: `Next: ${done.after}`, duration: 10000 })
    } catch (e) {
      toast.error(`${app.name} wasn't set up`, { description: String(e) })
    } finally {
      setBusy(null)
    }
  }

  /** A real test of each app that is set up: what it will run reaches this window. */
  async function test() {
    const engine = getState().engine
    if (!engine || !apps) return
    setBusy("test")
    for (const a of apps.filter((x) => x.setUp)) {
      try {
        toast.success(a.name, { description: await engine.agentTest(a.id), duration: 10000 })
      } catch (e) {
        toast.error(`${a.name}: the test didn't pass`, { description: String(e), duration: 15000 })
      }
    }
    setBusy(null)
  }

  return (
    <div>
      <h2 className="text-2xl font-semibold tracking-tight">Connect your agent</h2>
      <p className="mt-2 text-sm text-muted-foreground">One click sets up StudCraft in your agent app. You can also do this later in Connections.</p>
      <div className="mt-6 divide-y rounded-2xl border bg-background">
        {apps === null ? (
          <div className="flex items-center gap-2 p-5 text-sm text-muted-foreground">
            <Loader2 className="size-(--icon) animate-spin" />
            Looking for agent apps…
          </div>
        ) : apps.length === 0 ? (
          <p className="p-5 text-sm text-muted-foreground">No agent app was found. Connections has the steps for other agents.</p>
        ) : (
          apps.map((a) => (
            <div key={a.id} className="flex flex-wrap items-center gap-3 px-5 py-4">
              <BrandLogo id={a.id} />
              <div className="min-w-0 flex-1">
                <p className="text-sm font-medium">{a.name}</p>
                <p className="text-sm text-muted-foreground">{a.setUp ? "Set up: ready to use StudCraft" : a.installed ? "Installed, not set up yet" : "Not on this computer"}</p>
              </div>
              {a.setUp ? (
                <Badge variant="secondary" className="gap-1">
                  <CheckCircle2 className="size-(--icon)" />
                  Set up
                </Badge>
              ) : (
                <Button size="sm" disabled={!a.installed || busy !== null} onClick={() => void setUp(a)}>
                  {busy === a.id && <Loader2 className="animate-spin" />}
                  Set up
                </Button>
              )}
            </div>
          ))
        )}
      </div>
      <Button variant="outline" className="mt-4" disabled={busy !== null || !apps?.some((a) => a.setUp)} onClick={() => void test()}>
        {busy === "test" && <Loader2 className="animate-spin" />}
        Test the connection
      </Button>
    </div>
  )
}

const GAME_TYPES = ["Simulator", "Obby", "Tycoon", "RPG", "Shooter", "Other"]
const DEVICES: { id: DeviceId; name: string; icon: LucideIcon }[] = [
  { id: "pc", name: "PC", icon: Monitor },
  { id: "phone", name: "Phone", icon: Smartphone },
  { id: "console", name: "Console", icon: Gamepad2 },
]

function FirstProject({ onDone }: { onDone: () => void }) {
  const [name, setName] = useState("My first game")
  const [kind, setKind] = useState("Simulator")
  const [devices, setDevices] = useState<DeviceId[]>(["pc", "phone", "console"])
  const [busy, setBusy] = useState(false)

  const flip = (id: DeviceId) => setDevices((on) => (on.includes(id) ? (on.length > 1 ? on.filter((d) => d !== id) : on) : DEVICES.map((d) => d.id).filter((d) => d === id || on.includes(d))))

  async function create() {
    const engine = getState().engine
    if (!engine) return
    setBusy(true)
    try {
      await engine.run("file.new", {})
      await engine.run("file.rename", { name: name.trim() || "My first game" })
      await engine.run("studcraft.project.gameType", { gameType: kind === "Other" ? "" : kind })
      await engine.run("studcraft.project.devices", { devices })
      await engine.run("studcraft.roblox.frame", { device: devices[0], name: "Main Screen" })
      await engine.run("view.zoomSelection", {}).catch(() => undefined)
      loop.kick()
      go("/canvas")
      toast.success(`${name.trim() || "My first game"} is ready: ask your agent to design its first screen`)
      onDone()
    } catch (e) {
      toast.error("The project wasn't created", { description: String(e) })
    } finally {
      setBusy(false)
    }
  }

  return (
    <div>
      <h2 className="text-2xl font-semibold tracking-tight">Create your first project</h2>
      <p className="mt-2 text-sm text-muted-foreground">A file with its first screen, ready for you or your agent.</p>
      <div className="mt-6 space-y-6">
        <div className="space-y-2">
          <Label htmlFor="project-name">Name</Label>
          <Input id="project-name" value={name} maxLength={60} onChange={(e) => setName(e.target.value)} className="h-10" />
        </div>
        <div className="space-y-2">
          <Label>Game type</Label>
          <div className="flex flex-wrap gap-2" role="radiogroup" aria-label="Game type">
            {GAME_TYPES.map((g) => (
              <button
                key={g}
                type="button"
                role="radio"
                aria-checked={kind === g}
                onClick={() => setKind(g)}
                className={cn(
                  "h-9 rounded-full border px-4 text-sm transition-colors outline-none focus-visible:ring-3 focus-visible:ring-ring/30",
                  kind === g ? "border-primary bg-primary text-primary-foreground" : "hover:bg-accent",
                )}
              >
                {g}
              </button>
            ))}
          </div>
        </div>
        <div className="space-y-2">
          <Label>Devices</Label>
          <div className="grid grid-cols-3 gap-2">
            {DEVICES.map((d) => {
              const on = devices.includes(d.id)
              return (
                <button
                  key={d.id}
                  type="button"
                  aria-pressed={on}
                  onClick={() => flip(d.id)}
                  className={cn(
                    "flex items-center justify-center gap-2 rounded-xl border py-3 text-sm font-medium transition-colors outline-none focus-visible:ring-3 focus-visible:ring-ring/30",
                    on ? "border-primary bg-accent" : "text-muted-foreground hover:bg-accent/50",
                  )}
                >
                  <d.icon className="size-(--icon)" />
                  {d.name}
                </button>
              )
            })}
          </div>
          <p className="text-[13px] text-muted-foreground">At least one. You can change them later from the device tabs.</p>
        </div>
        <Button size="lg" className="w-full" disabled={busy} onClick={() => void create()}>
          {busy && <Loader2 className="animate-spin" />}
          Create project
        </Button>
      </div>
    </div>
  )
}
