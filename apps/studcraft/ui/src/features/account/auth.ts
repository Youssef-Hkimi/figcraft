// Who is signed in, read once at start-up and kept here for every screen (the sign-in screen,
// the tour's sign-in step and Settings → Account).

import { useSyncExternalStore } from "react"

import { auth, type Account, type AuthState } from "@/bridge"

let state: AuthState | null = null
let loading: Promise<void> | null = null
const listeners = new Set<() => void>()

function set(next: AuthState) {
  state = next
  listeners.forEach((l) => l())
}

/** Read who is signed in (once; later calls wait for the same answer). */
export function loadAuth(): Promise<void> {
  loading ??= auth
    .status()
    .then(set)
    .catch(() => set({ configured: false, account: null, offline: false, ended: false }))
  return loading
}

/** The sign-in state; `null` while it's being read. */
export function useAuth(): AuthState | null {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l)
      void loadAuth()
      return () => listeners.delete(l)
    },
    () => state
  )
}

/** Sign-in is built into this copy (known once the state was read). */
export function signInBuiltIn(): boolean {
  return state?.configured === true
}

export function setAccount(account: Account | null) {
  set({ configured: state?.configured ?? true, account, offline: false, ended: false })
}
