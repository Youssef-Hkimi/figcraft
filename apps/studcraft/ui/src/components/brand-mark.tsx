/** StudCraft's mark: four blocks (prototype v4's own art). */
export function BrandMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 32 32" className={className} aria-hidden="true">
      <rect x="2" y="2" width="28" height="28" rx="7" className="fill-primary" />
      <rect x="8.5" y="8.5" width="6.5" height="6.5" rx="1.2" className="fill-primary-foreground" />
      <rect x="17" y="8.5" width="6.5" height="6.5" rx="1.2" className="fill-primary-foreground/55" />
      <rect x="8.5" y="17" width="6.5" height="6.5" rx="1.2" className="fill-primary-foreground/55" />
      <rect x="17" y="17" width="6.5" height="6.5" rx="1.2" className="fill-primary-foreground" />
    </svg>
  )
}
