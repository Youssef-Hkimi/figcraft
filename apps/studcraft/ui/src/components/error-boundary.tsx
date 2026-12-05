// When a part of the interface fails, say so and offer a reload, never a blank window.

import { Component, type ReactNode } from "react"
import { RotateCcw, TriangleAlert } from "@/components/icons"

import { Button } from "@/components/ui/button"

export class ErrorBoundary extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null }

  static getDerivedStateFromError(error: Error) {
    return { error }
  }

  render() {
    if (!this.state.error) return this.props.children
    return (
      <div role="alert" className="grid h-svh place-items-center bg-background p-6 text-foreground">
        <div className="w-full max-w-md space-y-4 rounded-3xl border bg-card p-8 text-center shadow-xl">
          <span className="mx-auto grid size-12 place-items-center rounded-2xl bg-destructive/10 text-destructive">
            <TriangleAlert className="size-6" />
          </span>
          <h1 className="text-xl font-semibold tracking-tight">Something went wrong</h1>
          <p className="text-sm text-muted-foreground">StudCraft's window hit a problem. Your open files are kept by the engine; reloading the window brings them back.</p>
          <p className="rounded-xl bg-muted px-3 py-2 text-left font-mono text-xs break-words text-muted-foreground">{this.state.error.message}</p>
          <Button onClick={() => window.location.reload()}>
            <RotateCcw />
            Reload the window
          </Button>
        </div>
      </div>
    )
  }
}
