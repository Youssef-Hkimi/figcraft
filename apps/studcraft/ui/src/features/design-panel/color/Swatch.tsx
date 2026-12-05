// A paint's swatch (FigCraft's `widgets.rs` `paint_swatch`): a solid colour (left half opaque,
// right half with its alpha), a gradient, or an image or pattern by its icon, over a checkerboard.
// The CSS comes from the bridge (`PaintView.swatch`, `ColorView.css`).

import type { CSSProperties } from "react"
import { Grid2x2, Image } from "@/components/icons"

import type { ColorView, PaintView } from "@/design-model/paints"
import { cn } from "@/lib/utils"

/** A checkerboard under transparent colours, in theme colours (`size`: one square's side). */
export function checker(size: number): CSSProperties {
  return {
    backgroundImage: "repeating-conic-gradient(var(--muted-foreground) 0 25%, var(--background) 0 50%)",
    backgroundSize: `${size * 2}px ${size * 2}px`,
  }
}

/** The swatch of `paint`, or of a plain `color`. */
export function Swatch({ paint, color, size = 16, className }: { paint?: PaintView | null; color?: ColorView | null; size?: number; className?: string }) {
  const css = color ? `linear-gradient(${color.css}, ${color.css})` : paint?.swatch
  const Icon = paint?.kind === "image" ? Image : paint?.kind === "pattern" ? Grid2x2 : null
  return (
    <span
      aria-hidden
      className={cn("relative inline-block shrink-0 overflow-hidden rounded-[2px] ring-1 ring-border ring-inset", className)}
      style={{ width: size, height: size, ...checker(size / 4) }}
    >
      {css && <span className="absolute inset-0" style={{ backgroundImage: css }} />}
      {Icon && (
        <span className="absolute inset-0 grid place-items-center bg-muted-foreground text-background">
          <Icon className="size-(--icon-dense)" strokeWidth={1.5} />
        </span>
      )}
    </span>
  )
}
