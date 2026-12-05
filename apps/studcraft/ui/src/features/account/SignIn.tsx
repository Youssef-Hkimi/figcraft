// The sign-in card: "Continue with Google" (the browser opens; Google handles the password) and
// an unticked "Send me StudCraft news and updates". Shown as the tour's second step and, when
// nobody is signed in, over the whole app (AccountGate).

import { useState } from "react"
import { AnimatePresence, motion } from "motion/react"

import { auth } from "@/bridge"
import { BrandLogo } from "@/components/brand-logo"
import { BrandMark } from "@/components/brand-mark"
import { CircleAlert, Loader2 } from "@/components/icons"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Label } from "@/components/ui/label"
import { LINKS } from "@/app/links"
import { getState } from "@/app/store"
import { spring } from "@/lib/motion"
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

      <div className="mt-8 w-full max-w-xs space-y-4">
        {waiting ? (
          <div className="space-y-3" role="status">
            <div className="flex h-10 items-center justify-center gap-2 rounded-lg border bg-card text-sm">
              <Loader2 className="size-(--icon) animate-spin" />
              Waiting for your browser…
            </div>
            <p className="text-sm text-muted-foreground">Finish signing in on the page that opened. If no page opened, cancel and try again.</p>
            <div className="flex justify-center gap-2">
              <Button variant="outline" size="sm" onClick={() => void auth.cancel()}>
                Cancel
              </Button>
            </div>
          </div>
        ) : (
          <Button size="lg" variant="outline" className="w-full gap-3" onClick={() => void start()} autoFocus>
            <BrandLogo id="google" size={18} />
            Continue with Google
          </Button>
        )}
        <div className="flex items-start gap-3 text-left">
          <Checkbox id="news" checked={news} disabled={waiting} onCheckedChange={(on) => setNews(on === true)} className="mt-0.5" />
          <Label htmlFor="news" className="text-sm leading-snug font-normal text-muted-foreground">
            Send me StudCraft news and updates
          </Label>
        </div>
      </div>

      <AnimatePresence>
        {error && (
          <motion.p
            role="alert"
            initial={{ opacity: 0, y: 4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0 }}
            transition={spring}
            className="mt-6 flex max-w-sm items-start gap-2 rounded-lg border border-destructive/40 bg-destructive/5 px-3 py-2 text-left text-sm text-destructive"
          >
            <CircleAlert className="mt-0.5 size-(--icon) shrink-0" />
            {error}
          </motion.p>
        )}
      </AnimatePresence>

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
