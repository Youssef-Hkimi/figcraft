// Type settings ▸ Variable (FigCraft's `panels/typography/axes.rs` `variable_axes`,
// `named_instances`): the font's named instances (the one the text shows, "Custom" once an axis
// moved; hovering one previews it on the canvas), then a slider and a field per visible axis.
// Dragging a slider previews live and letting go is one undo step; Escape while dragging cancels;
// a double-click goes back to the style's value. The bridge rounds, clamps and sets the values.

import { useEffect, useRef, useState } from "react"
import { Slider } from "@base-ui/react/slider"
import { ChevronDown, Check as CheckIcon } from "@/components/icons"

import type { AxisRow, VariableFace } from "@/design-model/typography"
import { act, fmt, run, Tip } from "../../fields"
import { previewStyle, setStyle } from "./style"
import { TypedField } from "./controls"

export function VariableTab({ ids, v }: { ids: string[]; v: VariableFace }) {
  return (
    <div>
      <div className="truncate py-1 text-xs text-muted-foreground">{v.family}</div>
      <Instances ids={ids} v={v} />
      {v.axes.map((a) => (
        <Axis key={a.tag} ids={ids} a={a} />
      ))}
      {v.custom && (
        <Tip tip="Back to the values the font style implies">
          <button
            type="button"
            onClick={() => void run("text.setVariations", { ids, variations: {}, replace: true })}
            className="mt-2 rounded-[4px] text-xs text-primary outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
          >
            Reset to style
          </button>
        </Tip>
      )}
    </div>
  )
}

/** The named instances as an inline list (FigCraft's: a menu would close the popover). */
function Instances({ ids, v }: { ids: string[]; v: VariableFace }) {
  const [open, setOpen] = useState(false)
  const previewing = useRef(false)
  if (!v.instances.length) return null
  const label = v.instance ?? "Mixed"
  const end = () => {
    if (previewing.current) void run("text.endPreview")
    previewing.current = false
  }
  return (
    <div className="pt-1 pb-0.5">
      <Tip tip="Named instance">
        <button
          type="button"
          aria-label="Named instance"
          aria-expanded={open}
          onClick={() => setOpen(!open)}
          className="flex h-6 w-full min-w-0 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
        >
          <span className={v.instance === null ? "truncate text-muted-foreground" : "truncate"}>{label}</span>
          <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
        </button>
      </Tip>
      {open && (
        <div role="listbox" aria-label="Named instances" onPointerLeave={end} className="mt-0.5 max-h-55 overflow-y-auto">
          {v.instances.map((name) => {
            const props = { fontStyle: name, fontVariations: null }
            return (
              <button
                key={name}
                type="button"
                role="option"
                aria-selected={label === name}
                onPointerEnter={() => {
                  previewing.current = true
                  void previewStyle(ids, props)
                }}
                onClick={() => {
                  previewing.current = false
                  setOpen(false)
                  void setStyle(ids, props)
                }}
                className="flex h-6 w-full items-center gap-1.5 rounded-[4px] px-1 text-left text-xs outline-none hover:bg-accent focus-visible:bg-accent"
              >
                <span className="grid w-4 shrink-0 place-items-center">{label === name && <CheckIcon className="size-(--icon-dense)" strokeWidth={2} />}</span>
                <span className="truncate">{name}</span>
              </button>
            )
          })}
        </div>
      )}
    </div>
  )
}

/** One axis: its name (the tooltip says its range), a slider and a field. */
function Axis({ ids, a }: { ids: string[]; a: AxisRow }) {
  // While a drag previews, the controls show the dragged value (the panel shows the document).
  const [live, setLive] = useState<number | null>(null)
  const cancelled = useRef(false)
  const dragging = useRef(false)
  useEffect(() => {
    // Escape while dragging cancels: the preview ends and the rest of the gesture is ignored.
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || !dragging.current) return
      e.preventDefault()
      e.stopPropagation()
      cancelled.current = true
      setLive(null)
      void run("text.endPreview")
    }
    // A cancelled gesture ends when the pointer is let go (after the slider's own commit).
    const up = () => {
      dragging.current = false
      setTimeout(() => (cancelled.current = false), 0)
    }
    window.addEventListener("keydown", key, true)
    window.addEventListener("pointerup", up)
    return () => {
      window.removeEventListener("keydown", key, true)
      window.removeEventListener("pointerup", up)
    }
  }, [])
  const shown = live ?? a.value
  return (
    <div className="flex h-7 items-center gap-1.5 pt-0.5">
      <Tip tip={a.tip}>
        <span tabIndex={0} className="w-[84px] shrink-0 truncate rounded-[3px] text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring">
          {a.name}
        </span>
      </Tip>
      <Slider.Root
        className="min-w-10 flex-1"
        min={a.min}
        max={a.max}
        step={a.step}
        value={shown ?? a.default}
        onDoubleClick={() => void act("typography", "axis", { ids, tag: a.tag, value: null })}
        onValueChange={(v) => {
          if (cancelled.current) return
          const x = Array.isArray(v) ? v[0] : v
          dragging.current = true
          setLive(x)
          void run("text.preview", { command: "text.setVariations", params: { ids, variations: { [a.tag]: x } } })
        }}
        onValueCommitted={(v) => {
          const x = Array.isArray(v) ? v[0] : v
          setLive(null)
          dragging.current = false
          if (cancelled.current) return
          void act("typography", "axis", { ids, tag: a.tag, value: x })
        }}
      >
        <Slider.Control className="flex h-6 w-full touch-none items-center select-none">
          <Slider.Track className="relative h-1 w-full rounded-full bg-muted">
            <Slider.Indicator className="rounded-full bg-primary" />
            <Slider.Thumb aria-label={a.name} className="size-3 rounded-full bg-background shadow ring-1 ring-border outline-none focus-visible:ring-2 focus-visible:ring-ring" />
          </Slider.Track>
        </Slider.Control>
      </Slider.Root>
      <TypedField
        value={shown === null ? null : fmt(shown)}
        label={a.name}
        className="w-13 shrink-0"
        onTyped={(text) => void act("typography", "axis", { ids, tag: a.tag, text })}
        onStep={(steps, big) => void act("typography", "axis", { ids, tag: a.tag, steps, big })}
      />
    </div>
  )
}
