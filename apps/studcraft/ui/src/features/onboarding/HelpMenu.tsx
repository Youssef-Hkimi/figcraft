// Help in the top bar: replay the welcome tour, show the first-time tips again, About StudCraft.

import { CircleHelp, Info, Lightbulb, PlayCircle } from "@/components/icons"
import { toast } from "sonner"

import { go } from "@/app/nav"
import { setSettings } from "@/app/settings"
import { Button } from "@/components/ui/button"
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { TOUR_EVENT } from "./OnboardingRoot"

export function HelpMenu() {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant="ghost" size="icon-sm" aria-label="Help" />}
      >
        <CircleHelp />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-56">
        <DropdownMenuGroup>
          <DropdownMenuLabel>Help</DropdownMenuLabel>
          <DropdownMenuItem
            onClick={() => window.dispatchEvent(new Event(TOUR_EVENT))}
          >
            <PlayCircle />
            Replay the tour
          </DropdownMenuItem>
          <DropdownMenuItem
            onClick={() =>
              void setSettings({ tipsSeen: [] }).then(
                (ok) =>
                  ok &&
                  toast(
                    "Tips will show again on the canvas, Gallery, Style and Connections"
                  )
              )
            }
          >
            <Lightbulb />
            Show tips again
          </DropdownMenuItem>
        </DropdownMenuGroup>
        <DropdownMenuSeparator />
        <DropdownMenuItem onClick={() => go("/settings?s=about")}>
          <Info />
          About StudCraft
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
