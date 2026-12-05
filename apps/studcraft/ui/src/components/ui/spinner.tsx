import { cn } from "cn"
import { Loader2 } from "@/components/icons"

function Spinner({ className, ...props }: React.ComponentProps<"svg">) {
  return (
    <Loader2 data-slot="spinner" role="status" aria-label="Loading" className={cn("size-(--icon) animate-spin", className)} {...props} />
  )
}

export { Spinner }
