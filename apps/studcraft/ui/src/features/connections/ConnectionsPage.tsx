// Connections: whether agents can use StudCraft (the window's agents channel, `agents.rs`), a large
// card per agent app (Claude Code, Codex, Cursor, Other) with its logo, a clear status, one-click
// Set up and Test, manual setup behind an expander, and what agents know (skills and rules, each
// with its own switch).

import { useEffect, useState, type ReactNode } from "react"
import { AnimatePresence, motion } from "motion/react"
import { Check, ChevronDown, Copy, FolderOpen, Plug, RefreshCw, ScrollText, Terminal, TriangleAlert } from "@/components/icons"
import { toast } from "sonner"

import type { AgentApp, AgentsStatus, SkillItem } from "@/bridge"
import { PageMotion } from "@/components/page-motion"
import { Alert, AlertDescription } from "@/components/ui/alert"
import { Spinner } from "@/components/ui/spinner"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { Switch } from "@/components/ui/switch"
import { ago, copyInstructions, copyText, useAgentsStatus } from "@/app/agents"
import { getState } from "@/app/store"
import { spring } from "@/lib/motion"
import { cn } from "@/lib/utils"
import { BrandLogo } from "@/components/brand-logo"

const engine = () => getState().engine

async function attempt<T>(f: () => Promise<T> | undefined, ok?: (v: T) => void): Promise<boolean> {
  try {
    const v = await f()
    if (v !== undefined) ok?.(v)
    return true
  } catch (e) {
    toast.error(String(e))
    return false
  }
}

const ABOUT: Record<string, string> = {
  "claude-desktop": "The Claude app for Windows: chat with Claude and let it design here",
  claude: "Anthropic's coding agent, in a terminal or the Claude app's Code tab",
  codex: "OpenAI's coding agent",
  cursor: "The AI code editor",
}

/** The app's logo, or a neutral icon for "Other". */
function Logo({ id }: { id: string }) {
  if (id === "other")
    return (
      <span className="grid size-12 shrink-0 place-items-center rounded-2xl border bg-background">
        <Terminal className="size-6" />
      </span>
    )
  return <BrandLogo id={id} size="lg" />
}

function Section({ title, text, action, children }: { title: string; text?: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div className="flex flex-col gap-1">
          <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
          {text && <p className="text-sm text-muted-foreground">{text}</p>}
        </div>
        {action}
      </div>
      {children}
    </section>
  )
}

/** A tidy code block with a copy button; long lines wrap, tall ones scroll inside the box. */
function Code({ text, said }: { text: string; said: string }) {
  return (
    <div className="relative rounded-xl border bg-muted/60">
      <pre className="max-h-80 overflow-auto px-4 py-3 pr-12 font-mono text-[13px] leading-relaxed break-all whitespace-pre-wrap">{text}</pre>
      <Button size="icon-sm" variant="ghost" aria-label="Copy" className="absolute top-2 right-2" onClick={() => void copyText(text, said)}>
        <Copy />
      </Button>
    </div>
  )
}

function Expander({ label, children }: { label: string; children: ReactNode }) {
  const [open, setOpen] = useState(false)
  return (
    <div>
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex items-center gap-1.5 rounded-md text-sm text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/30"
      >
        <ChevronDown className={cn("size-(--icon) transition-transform", open && "rotate-180")} />
        {label}
      </button>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={spring} className="overflow-hidden">
            <div className="pt-3">{children}</div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  )
}

function StatusCard() {
  const [s, setStatus] = useAgentsStatus()
  const [testing, setTesting] = useState(false)
  if (!s) return <Skeleton className="h-44 w-full rounded-3xl" />
  const line = !s.on
    ? "Off: agents can't reach StudCraft."
    : s.problem
      ? s.problem
      : s.connected > 0
        ? `${s.connected} ${s.connected === 1 ? "agent is" : "agents are"} connected now.`
        : "On: agents can connect."
  const test = async () => {
    setTesting(true)
    await attempt(() => engine()?.agentsTest(), (said) => toast.success(said))
    setTesting(false)
  }
  return (
    <section aria-label="Agents can use StudCraft" className="rounded-3xl border bg-card p-6">
      <div className="flex flex-wrap items-center gap-4">
        <span className={cn("grid size-12 place-items-center rounded-2xl", s.on && !s.problem ? "bg-primary text-primary-foreground" : "bg-muted text-muted-foreground")}>
          <Plug className="size-6" />
        </span>
        <div className="min-w-0 flex-1 flex flex-col gap-1">
          <p className="text-base font-semibold">Agents can use StudCraft</p>
          <p className={cn("text-sm", s.problem ? "text-destructive" : "text-muted-foreground")}>{line}</p>
        </div>
        <Button variant="outline" onClick={() => void test()} disabled={!s.on || !!s.problem || testing}>
          {testing && <Spinner data-icon="inline-start" />}
          {testing ? "Testing…" : "Test"}
        </Button>
        <Switch checked={s.on} aria-label="Agents can use StudCraft" onCheckedChange={(on) => void attempt(() => engine()?.agentsSet(on), setStatus)} />
      </div>
      <dl className="mt-6 grid gap-4 sm:grid-cols-3">
        {[
          ["Last agent", s.agent ?? "None yet"],
          ["Last activity", s.lastSeen ? ago(s.lastSeen) : "None yet"],
          ["Last action", s.lastAction ?? "None yet"],
        ].map(([k, v]) => (
          <div key={k} className="rounded-2xl bg-muted/50 px-4 py-3">
            <dt className="text-[13px] text-muted-foreground">{k}</dt>
            <dd className="mt-0.5 truncate text-sm font-medium">{v}</dd>
          </div>
        ))}
      </dl>
      <div className="mt-5 flex flex-wrap items-center gap-2 border-t pt-4 text-sm text-muted-foreground">
        <span className="min-w-0 flex-1 break-all">Agents open and save files only in {s.folder ?? "their folder"}.</span>
        <Button variant="ghost" size="sm" onClick={() => void attempt(() => engine()?.openFolder("agents"))}>
          <FolderOpen data-icon="inline-start" />
          Open folder
        </Button>
      </div>
    </section>
  )
}

type State = { label: string; tone: "pass" | "idle" | "warn" | "fail" }

/** How each app names itself when it connects (the "Last agent"). */
const NAMES: Record<AgentApp["id"], string[]> = {
  "claude-desktop": ["claude-ai", "claude desktop"],
  claude: ["claude-code", "claude code"],
  codex: ["codex"],
  cursor: ["cursor"],
}

function stateOf(app: AgentApp, s: AgentsStatus | null, error: string | null): State {
  if (error) return { label: "Error", tone: "fail" }
  if (!app.installed && !app.setUp) return { label: "Not installed", tone: "idle" }
  if (!app.setUp) return { label: "Not set up", tone: "warn" }
  const agent = s?.agent?.toLowerCase() ?? ""
  const here = !!s && s.connected > 0 && NAMES[app.id].some((n) => agent.includes(n))
  return here ? { label: "Connected", tone: "pass" } : { label: "Set up", tone: "pass" }
}

function StateBadge({ state }: { state: State }) {
  return (
    <Badge variant={state.tone === "fail" ? "destructive" : "secondary"} className="gap-1.5">
      <span
        className={cn(
          "size-1.5 rounded-full",
          state.tone === "pass" && "bg-success",
          state.tone === "warn" && "bg-warning",
          state.tone === "idle" && "bg-muted-foreground/60",
          state.tone === "fail" && "bg-destructive",
        )}
      />
      {state.label}
    </Badge>
  )
}

function AppCard({ app, status, onChange }: { app: AgentApp; status: AgentsStatus | null; onChange: (a: AgentApp) => void }) {
  const [busy, setBusy] = useState<"setup" | "remove" | "test" | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [said, setSaid] = useState<string | null>(null)
  const state = stateOf(app, status, error)

  async function run(kind: "setup" | "remove", f: () => Promise<AgentApp>, said: string) {
    setBusy(kind)
    setError(null)
    try {
      const next = await f()
      onChange(next)
      toast.success(said)
      setSaid(kind === "setup" ? `Set up. Next: ${next.after}` : null)
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(null)
    }
  }

  async function test() {
    setBusy("test")
    setError(null)
    try {
      setSaid(await engine()!.agentTest(app.id))
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(null)
    }
  }

  return (
    <article className="flex flex-col gap-5 rounded-3xl border bg-card p-6">
      <div className="flex items-start gap-4">
        <Logo id={app.id} />
        <div className="min-w-0 flex-1 flex flex-col gap-1.5">
          <h3 className="text-base font-semibold">{app.name}</h3>
          <p className="text-sm text-muted-foreground">{ABOUT[app.id]}</p>
        </div>
        <StateBadge state={state} />
      </div>
      {error ? (
        <Alert variant="destructive">
          <TriangleAlert />
          <AlertDescription className="break-words">{error}</AlertDescription>
        </Alert>
      ) : said ? (
        <Alert>
          <Check className="text-success" />
          <AlertDescription>{said}</AlertDescription>
        </Alert>
      ) : !app.installed && !app.setUp ? (
        <p className="text-sm text-muted-foreground">{app.name} isn't on this computer. Install it, then press Set up, or set it up by hand below.</p>
      ) : null}
      {app.installed && app.config && (
        <p className="text-xs break-all text-muted-foreground">
          Settings: {app.config}. StudCraft copies this file before it changes it.
        </p>
      )}
      <div className="mt-auto flex flex-wrap items-center gap-2">
        {app.setUp ? (
          <Button variant="outline" disabled={busy !== null} onClick={() => void run("remove", () => engine()!.agentRemove(app.id), `StudCraft removed from ${app.name}`)}>
            {busy === "remove" && <Spinner data-icon="inline-start" />}
            Remove
          </Button>
        ) : (
          <Button disabled={!app.installed || busy !== null} onClick={() => void run("setup", () => engine()!.agentSetup(app.id), `StudCraft is set up in ${app.name}`)}>
            {busy === "setup" && <Spinner data-icon="inline-start" />}
            Set up
          </Button>
        )}
        <Button variant="outline" disabled={!app.setUp || busy !== null} onClick={() => void test()}>
          {busy === "test" && <Spinner data-icon="inline-start" />}
          Test
        </Button>
      </div>
      <Expander label="Manual setup">
        <Code text={app.command} said={app.id === "cursor" || app.id === "claude-desktop" ? "Settings copied" : "Command copied: run it in a terminal"} />
      </Expander>
    </article>
  )
}

function OtherCard({ command }: { command: string[] }) {
  const settings = JSON.stringify({ mcpServers: { studcraft: { command: command[0], args: command.slice(1) } } }, null, 2)
  return (
    <article className="flex flex-col gap-5 rounded-3xl border bg-card p-6">
      <div className="flex items-start gap-4">
        <Logo id="other" />
        <div className="min-w-0 flex-1 flex flex-col gap-1.5">
          <h3 className="text-base font-semibold">Other agents</h3>
          <p className="text-sm text-muted-foreground">Any agent that takes MCP servers: paste these settings into its MCP settings.</p>
        </div>
        <Badge variant="secondary">By hand</Badge>
      </div>
      <Code text={settings} said="Settings copied: paste them in your agent's MCP settings" />
    </article>
  )
}

function Agents() {
  const [apps, setApps] = useState<AgentApp[] | null>(null)
  const [status] = useAgentsStatus()
  useEffect(() => {
    void attempt(() => engine()?.agentApps(), setApps)
  }, [])
  const replace = (a: AgentApp) => setApps((list) => list?.map((x) => (x.id === a.id ? a : x)) ?? null)
  return (
    <Section title="Your agents" text="Set up adds StudCraft to the agent's settings with one click (a copy of them is kept first). Test checks that the agent reaches StudCraft.">
      <div className="grid items-start gap-4 lg:grid-cols-2">
        {apps === null
          ? Array.from({ length: 4 }, (_, i) => <Skeleton key={i} className="h-56 rounded-3xl" />)
          : apps.map((a) => <AppCard key={a.id} app={a} status={status} onChange={replace} />)}
        {apps !== null && status && <OtherCard command={status.command} />}
      </div>
    </Section>
  )
}

function Knows() {
  const [list, setList] = useState<{ root: string | null; items: SkillItem[]; warnings: string[] } | null>(null)
  const [busy, setBusy] = useState<string | null>(null)
  const load = () => void attempt(() => engine()?.skills(), setList)
  useEffect(load, [])
  const reload = () =>
    void attempt(
      () => engine()?.reloadSkills(),
      (r) => {
        toast(`Loaded ${r.loaded} skills and rules`)
        load()
      },
    )
  async function toggle(s: SkillItem, on: boolean) {
    const key = `${s.kind}:${s.name}`
    setBusy(key)
    if (await attempt(() => engine()?.skillSetEnabled(s.name, s.kind, on))) load()
    setBusy(null)
  }
  return (
    <Section
      title="What your agent knows"
      text="Skills and rules are Markdown files. Agents read the ones that are on before they design."
      action={
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" onClick={() => void copyInstructions()}>
            <ScrollText data-icon="inline-start" />
            Copy instructions
          </Button>
          <Button size="sm" variant="ghost" onClick={reload}>
            <RefreshCw data-icon="inline-start" />
            Reload
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void attempt(() => engine()?.openFolder("skills"))} disabled={!list?.root}>
            <FolderOpen data-icon="inline-start" />
            Open folder
          </Button>
        </div>
      }
    >
      {list === null ? (
        <Skeleton className="h-32 w-full rounded-2xl" />
      ) : list.items.length === 0 ? (
        <p className="rounded-2xl border border-dashed px-4 py-10 text-center text-sm text-muted-foreground">No skills or rules yet. Add Markdown files to the skills folder, then Reload.</p>
      ) : (
        <ul className="divide-y overflow-hidden rounded-2xl border bg-card">
          {list.items.map((s) => {
            const key = `${s.kind}:${s.name}`
            return (
              <li key={key} className="flex items-center gap-4 px-5 py-4">
                <span className="grid size-9 shrink-0 place-items-center rounded-xl bg-muted text-muted-foreground">
                  <ScrollText className="size-(--icon)" />
                </span>
                <div className="min-w-0 flex-1 flex flex-col gap-0.5">
                  <p className="flex flex-wrap items-center gap-2 text-sm font-medium">
                    {s.name}
                    <Badge variant="secondary">{s.kind === "skill" ? "Skill" : "Rule"}</Badge>
                    {s.example && <Badge variant="outline">Example</Badge>}
                    {s.required && <Badge variant="outline">Always on</Badge>}
                  </p>
                  <p className="text-sm text-muted-foreground">{s.description}</p>
                </div>
                {busy === key && <Spinner className="text-muted-foreground" />}
                <Switch
                  checked={s.enabled}
                  disabled={busy !== null || s.required}
                  aria-label={s.required ? `${s.name} is always on: every agent building a GUI gets it` : `${s.name} on`}
                  title={s.required ? "Always on: every agent building a GUI gets it" : undefined}
                  onCheckedChange={(on) => void toggle(s, on)}
                />
              </li>
            )
          })}
        </ul>
      )}
      {list && list.warnings.length > 0 && (
        <ul className="list-disc flex flex-col gap-1 pl-5 text-sm text-muted-foreground">
          {list.warnings.map((w, i) => (
            <li key={i}>{w}</li>
          ))}
        </ul>
      )}
    </Section>
  )
}

export function ConnectionsPage() {
  return (
    <PageMotion className="mx-auto w-full max-w-5xl flex flex-col gap-10 px-8 pt-8 pb-16">
      <header className="flex flex-col gap-1">
        <h1 className="text-2xl font-semibold tracking-tight">Connections</h1>
        <p className="text-sm text-muted-foreground">Let AI agents like Claude, Claude Code, Codex and Cursor design in StudCraft. They work in this window and you see every change.</p>
      </header>
      <StatusCard />
      <Agents />
      <Knows />
    </PageMotion>
  )
}
