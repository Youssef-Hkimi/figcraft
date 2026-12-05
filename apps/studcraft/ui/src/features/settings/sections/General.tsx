// General: open with Windows, and the theme.

import { Monitor, Moon, Sun } from "@/components/icons"

import type { UserSettings } from "@/bridge"
import { setSettings, useSettings } from "@/app/settings"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import { Switch } from "@/components/ui/switch"
import { cn } from "@/lib/utils"
import { Group, Row, SectionTitle } from "../parts"

const THEMES: { id: UserSettings["theme"]; label: string; icon: typeof Sun; text: string }[] = [
  { id: "dark", label: "Dark", icon: Moon, text: "Easy on the eyes" },
  { id: "light", label: "Light", icon: Sun, text: "Bright and crisp" },
  { id: "system", label: "System", icon: Monitor, text: "Follow Windows" },
]

export function General() {
  const startWithWindows = useSettings((s) => s.startWithWindows)
  const theme = useSettings((s) => s.theme)

  return (
    <div className="flex flex-col gap-8">
      <SectionTitle title="General" text="How StudCraft starts and looks." />
      <Group>
        <Row htmlFor="start-with-windows" title="Open StudCraft when Windows starts" text="StudCraft opens by itself after you sign in to Windows.">
          <Switch id="start-with-windows" checked={startWithWindows ?? false} disabled={startWithWindows === null} onCheckedChange={(on) => void setSettings({ startWithWindows: on })} />
        </Row>
      </Group>
      <Group title="Theme" className="p-4">
        <RadioGroup
          aria-label="Theme"
          value={theme ?? undefined}
          onValueChange={(v) => void setSettings({ theme: v as UserSettings["theme"] })}
          className="grid grid-cols-1 gap-3 sm:grid-cols-3"
        >
          {THEMES.map((t) => (
            <label
              key={t.id}
              className={cn(
                "flex cursor-pointer items-start gap-3 rounded-xl border p-4 transition-colors hover:bg-accent/50",
                theme === t.id && "border-primary bg-accent/40"
              )}
            >
              <RadioGroupItem value={t.id} className="mt-0.5" />
              <span className="flex flex-col gap-1">
                <span className="flex items-center gap-2 text-sm font-medium">
                  <t.icon className="size-(--icon) text-muted-foreground" />
                  {t.label}
                </span>
                <span className="block text-sm text-muted-foreground">{t.text}</span>
              </span>
            </label>
          ))}
        </RadioGroup>
      </Group>
    </div>
  )
}
