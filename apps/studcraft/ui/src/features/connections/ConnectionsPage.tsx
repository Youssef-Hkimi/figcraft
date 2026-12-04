// Connections (prototype v4's page, with real data): let agents use StudCraft (the window's
// agents channel, `agents.rs`), set StudCraft up in Claude Code or Codex with their own command,
// test the whole way in, and see what agents know (the skills and rules).

import { useEffect, useState, type ReactNode } from "react"
import { Bot, Copy, FolderOpen, Plug, RefreshCw, ScrollText, Terminal } from "lucide-react"
import { toast } from "sonner"

import type { AgentApp, SkillItem } from "@/bridge"
import { PageMotion } from "@/components/page-motion"
import { StatusDot } from "@/components/status-dot"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { ago, copyInstructions, copyText, useAgentsStatus } from "@/app/agents"
import { getState } from "@/app/store"

function Block({ title, text, children, action }: { title: string; text?: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <section className="space-y-3">
      <div className="flex flex-wrap items-end justify-between gap-2">
        <div>
          <h2 className="text-sm font-semibold">{title}</h2>
          {text && <p className="text-sm text-muted-foreground">{text}</p>}
        </div>
        {action}
      </div>
      {children}
    </section>
  )
}

const engine = () => getState().engine

async function attempt<T>(f: () => Promise<T> | undefined, ok?: (v: T) => void) {
  try {
    const v = await f()
    if (v !== undefined) ok?.(v)
  } catch (e) {
    toast.error(String(e))
  }
}

function Switch() {
  const [s, setStatus] = useAgentsStatus()
  const [testing, setTesting] = useState(false)
  if (!s) return null
  const line = !s.on
    ? "Off: agents can't reach StudCraft."
    : s.problem
      ? s.problem
      : s.connected > 0
        ? `${s.connected} ${s.connected === 1 ? "agent is" : "agents are"} connected now.`
        : "On: agents can connect."
  const test = async () => {
    setTesting(true)
    await attempt(() => engine()?.agentsTest(), (said) => toast(said))
    setTesting(false)
  }
  return (
    <div className="rounded-2xl border bg-card p-4">
      <div className="flex flex-wrap items-center gap-3">
        <span className="grid size-9 place-items-center rounded-xl border bg-background">
          <Plug className="size-4" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="flex items-center gap-2 text-sm font-medium">
            <StatusDot state={!s.on ? "none" : s.problem ? "fail" : "pass"} />
            Let agents use StudCraft
          </p>
          <p className="text-sm text-muted-foreground">{line}</p>
        </div>
        <Button variant="outline" size="sm" onClick={() => void test()} disabled={!s.on || !!s.problem || testing}>
          {testing ? "Testing…" : "Test it"}
        </Button>
        <Button size="sm" variant={s.on ? "secondary" : "default"} onClick={() => void attempt(() => engine()?.agentsSet(!s.on), setStatus)}>
          {s.on ? "Turn off" : "Turn on"}
        </Button>
      </div>
      <dl className="mt-4 grid gap-x-6 gap-y-2 text-sm sm:grid-cols-3">
        <div>
          <dt className="text-xs text-muted-foreground">Last agent</dt>
          <dd className="truncate">{s.agent ?? "None yet"}</dd>
        </div>
        <div>
          <dt className="text-xs text-muted-foreground">Last heard from</dt>
          <dd>{ago(s.lastSeen)}</dd>
        </div>
        <div>
          <dt className="text-xs text-muted-foreground">Last action</dt>
          <dd className="truncate">{s.lastAction ?? "None yet"}</dd>
        </div>
      </dl>
      <div className="mt-4 flex flex-wrap items-center gap-2 border-t pt-3 text-sm text-muted-foreground">
        <span className="min-w-0 flex-1 truncate" title={s.folder ?? ""}>
          Agents open and save files only in {s.folder ?? "their folder"}.
        </span>
        <Button variant="ghost" size="sm" onClick={() => void attempt(() => engine()?.openFolder("agents"))}>
          <FolderOpen data-icon="inline-start" />
          Open folder
        </Button>
      </div>
    </div>
  )
}

function AppCard({ app, onChange }: { app: AgentApp; onChange: (a: AgentApp) => void }) {
  const [busy, setBusy] = useState(false)
  const act = async (f: () => Promise<AgentApp> | undefined, said: string) => {
    setBusy(true)
    await attempt(f, (a) => {
      onChange(a)
      toast(said)
    })
    setBusy(false)
  }
  return (
    <div className="flex flex-col gap-3 rounded-2xl border bg-card p-4">
      <div className="flex items-center gap-3">
        <span className="grid size-9 place-items-center rounded-xl border bg-background">
          <Bot className="size-4" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="text-sm font-medium">{app.name}</p>
          <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
            <StatusDot state={app.setUp ? "pass" : "none"} />
            {app.setUp ? "Set up" : app.installed ? "Not set up" : "Not installed on this computer"}
          </p>
        </div>
        {app.installed &&
          (app.setUp ? (
            <Button size="sm" variant="ghost" disabled={busy} onClick={() => void act(() => engine()?.agentRemove(app.id), `StudCraft removed from ${app.name}`)}>
              Remove
            </Button>
          ) : (
            <Button size="sm" disabled={busy} onClick={() => void act(() => engine()?.agentSetup(app.id), `StudCraft set up in ${app.name}: start a new chat there`)}>
              {busy ? "Setting up…" : "Set up"}
            </Button>
          ))}
      </div>
      {!app.installed && (
        <div className="space-y-1.5">
          <p className="text-xs text-muted-foreground">Once {app.name} is installed, Set up appears here. Or run this in a terminal:</p>
          <div className="flex items-start gap-2 rounded-lg bg-muted px-2 py-1.5">
            <code className="min-w-0 flex-1 text-xs break-all">{app.command}</code>
            <Button size="icon-xs" variant="ghost" aria-label="Copy the command" onClick={() => void copyText(app.command, "Command copied")}>
              <Copy />
            </Button>
          </div>
        </div>
      )}
    </div>
  )
}

function OtherCard({ command }: { command: string[] }) {
  const settings = JSON.stringify({ mcpServers: { studcraft: { command: command[0], args: command.slice(1) } } }, null, 2)
  return (
    <div className="flex flex-col gap-3 rounded-2xl border bg-card p-4">
      <div className="flex items-center gap-3">
        <span className="grid size-9 place-items-center rounded-xl border bg-background">
          <Terminal className="size-4" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="text-sm font-medium">Other agents</p>
          <p className="text-xs text-muted-foreground">Any agent that takes MCP servers</p>
        </div>
        <Button size="sm" variant="outline" onClick={() => void copyText(settings, "Settings copied: paste them in your agent's MCP settings")}>
          <Copy data-icon="inline-start" />
          Copy settings
        </Button>
      </div>
      <pre className="overflow-auto rounded-lg bg-muted px-3 py-2 text-xs">{settings}</pre>
    </div>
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
    <Block title="Your agents" text="StudCraft adds itself with the agent's own command. Start a new chat in the agent afterwards.">
      <div className="grid gap-3 md:grid-cols-2">
        {apps === null ? <p className="text-sm text-muted-foreground">Looking for Claude Code and Codex…</p> : apps.map((a) => <AppCard key={a.id} app={a} onChange={replace} />)}
        {status && <OtherCard command={status.command} />}
      </div>
    </Block>
  )
}

function Knows() {
  const [list, setList] = useState<{ root: string | null; items: SkillItem[]; warnings: string[] } | null>(null)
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
  return (
    <Block
      title="What your agent knows"
      text="Skills and rules are Markdown files. Agents read the ones that are on before they design."
      action={
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" onClick={() => void copyInstructions()}>
            <ScrollText data-icon="inline-start" />
            Copy instructions for my agent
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
      {list === null ? null : list.items.length === 0 ? (
        <p className="rounded-2xl border border-dashed px-4 py-8 text-center text-sm text-muted-foreground">No skills or rules yet. Add Markdown files to the skills folder, then Reload.</p>
      ) : (
        <ul className="divide-y overflow-hidden rounded-xl border bg-card">
          {list.items.map((s) => (
            <li key={`${s.kind}:${s.name}`} className="flex items-center gap-3 px-3 py-2.5 text-sm">
              <StatusDot state={s.enabled ? "pass" : "none"} />
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{s.name}</p>
                <p className="truncate text-xs text-muted-foreground">{s.description}</p>
              </div>
              {s.example && <Badge variant="outline">Example</Badge>}
              <Badge variant="secondary">{s.kind === "skill" ? "Skill" : "Rule"}</Badge>
              <span className="w-8 text-right text-xs text-muted-foreground">{s.enabled ? "On" : "Off"}</span>
            </li>
          ))}
        </ul>
      )}
      {list && list.warnings.length > 0 && (
        <ul className="list-disc space-y-1 pl-5 text-xs text-muted-foreground">
          {list.warnings.map((w, i) => (
            <li key={i}>{w}</li>
          ))}
        </ul>
      )}
    </Block>
  )
}

export function ConnectionsPage() {
  return (
    <PageMotion className="mx-auto w-full max-w-4xl space-y-8 px-6 pt-8 pb-12">
      <header>
        <h1 className="text-2xl font-semibold tracking-tight">Connections</h1>
        <p className="mt-1 text-sm text-muted-foreground">Let AI agents like Claude Code and Codex design in StudCraft. They work in this window and you see every change.</p>
      </header>
      <Switch />
      <Agents />
      <Knows />
    </PageMotion>
  )
}
