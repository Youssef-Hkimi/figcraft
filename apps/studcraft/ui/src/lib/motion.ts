import type { Transition } from "motion/react"

// One spring for every state change: about 250 ms, a little bounce.
export const spring: Transition = { type: "spring", duration: 0.25, bounce: 0.15 }
export const springSlow: Transition = { type: "spring", duration: 0.3, bounce: 0.2 }

export const fadeUp = {
  initial: { opacity: 0, y: 8 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0, y: -8 },
  transition: spring,
}
