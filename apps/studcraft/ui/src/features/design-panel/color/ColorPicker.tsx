// The colour picker's body (FigCraft's `widgets/colorpicker.rs` `show`): the paint type and blend
// rows, a gradient's stops, an image's or pattern's settings, then the saturation/brightness square,
// the eyedropper and the hue and alpha sliders, the colour model fields with the alpha, the "Outside
// sRGB" note, the contrast row, and the page's and recent colours. What shows is the bridge's
// `Picker`; every edit goes back through `onEdit` (the colour maths are the bridge's).

import { useState, type KeyboardEvent, type PointerEvent } from "react"
import { Check, Pipette, TriangleAlert, X } from "@/components/icons"

import type { ColorView, PaintEdit, Phase, Picker } from "@/design-model/paints"
import { act, Choice, NumberField, Tip, type NumberSpec } from "../fields"
import { cn } from "@/lib/utils"
import { checker } from "./Swatch"
import { HexField } from "./HexField"
import { BlendRow, GradientControls, ImageControls, ImageWell, PatternControls, TypeRow, type ImageActions } from "./PaintControls"

type Hsb3 = [number, number, number]

const clamp01 = (v: number) => Math.min(1, Math.max(0, v))

/** Pointer handlers reporting where in the element the pointer is (0–1 across and down): "live"
 * from the press on while the button is held, "done" when it goes up (one undo step). */
export function dragHandlers(report: (x: number, y: number, phase: Phase) => void) {
  const at = (e: PointerEvent<HTMLElement>): [number, number] => {
    const r = e.currentTarget.getBoundingClientRect()
    return [clamp01((e.clientX - r.left) / Math.max(1, r.width)), clamp01((e.clientY - r.top) / Math.max(1, r.height))]
  }
  return {
    onPointerDown: (e: PointerEvent<HTMLElement>) => {
      if (e.button !== 0) return
      e.preventDefault()
      e.currentTarget.focus()
      e.currentTarget.setPointerCapture(e.pointerId)
      report(...at(e), "live")
    },
    onPointerMove: (e: PointerEvent<HTMLElement>) => {
      if (e.currentTarget.hasPointerCapture(e.pointerId)) report(...at(e), "live")
    },
    onPointerUp: (e: PointerEvent<HTMLElement>) => {
      if (e.currentTarget.hasPointerCapture(e.pointerId)) report(...at(e), "done")
    },
  }
}

/** Arrow keys on a slider: −1 or 1 step along x and y (Shift: ten), or null for another key. */
function arrows(e: KeyboardEvent): [number, number] | null {
  const big = e.shiftKey ? 10 : 1
  const d: Record<string, [number, number]> = { ArrowLeft: [-big, 0], ArrowRight: [big, 0], ArrowUp: [0, big], ArrowDown: [0, -big] }
  const v = d[e.key]
  if (!v) return null
  e.preventDefault()
  return v
}

/** The colour models the value row can show (FigCraft's `MODELS`); the last chosen stays. */
const MODELS: [string, string][] = ["Hex", "RGB", "HSL", "HSB", "LCH", "OKLCH", "CSS"].map((m) => [m, m])
let lastModel = "Hex"

/** Each three-field model's fields: [label, min, max, step]; a hue wraps (no limits). */
const POLAR: Record<string, [string, number | undefined, number | undefined, number][]> = {
  RGB: [
    ["Red", 0, 255, 1],
    ["Green", 0, 255, 1],
    ["Blue", 0, 255, 1],
  ],
  HSL: [
    ["Hue", undefined, undefined, 1],
    ["Saturation", 0, 100, 1],
    ["Lightness", 0, 100, 1],
  ],
  HSB: [
    ["Hue", undefined, undefined, 1],
    ["Saturation", 0, 100, 1],
    ["Brightness", 0, 100, 1],
  ],
  LCH: [
    ["Lightness", 0, 100, 1],
    ["Chroma", 0, 230, 1],
    ["Hue", undefined, undefined, 1],
  ],
  OKLCH: [
    ["Lightness", 0, 100, 1],
    ["Chroma", 0, 0.5, 0.01],
    ["Hue", undefined, undefined, 1],
  ],
}

/** The model menu, its fields and the alpha (FigCraft's `model_fields`). */
function ModelFields({ color, spec, onColor }: { color: ColorView; spec: (field: string) => NumberSpec; onColor: (edit: { hex?: string; css?: string }) => void }) {
  const [model, setModel] = useState(lastModel)
  const pick = (m: string) => {
    lastModel = m
    setModel(m)
  }
  const fields = POLAR[model]
  const values: Record<string, Hsb3> = { RGB: color.rgb, HSL: color.hsl, HSB: color.hsb, LCH: color.lch, OKLCH: color.oklch }
  const wide = model === "LCH" || model === "OKLCH"
  return (
    <div className="flex h-8 items-center gap-1 px-4">
      <div className={cn("grid shrink-0", wide ? "w-[66px]" : "w-[52px]")}>
        <Choice value={model} options={MODELS} label="Color model" onPick={pick} />
      </div>
      {model === "Hex" && (
        <div className="flex h-6 min-w-0 flex-1 items-center rounded-[5px] bg-muted px-2 hover:ring-1 hover:ring-border">
          <HexField value={color.hex} label="Hex" className="w-full" onCommit={(hex) => onColor({ hex })} />
        </div>
      )}
      {model === "CSS" && (
        <div className="flex h-6 min-w-0 flex-1 items-center rounded-[5px] bg-muted px-2 hover:ring-1 hover:ring-border">
          <HexField value={color.cssText} label="CSS color" className="w-full" onCommit={(css) => onColor({ css })} />
        </div>
      )}
      {fields?.map(([label, min, max, step], k) => (
        <div key={label} className="min-w-0 flex-1">
          <NumberField spec={{ ...spec(`${model.toLowerCase()}.${k}`), min, max, step }} value={values[model][k]} label={label} />
        </div>
      ))}
      {model !== "CSS" && (
        <div className={cn("shrink-0", wide ? "w-10" : "w-11")}>
          <NumberField spec={{ ...spec("alpha"), percent: true, min: 0, max: 100 }} value={color.alpha} suffix="%" label="Opacity" />
        </div>
      )}
    </div>
  )
}

/** A slider's knob: a ring around where the value is. */
function Knob({ x, y = 0.5, size }: { x: number; y?: number; size: number }) {
  return (
    <span
      aria-hidden
      className="pointer-events-none absolute rounded-full ring-2 ring-white outline-1 outline-black/30"
      style={{ left: `calc(${x * 100}% - ${size / 2}px)`, top: `calc(${y * 100}% - ${size / 2}px)`, width: size, height: size }}
    />
  )
}

/** The saturation/brightness square, the eyedropper, and the hue and alpha sliders (FigCraft's
 * `sv_square`, `hue_slider`, `alpha_slider`). */
function ColorArea({ color, hsb, onHsb, onAlpha }: { color: ColorView; hsb: Hsb3; onHsb: (hsb: Hsb3, phase: Phase) => void; onAlpha: (a: number, phase: Phase) => void }) {
  const [h, s, b] = hsb
  const alpha = color.alpha / 100
  return (
    <>
      <div
        role="slider"
        tabIndex={0}
        aria-label="Saturation and brightness"
        aria-valuetext={`Saturation ${Math.round(s * 100)}%, brightness ${Math.round(b * 100)}%`}
        className="relative h-60 w-60 cursor-crosshair outline-none focus-visible:ring-2 focus-visible:ring-ring"
        style={{ backgroundImage: `linear-gradient(to bottom, transparent, black), linear-gradient(to right, white, ${color.hue})` }}
        {...dragHandlers((x, y, phase) => onHsb([h, x, 1 - y], phase))}
        onKeyDown={(e) => {
          const d = arrows(e)
          if (d) onHsb([h, clamp01(s + d[0] / 100), clamp01(b + d[1] / 100)], "done")
        }}
      >
        <Knob x={s} y={1 - b} size={12} />
      </div>
      <div className="flex h-7 items-center gap-3 pr-4 pl-3">
        <Tip tip="Pick color is not in StudCraft yet">
          <button
            type="button"
            aria-label="Pick color (I): not in StudCraft yet"
            aria-disabled
            className="grid size-6 shrink-0 place-items-center rounded-[5px] text-muted-foreground/50 outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Pipette className="size-(--icon-dense)" strokeWidth={1.5} />
          </button>
        </Tip>
        <div className="flex flex-1 flex-col gap-2 py-1">
          <div
            role="slider"
            tabIndex={0}
            aria-label="Hue"
            aria-valuemin={0}
            aria-valuemax={360}
            aria-valuenow={Math.round(h)}
            className="relative h-3 rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring"
            style={{ backgroundImage: "linear-gradient(to right, red, yellow, lime, cyan, blue, magenta, red)" }}
            {...dragHandlers((x, _y, phase) => onHsb([Math.min(359.9, x * 360), s, b], phase))}
            onKeyDown={(e) => {
              const d = arrows(e)
              if (d) onHsb([Math.min(359.9, Math.max(0, h + d[0] + d[1])), s, b], "done")
            }}
          >
            <Knob x={h / 360} size={14} />
          </div>
          <div
            role="slider"
            tabIndex={0}
            aria-label="Opacity"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={color.alpha}
            className="relative h-3 rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring"
            style={checker(6)}
            {...dragHandlers((x, _y, phase) => onAlpha(x, phase))}
            onKeyDown={(e) => {
              const d = arrows(e)
              if (d) onAlpha(clamp01(alpha + (d[0] + d[1]) / 100), "done")
            }}
          >
            <span className="absolute inset-0 rounded-full" style={{ backgroundImage: `linear-gradient(to right, transparent, ${color.opaque})` }} />
            <Knob x={alpha} size={14} />
          </div>
        </div>
      </div>
    </>
  )
}

/** The contrast of one layer's own fill against what's behind it (FigCraft's `contrast_row`). */
function ContrastRow({ c }: { c: NonNullable<Picker["contrast"]> }) {
  return (
    <div className="flex h-6 items-center gap-1 px-4 text-xs">
      <Tip tip={`${c.name}\n${c.why}`}>
        <span role="status" aria-label={c.name} aria-description={c.why} className={cn("flex items-center gap-1", c.pass === null && "text-muted-foreground")}>
          {c.shown}
          {c.pass === true && <Check className="size-(--icon-dense)" strokeWidth={1.5} />}
          {c.pass === false && <X className="size-(--icon-dense) text-destructive" strokeWidth={1.5} />}
        </span>
      </Tip>
      {c.pass !== null && (
        <div role="group" aria-label="Contrast level" className="ml-auto flex h-6 w-[72px] overflow-hidden rounded-[5px] bg-muted">
          {["AA", "AAA"].map((l) => (
            <button
              key={l}
              type="button"
              aria-pressed={(l === "AAA") === c.aaa}
              onClick={() => void act("paints", "contrastLevel", { aaa: l === "AAA" })}
              className={cn("flex-1 text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring", (l === "AAA") === c.aaa ? "bg-accent" : "hover:bg-accent/60")}
            >
              {l}
            </button>
          ))}
        </div>
      )}
    </div>
  )
}

/** A row of colour swatches under a small label (On this page, Recent). */
function Swatches({ title, list, onPick }: { title: string; list: Picker["recent"]; onPick: (key: string) => void }) {
  if (!list.length) return null
  return (
    <div className="flex flex-col gap-1">
      <span className="px-4 text-xs text-muted-foreground">{title}</span>
      <div className="flex flex-wrap gap-1.5 px-4">
        {list.map((c) => (
          <Tip key={c.key} tip={c.hex}>
            <button
              type="button"
              aria-label={`Color ${c.hex}`}
              onClick={() => onPick(c.key)}
              className="relative size-3.5 overflow-hidden rounded-[2px] ring-1 ring-border outline-none ring-inset focus-visible:ring-2 focus-visible:ring-ring"
              style={checker(3.5)}
            >
              <span className="absolute inset-0" style={{ backgroundColor: c.css }} />
            </button>
          </Tip>
        ))}
      </div>
    </div>
  )
}

/** The key the bridge returns for an edited colour (`act("paints", "edit")` → `{key}`). */
function keyOf(r: unknown): string | null {
  return r && typeof r === "object" && "key" in r && typeof r.key === "string" ? r.key : null
}

export interface ColorPickerProps {
  /** What the picker shows (the bridge's `Picker`). */
  picker: Picker
  /** The layers its number fields edit (their keys are `picker.key` + `.rgb.0`, `.alpha`…). */
  ids: string[]
  /** Send an edit; "live" while a drag goes on, "done" when it ends or for a click. It may resolve
   * to `{key}`, the edited colour's `ColorView.key` after it (keeps a hue on a grey). */
  onEdit: (edit: PaintEdit, phase: Phase) => Promise<unknown>
  /** An image paint's file and preset actions (paints only; without them those controls are greyed). */
  image?: ImageActions
}

export function ColorPicker({ picker, ids, onEdit, image }: ColorPickerProps) {
  const paint = picker.paint
  const gradient = paint.stops.length > 0
  const [stopState, setStop] = useState(0)
  const stop = Math.min(stopState, Math.max(0, paint.stops.length - 1))
  // The Image tab chosen with no file yet: its placeholder shows until a file comes.
  const [pendingImage, setPendingImage] = useState(false)
  const placeholder = pendingImage && paint.kind !== "image"
  const color: ColorView | null = placeholder ? null : gradient ? (paint.stops[stop]?.color ?? null) : paint.color
  // A hue (and saturation) kept while the colour stays what it made (a grey has none of its own),
  // as FigCraft keeps `cp_hsb`.
  const [kept, setKept] = useState<{ hsb: Hsb3; key: string | null } | null>(null)
  const hsb: Hsb3 | null = color ? (kept && (kept.key === null || kept.key === color.key) ? kept.hsb : color.square) : null
  const stopArg = gradient ? stop : undefined
  const editColor = (c: Extract<PaintEdit, { t: "color" }>["color"], phase: Phase) => onEdit({ t: "color", color: c, stop: stopArg }, phase)
  const sendHsb = (next: Hsb3, phase: Phase) => {
    setKept({ hsb: next, key: null })
    void editColor({ hsb: next }, phase).then((r) => {
      const key = keyOf(r)
      if (key) setKept((k) => (k && k.hsb === next ? { hsb: next, key } : k))
    })
  }
  const spec = (field: string): NumberSpec => ({ ids, key: `${picker.key}${gradient ? `.stop.${stop}` : ""}.${field}` })
  const once = (c: Extract<PaintEdit, { t: "color" }>["color"]) => {
    setKept(null)
    void editColor(c, "done")
  }
  return (
    <div className="flex w-60 flex-col gap-2 pb-3">
      {picker.types && (
        <>
          <TypeRow
            paint={paint}
            pendingImage={placeholder}
            onKind={(kind) => {
              setPendingImage(kind === "image")
              if (kind !== "image") void onEdit({ t: "kind", kind }, "done")
            }}
          />
          <BlendRow blend={paint.blend} blends={picker.blends} onBlend={(blend) => void onEdit({ t: "blend", blend }, "done")} />
        </>
      )}
      {gradient && !placeholder && (
        <GradientControls
          paint={paint}
          stop={stop}
          onStop={(i) => {
            setKept(null)
            setStop(i)
          }}
          onEdit={onEdit}
        />
      )}
      {(paint.kind === "image" || placeholder) && <ImageWell hash={paint.image?.hash ?? null} actions={picker.image?.commands === false ? undefined : image} />}
      {paint.kind === "image" && picker.image && paint.image && <ImageControls info={picker.image} image={paint.image} actions={image} onEdit={onEdit} />}
      {paint.kind === "pattern" && paint.pattern && <PatternControls picker={picker} pattern={paint.pattern} ids={ids} onEdit={onEdit} />}
      {color && hsb && (
        <>
          <ColorArea color={color} hsb={hsb} onHsb={sendHsb} onAlpha={(a, phase) => void editColor({ alpha: a }, phase)} />
          <ModelFields color={color} spec={spec} onColor={once} />
          {color.outsideSrgb && (
            <Tip tip="sRGB screens and files can't show this Display P3 color: the canvas shows the nearest sRGB color, P3 exports keep it">
              <div className="flex items-center gap-1.5 px-4 text-xs text-muted-foreground">
                <TriangleAlert className="size-(--icon-dense)" strokeWidth={1.5} />
                Outside sRGB
              </div>
            </Tip>
          )}
          {paint.kind === "solid" && picker.contrast && <ContrastRow c={picker.contrast} />}
        </>
      )}
      <Swatches title="On this page" list={picker.pageColors} onPick={(key) => once({ color: key })} />
      <Swatches title="Recent" list={picker.recent} onPick={(key) => once({ color: key })} />
    </div>
  )
}
