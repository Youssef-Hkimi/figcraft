// The Settings window's building blocks: a section's title, a group of rows, one setting's row.

import type { ReactNode } from "react"

import { cn } from "@/lib/utils"

export function SectionTitle({ title, text }: { title: string; text?: string }) {
  return (
    <header className="flex flex-col gap-1">
      <h2 className="text-xl font-semibold tracking-tight">{title}</h2>
      {text && <p className="text-sm text-muted-foreground">{text}</p>}
    </header>
  )
}

/** Rows in one rounded box, divided by lines; `title` above it. */
export function Group({ title, children, className }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <section className="flex flex-col gap-2.5">
      {title && <h3 className="px-1 text-sm font-medium text-muted-foreground">{title}</h3>}
      <div className={cn("divide-y rounded-2xl border bg-card", className)}>{children}</div>
    </section>
  )
}

/** One setting: what it is on the left, its control on the right (below it on narrow windows). */
export function Row({ title, text, children, htmlFor }: { title: string; text?: ReactNode; children?: ReactNode; htmlFor?: string }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 px-5 py-4">
      <div className="flex min-w-0 flex-1 basis-64 flex-col gap-1">
        <label htmlFor={htmlFor} className="block text-sm font-medium">
          {title}
        </label>
        {text && <div className="text-sm text-muted-foreground">{text}</div>}
      </div>
      {children && <div className="flex shrink-0 items-center gap-2">{children}</div>}
    </div>
  )
}

/** A folder path shown in full, wrapping, in the monospace face. */
export function PathText({ path, empty }: { path: string | null | undefined; empty: string }) {
  return path ? <span className="font-mono text-[13px] break-all text-foreground/80">{path}</span> : <span>{empty}</span>
}

/** Sizes as people read them: "0 bytes", "12 KB", "3.4 MB". */
export function bytes(n: number): string {
  if (n < 1024) return `${n} bytes`
  const units = ["KB", "MB", "GB"]
  let v = n / 1024
  let i = 0
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024
    i++
  }
  return `${v < 10 ? v.toFixed(1) : Math.round(v)} ${units[i]}`
}
