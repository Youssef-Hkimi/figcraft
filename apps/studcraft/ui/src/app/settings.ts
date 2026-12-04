// The person's settings, shared by every feature (Settings window, theme, autosave, Home's pins…).
// They live in one file on the Rust side (`crates/studcraft-core/src/user.rs`); this keeps the last
// copy it sent and changes them through the bridge, so a change is saved at once.

import { useSyncExternalStore } from "react"
import { toast } from "sonner"

import type { UserSettings } from "@/bridge"
import { getState } from "@/app/store"

let current: UserSettings | null = null
let loading: Promise<UserSettings | null> | null = null
const subscribers = new Set<() => void>()

function publish(next: UserSettings) {
  current = next
  for (const fn of subscribers) fn()
}

/** Read the settings file (once; later calls share the first read). */
export function loadSettings(): Promise<UserSettings | null> {
  if (current) return Promise.resolve(current)
  const engine = getState().engine
  if (!engine) return Promise.resolve(null)
  loading ??= engine
    .settings()
    .then((s) => {
      publish(s)
      return s
    })
    .catch((e) => {
      loading = null
      toast.error("Couldn't read your settings", { description: String(e) })
      return null
    })
  return loading
}

/** Change settings; on an error the old values stay and a toast says why. */
export async function setSettings(patch: Partial<UserSettings>): Promise<boolean> {
  const engine = getState().engine
  if (!engine) return false
  try {
    publish(await engine.setSettings(patch))
    return true
  } catch (e) {
    toast.error("That setting wasn't saved", { description: String(e) })
    return false
  }
}

export function getSettings(): UserSettings | null {
  return current
}

function subscribe(fn: () => void) {
  subscribers.add(fn)
  return () => {
    subscribers.delete(fn)
  }
}

/** One part of the settings (`null` until they are read); re-renders when it changes. */
export function useSettings<T>(pick: (s: UserSettings) => T): T | null {
  return useSyncExternalStore(subscribe, () => (current ? pick(current) : null))
}
