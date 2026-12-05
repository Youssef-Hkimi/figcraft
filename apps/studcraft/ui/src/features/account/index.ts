// Account: Google sign-in (required once, then remembered and working offline) and
// Settings → Account. Shown only when this copy of StudCraft has sign-in built in
// (`apps/studcraft/.env.local`, see docs/plan-google-sign-in.md).

import type { Feature } from "@/app/feature"
import { UserRound } from "@/components/icons"
import { AccountGate } from "./AccountGate"
import { AccountSection } from "./AccountSection"
import { signInBuiltIn } from "./auth"

export const account: Feature = {
  id: "account",
  settingsSection: { id: "account", label: "Account", icon: UserRound, order: 5, element: AccountSection, shown: signInBuiltIn },
  root: AccountGate,
}
