// Settings → Account: the signed-in person's picture, name and email, when they joined, the news
// switch, Sign out, and Delete my account (with a confirm).

import { useState } from "react"
import { toast } from "sonner"

import { auth } from "@/bridge"
import { LogOut, Trash2, WifiOff } from "@/components/icons"
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Alert, AlertDescription } from "@/components/ui/alert"
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar"
import { Button } from "@/components/ui/button"
import { Spinner } from "@/components/ui/spinner"
import { Switch } from "@/components/ui/switch"
import { Group, Row, SectionTitle } from "@/features/settings/parts"
import { setAccount, useAuth } from "./auth"

function initials(name: string | null, email: string) {
  const from = (name ?? email).trim()
  const parts = from.split(/\s+/).filter(Boolean)
  return (parts.length > 1 ? parts[0][0] + parts[1][0] : from.slice(0, 2)).toUpperCase()
}

function joined(iso: string) {
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? null : d.toLocaleDateString(undefined, { year: "numeric", month: "long", day: "numeric" })
}

export function AccountSection() {
  const state = useAuth()
  const account = state?.account
  const [busy, setBusy] = useState<"news" | "out" | "delete" | null>(null)
  const [confirm, setConfirm] = useState(false)

  if (!account) return <SectionTitle title="Account" text="You're not signed in." />

  async function news(on: boolean) {
    setBusy("news")
    try {
      setAccount(await auth.setNews(on))
    } catch (e) {
      toast.error("Your news choice wasn't saved", { description: String(e) })
    } finally {
      setBusy(null)
    }
  }

  async function signOut() {
    setBusy("out")
    await auth.signOut().catch(() => {})
    setBusy(null)
    setAccount(null)
  }

  async function remove() {
    setBusy("delete")
    try {
      await auth.deleteAccount()
      setConfirm(false)
      toast.success("Your account was deleted")
      setAccount(null)
    } catch (e) {
      toast.error("Your account wasn't deleted", { description: String(e) })
    } finally {
      setBusy(null)
    }
  }

  const since = joined(account.createdAt)
  return (
    <div className="flex flex-col gap-8">
      <SectionTitle title="Account" text="The Google account you signed in with." />
      {state.offline && (
        <Alert>
          <WifiOff />
          <AlertDescription>You're offline. StudCraft still works; account changes need the internet.</AlertDescription>
        </Alert>
      )}
      <section className="flex items-center gap-4 rounded-2xl border bg-card p-6">
        <Avatar className="size-14">
          {account.picture && <AvatarImage src={account.picture} alt="" referrerPolicy="no-referrer" />}
          <AvatarFallback className="text-base">{initials(account.name, account.email)}</AvatarFallback>
        </Avatar>
        <div className="flex min-w-0 flex-col gap-0.5">
          {account.name && <h3 className="truncate text-base font-semibold">{account.name}</h3>}
          <p className="truncate text-sm">{account.email}</p>
          {since && <p className="text-sm text-muted-foreground">Member since {since}</p>}
        </div>
      </section>
      <Group>
        <Row htmlFor="account-news" title="StudCraft news and updates" text="Now and then, an email about new features. No spam.">
          <Switch id="account-news" checked={account.news} disabled={busy !== null || state.offline} onCheckedChange={(on) => void news(on)} />
        </Row>
        <Row title="Sign out" text="StudCraft asks you to sign in again next time.">
          <Button variant="outline" disabled={busy !== null} onClick={() => void signOut()}>
            {busy === "out" ? <Spinner data-icon="inline-start" /> : <LogOut data-icon="inline-start" />}
            Sign out
          </Button>
        </Row>
        <Row title="Delete my account" text="Removes your account and everything StudCraft keeps about you. Your design files stay on this computer.">
          <Button variant="destructive" disabled={busy !== null || state.offline} onClick={() => setConfirm(true)}>
            <Trash2 data-icon="inline-start" />
            Delete my account
          </Button>
        </Row>
      </Group>

      <AlertDialog open={confirm} onOpenChange={(o) => !o && busy !== "delete" && setConfirm(false)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Delete your StudCraft account?</AlertDialogTitle>
            <AlertDialogDescription>
              Your account ({account.email}) and your news choice are deleted for good. This can't be undone. Your design files on this computer are not touched.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={busy === "delete"}>Keep my account</AlertDialogCancel>
            <AlertDialogAction variant="destructive" disabled={busy === "delete"} onClick={() => void remove()}>
              {busy === "delete" && <Spinner data-icon="inline-start" />}
              {busy === "delete" ? "Deleting…" : "Delete my account"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}
