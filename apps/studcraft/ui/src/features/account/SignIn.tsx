// The sign-in card: "Continue with Google" (the browser opens; Google handles the password) and
// an unticked "Send me StudCraft news and updates". Shown as the tour's second step and, when
// nobody is signed in, over the whole app (AccountGate).

import { useState } from "react"

import { auth } from "@/bridge"
import { BrandMark as ServiceMark } from "@/components/brand-logo"
import { BrandMark } from "@/components/brand-mark"
import { CircleAlert } from "@/components/icons"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Field, FieldLabel } from "@/components/ui/field"
import { Spinner } from "@/components/ui/spinner"
import { LINKS } from "@/app/links"
import { getState } from "@/app/store"
import { setAccount, useAuth } from "./auth"

export function SignIn() {
  const state = useAuth()
  const [news, setNews] = useState(false)
  const [waiting, setWaiting] = useState(false)
  const [error, setError] = useState<string | null>(state?.ended ? "Your sign-in ended. Please sign in again." : null)

  async function start() {
    setError(null)
    setWaiting(true)
    try {
      setAccount(await auth.signIn(news))
    } catch (e) {
      const text = String(e)
      setError(text === "Sign-in was cancelled." ? null : text)
    } finally {
      setWaiting(false)
    }
  }

  return (
    <div className="flex flex-col items-center py-4 text-center">
      <BrandMark className="size-12" />
      <h1 className="mt-5 text-2xl font-semibold tracking-tight">Sign in to StudCraft</h1>
      <p className="mt-2 max-w-sm text-[15px] text-muted-foreground">Use your Google account. Your browser opens to sign in, then you come back here.</p>

      <div className="mt-8 flex w-full max-w-xs flex-col gap-4">
        {waiting ? (
          <>
            <Button size="lg" variant="outline" className="w-full" disabled>
              <Spinner data-icon="inline-start" />
              Waiting for your browser…
            </Button>
            <p className="text-sm text-muted-foreground">Finish signing in on the page that opened. If no page opened, cancel and try again.</p>
            <Button variant="ghost" className="self-center" onClick={() => void auth.cancel()}>
              Cancel
            </Button>
          </>
        ) : (
          <Button size="lg" variant="outline" className="w-full" onClick={() => void start()} autoFocus>
            <ServiceMark id="google" className="size-(--icon)" />
            Continue with Google
          </Button>
        )}
        <Field orientation="horizontal" data-disabled={waiting || undefined}>
          <Checkbox id="news" checked={news} disabled={waiting} onCheckedChange={(on) => setNews(on === true)} />
          <FieldLabel htmlFor="news" className="font-normal text-muted-foreground">
            Send me StudCraft news and updates
          </FieldLabel>
        </Field>
      </div>

      {error && (
        <Alert variant="destructive" className="mt-6 max-w-sm">
          <CircleAlert />
          <AlertTitle>Sign-in didn't finish</AlertTitle>
          <AlertDescription>{error}</AlertDescription>
        </Alert>
      )}

      <p className="mt-8 max-w-sm text-[13px] text-muted-foreground">
        StudCraft keeps your email, your sign-up date and your news choice. See the{" "}
        <button type="button" className="underline underline-offset-2 hover:text-foreground" onClick={() => void openPrivacy()}>
          privacy policy
        </button>
        .
      </p>
    </div>
  )
}

async function openPrivacy() {
  try {
    await getState().engine?.openLink(LINKS.privacy)
  } catch {
    // The page simply doesn't open; nothing to undo.
  }
}
