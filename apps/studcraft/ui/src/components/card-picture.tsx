// A picture of a screen or component, made by the engine (`app/cards.ts`), in a 16:10 box.

import { Image as ImageIcon } from "@/components/icons"

import type { Card } from "@/bridge"
import { useThumbnail } from "@/app/cards"
import { cn } from "@/lib/utils"

export function CardPicture({ card, width = 320, className }: { card: Card; width?: number; className?: string }) {
  const src = useThumbnail(card.id, width)
  return (
    <div className={cn("grid aspect-[16/10] place-items-center overflow-hidden rounded-xl bg-muted/60", className)}>
      {src ? <img src={src} alt="" className="max-h-full max-w-full object-contain" /> : <ImageIcon className="size-5 text-muted-foreground/50" />}
    </div>
  )
}
