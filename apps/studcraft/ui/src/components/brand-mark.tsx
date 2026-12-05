// StudCraft's logo (the owner's design, `apps/studcraft/brand/`): a hexagon with a B cut out, on a
// square tile. Light theme: white tile, black mark; dark theme: black tile, white mark (colours
// `--logo-tile` and `--logo-mark` in index.css). A thin border keeps the tile's edge visible on
// cards of the same colour. Size it with a `size-*` class.

import { cn } from "@/lib/utils"

const MARK =
  "M498.721 24.193L726.691 155.795C782.532 188.052 816.941 247.642 816.941 312.123L816.941 575.359C816.941 639.84 782.532 699.43 726.691 731.687L498.721 863.289C442.879 895.546 374.061 895.546 318.22 863.289L90.25 731.687C34.409 699.43 0 639.84 0 575.359L0 312.123C0 247.642 34.409 188.052 90.25 155.795L318.22 24.193C374.061 -8.064 442.879 -8.064 498.721 24.193ZM462.58 423.536L689.458 292.54C719.227 275.344 756.427 299.633 756.427 336.244L756.427 421.889C756.427 431.773 753.334 441.959 747.484 451.255L718.824 496.876C717.193 499.464 717.983 502.793 720.27 502.978L717.059 502.725C739.769 504.541 757.267 535.201 757.267 573.174L757.267 584.991C757.267 624.51 739.5 659.104 710.655 675.712L490.265 802.623C464.362 817.55 432.004 793.244 432.004 758.852L432.004 476.486C432.004 454.633 443.653 434.445 462.58 423.536Z"

export function BrandMark({ className }: { className?: string }) {
  return (
    <span aria-hidden="true" className={cn("inline-grid shrink-0 place-items-center rounded-[7%] border border-border bg-(--logo-tile) text-(--logo-mark)", className)}>
      <svg viewBox="0 0 816.941 887.482" className="h-[78%] w-auto" fill="currentColor">
        <path fillRule="evenodd" d={MARK} />
      </svg>
    </span>
  )
}
