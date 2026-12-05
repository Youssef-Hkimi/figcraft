// The rows for sections and top-level frames (FigCraft's `panels/section_panel.rs` `section`): a
// section's colour and hiding its contents, the handoff status, resolving a change made since a
// layer was marked ready (or the last change's note) and Resize to fit. What shows is the bridge's
// (`design/section_node.rs`); edits are engine commands, Resolve is `act("section_node", "resolve")`.

import { useState } from "react"
import { Check, ChevronDown, Code } from "@/components/icons"

import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { DevStatus } from "@/design-model/section-node"
import { cn } from "@/lib/utils"
import { act, Row, run, setProps, Sublabels, Tip } from "../fields"

/** The handoff status menu's rows (FigCraft's `status_menu`): a check on the status every layer has. */
export function StatusItems({ ids, status }: { ids: string[]; status: DevStatus }) {
  return status.options.map((o) => (
    <DropdownMenuCheckboxItem key={o.value} closeOnClick className="text-xs" checked={o.value === status.current} onClick={() => void setProps(ids, { devStatus: o.value })}>
      {o.label}
    </DropdownMenuCheckboxItem>
  ))
}

/** The reason a layer changed since it was marked ready, and Resolve (back to Ready for dev). The
 * typed reason stays a draft until Enter or Resolve: clicking away keeps it. */
function Resolve({ ids }: { ids: string[] }) {
  const [draft, setDraft] = useState("")
  const resolve = () => {
    void act("section_node", "resolve", { ids, reason: draft })
    setDraft("")
  }
  return (
    <Row className="grid-cols-[1fr_auto_24px]">
      <input
        aria-label="Why it changed"
        placeholder="Why it changed"
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault()
            resolve()
          }
        }}
        className="h-6 min-w-0 rounded-[5px] bg-muted px-2 text-xs outline-none placeholder:text-muted-foreground hover:ring-1 hover:ring-border focus-visible:ring-1 focus-visible:ring-ring"
      />
      <Tip tip="Back to Ready for dev">
        <button
          type="button"
          aria-label="Resolve: back to Ready for dev"
          onClick={resolve}
          className="h-6 rounded-[5px] bg-primary px-2 text-xs text-primary-foreground outline-none hover:bg-primary/90 focus-visible:ring-2 focus-visible:ring-ring"
        >
          Resolve
        </button>
      </Tip>
      <span />
    </Row>
  )
}

export function SectionNode({ d }: { d: Design }) {
  const s = d.sectionNode
  if (!s) return null
  const ids = d.ids
  return (
    <section aria-label={s.colors.length > 0 ? "Section" : "Handoff"} className="border-b pt-2 pb-2">
      {s.colors.length > 0 && (
        <>
          <Sublabels a="Section color" />
          <div role="radiogroup" aria-label="Section color" className="flex h-8 items-center gap-1.5 pr-2 pl-4">
            {s.colors.map((c) => (
              <Tip key={c.name} tip={c.name}>
                <button
                  type="button"
                  role="radio"
                  aria-checked={c.on}
                  aria-label={c.name}
                  onClick={() => void setProps(ids, { fills: [c.value] })}
                  style={{ backgroundColor: c.shown }}
                  className={cn("size-[18px] rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring", c.on ? "ring-2 ring-primary" : "border")}
                />
              </Tip>
            ))}
          </div>
          <div className="flex h-7 items-center pr-2 pl-4">
            <button
              type="button"
              role="checkbox"
              aria-checked={s.hidden === true}
              onClick={() => void run("section.toggleContents", { ids, hidden: !s.hidden })}
              className="flex items-center gap-2 rounded-[5px] text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <span className={cn("grid size-3.5 place-items-center rounded-[3px] border", s.hidden && "border-primary bg-primary text-primary-foreground")}>
                {s.hidden && <Check className="size-(--icon-dense)" strokeWidth={2} />}
              </span>
              Hide contents
            </button>
          </div>
        </>
      )}
      {s.status && (
        <>
          <Sublabels a="Status" />
          <Row>
            <DropdownMenu>
              <DropdownMenuTrigger
                render={
                  <button
                    type="button"
                    aria-label={`Status: ${s.status.label}`}
                    className="col-span-2 flex h-6 min-w-0 items-center gap-1.5 rounded-[5px] bg-muted pr-2 pl-1.5 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
                  />
                }
              >
                <Code className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
                <span className={cn("truncate", s.status.current === null && "text-muted-foreground")}>{s.status.label}</span>
                <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
              </DropdownMenuTrigger>
              <DropdownMenuContent className="w-44">
                <StatusItems ids={ids} status={s.status} />
              </DropdownMenuContent>
            </DropdownMenu>
            <span />
          </Row>
        </>
      )}
      {s.changed ? (
        <Resolve key={ids.join()} ids={ids} />
      ) : (
        s.note && (
          <div className="flex h-6 items-center pr-2 pl-4 text-xs text-muted-foreground">
            <span className="truncate">Last change: {s.note}</span>
          </div>
        )
      )}
      {s.resize && (
        <Row>
          <Tip tip={`Fit to contents${s.fitKeys ? `  ${s.fitKeys}` : ""}`}>
            <button
              type="button"
              aria-label="Resize to fit"
              onClick={() => void run("object.resizeToFit", { ids })}
              className="col-span-2 h-6 rounded-[5px] border text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            >
              Resize to fit
            </button>
          </Tip>
          <span />
        </Row>
      )}
    </section>
  )
}
