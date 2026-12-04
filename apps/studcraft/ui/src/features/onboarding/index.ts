// Onboarding: the welcome tour (Welcome, Highlights, Connect your agent, First project; skippable
// at every step), first-time tips, and Help in the top bar (Replay the tour, Show tips again).

import type { Feature } from "@/app/feature"
import { HelpMenu } from "./HelpMenu"
import { OnboardingRoot } from "./OnboardingRoot"

export const onboarding: Feature = {
  id: "onboarding",
  topBar: { order: 100, element: HelpMenu },
  root: OnboardingRoot,
}
