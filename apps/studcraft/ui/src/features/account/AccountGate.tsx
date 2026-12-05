// When sign-in is built in and nobody is signed in, the sign-in card covers the whole app (after
// the welcome tour, which has its own sign-in step). Without sign-in built in, nothing shows.

import { AnimatePresence, motion } from "motion/react"

import { useSettings } from "@/app/settings"
import { SignIn } from "./SignIn"
import { useAuth } from "./auth"

export function AccountGate() {
  const state = useAuth()
  const tourDone = useSettings((s) => s.onboardingDone)
  const show = state?.configured === true && !state.account && tourDone === true

  return (
    <AnimatePresence>
      {show && (
        <motion.div
          key="sign-in"
          role="dialog"
          aria-modal="true"
          aria-label="Sign in to StudCraft"
          className="fixed inset-0 z-50 grid place-items-center overflow-y-auto bg-background p-6"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
        >
          <div className="w-full max-w-lg rounded-3xl border bg-card p-8 shadow-xl sm:p-10">
            <SignIn />
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  )
}
