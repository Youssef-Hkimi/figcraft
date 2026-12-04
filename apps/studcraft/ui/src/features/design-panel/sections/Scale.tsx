// The Scale tool's section (FigCraft's `crates/ui-egui/src/panels/scale_panel.rs`): scale the
// selection to a width or height, or by a factor, around an anchor point. What shows is the
// bridge's (`design/scale.rs`); the fields' keys carry the anchor, so the bridge scales about it
// with `transform.scale`.

import { useEffect, useRef } from "react"

import type { Design } from "@/bridge"
import { cn } from "@/lib/utils"
import { NumberField, Row, run, Section, Sublabels, Tip } from "../fields"

/** The anchors in reading order (the engine's names) and what they are called. */
const ANCHORS: [string, string][] = [
  ["tl", "Top left"],
  ["t", "Top"],
  ["tr", "Top right"],
  ["l", "Left"],
  ["c", "Center"],
  ["r", "Right"],
  ["bl", "Bottom left"],
  ["b", "Bottom"],
  ["br", "Bottom right"],
]

/** A 3 × 3 grid of anchor points; the chosen one is filled. FigCraft: `anchor_picker`. */
function AnchorPicker({ anchor }: { anchor: string }) {
  return (
    <div role="radiogroup" aria-label="Anchor" className="grid size-12 grid-cols-3 rounded-[5px] border bg-muted">
      {ANCHORS.map(([key, name]) => {
        const on = key === anchor
        return (
          <Tip key={key} tip={name}>
            <button
              type="button"
              role="radio"
              aria-checked={on}
              aria-label={`Anchor ${name.toLowerCase()}`}
              onClick={() => void run("tool.scaleAnchor", { anchor: key })}
              className="group/dot grid size-4 place-items-center rounded-[3px] outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <span
                className={cn(
                  on ? "size-[7px] rounded-[2px] bg-primary" : "size-1 rounded-[1px] bg-muted-foreground group-hover/dot:size-1.5 group-hover/dot:bg-foreground",
                )}
              />
            </button>
          </Tip>
        )
      })}
    </div>
  )
}

export function Scale({ d }: { d: Design }) {
  const s = d.scale
  const factor = useRef<HTMLDivElement>(null)
  // Whether the section (or, with nothing selected, its absence while the tool is on) showed on
  // the last render. FigCraft's factor field takes the keyboard, its text selected, whenever the
  // section shows after not showing: the tool was chosen, or the panel came back. A selection
  // made while the tool was already on doesn't count (`note_no_selection`).
  const was = useRef(false)
  const present = s !== null
  const shown = s?.shown ?? false
  useEffect(() => {
    if (shown && !was.current) factor.current?.querySelector("input")?.focus()
    was.current = present
  }, [present, shown])

  if (!s?.shown) return null
  const ids = d.ids
  return (
    <Section title="Scale">
      <Sublabels a="Dimensions" />
      <Row>
        <NumberField spec={{ ids, key: `scale.w.${s.anchor}` }} value={s.width} lead="W" label="Width" />
        <NumberField spec={{ ids, key: `scale.h.${s.anchor}` }} value={s.height} lead="H" label="Height" />
        <span />
      </Row>
      <Sublabels a="Scale" b="Anchor" />
      <div className="grid h-[52px] grid-cols-[1fr_1fr_24px] items-start gap-2 pt-0.5 pr-2 pl-4">
        <div
          ref={factor}
          onKeyDown={(e) => {
            // Plain Enter or Escape in the factor field ends the tool (back to Move, the selection
            // kept), after the field has done its own (commit or cancel). Ctrl+Enter and Alt+Enter
            // are not the tool's exit.
            if ((e.key === "Enter" || e.key === "Escape") && !e.ctrlKey && !e.altKey && !e.metaKey) void run("tool.set", { tool: "move" })
          }}
        >
          {/* Relative to the layers as they are: it always shows 1x, and scales on Enter. */}
          <NumberField spec={{ ids, key: `scale.k.${s.anchor}`, step: 0.1 }} value={1} suffix="x" label="Scale factor" />
        </div>
        <AnchorPicker anchor={s.anchor} />
        <span />
      </div>
    </Section>
  )
}
