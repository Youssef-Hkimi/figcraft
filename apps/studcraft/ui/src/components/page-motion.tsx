import type { ReactNode } from "react"
import { motion } from "motion/react"
import { spring } from "@/lib/motion"

/** Every page and tab slides in the same way. */
export function PageMotion({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <motion.div className={className} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={spring}>
      {children}
    </motion.div>
  )
}
