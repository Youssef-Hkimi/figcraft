// Agents: a way to Connections, and what Send to Studio does with a finished screen.

import { ArrowRight, Bot } from "@/components/icons"

import type { UserSettings } from "@/bridge"
import { go } from "@/app/nav"
import { setSettings, useSettings } from "@/app/settings"
import { Button } from "@/components/ui/button"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import { cn } from "@/lib/utils"
import { Group, SectionTitle } from "../parts"

const MODES: { id: UserSettings["sendMode"]; label: string; text: string }[] = [
  { id: "review", label: "Review first", text: "Send to Studio shows the checks for each device, then you send it." },
  { id: "auto", label: "Send automatically", text: "Send to Studio saves the file for Studio at once, with Undo for a few seconds." },
]

export function Agents() {
  const mode = useSettings((s) => s.sendMode)
  return (
    <div className="flex flex-col gap-8">
      <SectionTitle title="Agents" text="The AI agents that design with you, and how their screens reach Roblox Studio." />

      <Group>
        <div className="flex flex-wrap items-center gap-4 px-5 py-4">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-muted">
            <Bot className="size-5" />
          </span>
          <div className="min-w-0 flex-1 basis-56 flex flex-col gap-1">
            <p className="text-sm font-medium">Connect your agent</p>
            <p className="text-sm text-muted-foreground">Set up Claude Code, Codex and other agents, test them and choose what they know.</p>
          </div>
          <Button variant="outline" size="sm" onClick={() => go("/connections")}>
            Open Connections
            <ArrowRight data-icon="inline-end" />
          </Button>
        </div>
      </Group>

      <Group title="Send to Studio" className="p-4">
        <RadioGroup aria-label="Send to Studio" value={mode ?? undefined} onValueChange={(v) => void setSettings({ sendMode: v as UserSettings["sendMode"] })}>
          {MODES.map((m) => (
            <label
              key={m.id}
              className={cn("flex cursor-pointer items-start gap-3 rounded-xl border p-4 transition-colors hover:bg-accent/50", mode === m.id && "border-primary bg-accent/40")}
            >
              <RadioGroupItem value={m.id} className="mt-0.5" />
              <span className="flex flex-col gap-1">
                <span className="block text-sm font-medium">{m.label}</span>
                <span className="block text-sm text-muted-foreground">{m.text}</span>
              </span>
            </label>
          ))}
        </RadioGroup>
      </Group>
    </div>
  )
}
