// A check's dot (prototype v4's StatusDot): passed, problems, or nothing checked. Its meaning is
// also in words next to it or in its tooltip, never the colour alone.

import { cn } from "@/lib/utils"

export type DotState = "pass" | "fail" | "warn" | "none"

export function StatusDot({ state, className }: { state: DotState; className?: string }) {
  return (
    <span
      aria-hidden
      className={cn(
        "inline-block size-2 shrink-0 rounded-full",
        state === "pass" && "bg-success",
        state === "fail" && "bg-destructive",
        state === "warn" && "bg-warning",
        state === "none" && "bg-muted-foreground/30",
        className,
      )}
    />
  )
}
