// The colour picker's paint controls (FigCraft's `widgets/colorpicker.rs`): the paint type row
// (`paint_type_row`), the paint's blend mode (`blend_row`), a gradient's stop bar and buttons
// (`gradient_controls`), an image's preview, file, scale mode, rotation, profile, presets and
// adjustments (`image_well`, `image_controls`, `image_presets`), and a pattern's tiled layer, tile,
// alignment, scale and spacing (`pattern_controls`). Edits go back through `onEdit`.

import { useEffect, useRef, useState, type CSSProperties } from "react"
import { Blend, ChevronDown, Grid2x2, Image, MoveHorizontal, MoveVertical, RotateCw, Scaling, X } from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { ImageInfo, ImageView, PaintEdit, PaintKind, PaintView, PatternView, Phase, Picker } from "@/design-model/paints"
import { cn } from "@/lib/utils"
import { act, Choice, NumberField, Tip } from "../fields"
import { checker } from "./Swatch"

type OnEdit = (edit: PaintEdit, phase: Phase) => Promise<unknown>

/** What an image paint's file and preset buttons do (the section provides them: they go through
 * `image.replace`, `image.adjust` and the preset commands). */
export interface ImageActions {
  upload: (file: File) => void
  preset: (name: string) => void
  savePreset: (name: string) => void
  deletePreset: (name: string) => void
}

/** A small text button (the stop and preset buttons). */
function TextButton({ label, tip, disabled, onClick }: { label: string; tip?: string; disabled?: boolean; onClick: () => void }) {
  const b = (
    <button
      type="button"
      aria-label={tip ? `${label}: ${tip}` : label}
      aria-disabled={disabled || undefined}
      onClick={() => !disabled && onClick()}
      className={cn(
        "h-6 shrink-0 rounded-[5px] bg-muted px-2 text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring",
        disabled ? "text-muted-foreground/50" : "hover:bg-accent",
      )}
    >
      {label}
    </button>
  )
  return tip ? <Tip tip={tip}>{b}</Tip> : b
}

/** A gradient kind's little picture, in the text colour (no user colour). */
function KindArt({ kind }: { kind: PaintKind }) {
  if (kind === "image") return <Image className="size-(--icon-dense)" strokeWidth={1.5} />
  if (kind === "pattern") return <Grid2x2 className="size-(--icon-dense)" strokeWidth={1.5} />
  const art: Record<string, CSSProperties> = {
    solid: { background: "currentColor" },
    linear: { backgroundImage: "linear-gradient(90deg, currentColor, transparent)" },
    radial: { backgroundImage: "radial-gradient(circle, currentColor, transparent 75%)", borderRadius: 9999 },
    angular: { backgroundImage: "conic-gradient(currentColor, transparent)", borderRadius: 9999 },
    diamond: { backgroundImage: "radial-gradient(circle, currentColor, transparent 75%)", transform: "rotate(45deg) scale(0.8)" },
  }
  return <span aria-hidden className="size-3 rounded-[2px] ring-1 ring-current/40 ring-inset" style={art[kind]} />
}

const KINDS: [PaintKind, string][] = [
  ["solid", "Solid"],
  ["linear", "Linear"],
  ["radial", "Radial"],
  ["angular", "Angular"],
  ["diamond", "Diamond"],
  ["image", "Image"],
  ["pattern", "Pattern"],
]

/** The paint type row (FigCraft's `paint_type_row`). */
export function TypeRow({ paint, pendingImage, onKind }: { paint: PaintView; pendingImage: boolean; onKind: (k: PaintKind) => void }) {
  const active = pendingImage ? "image" : paint.kind
  return (
    <div role="group" aria-label="Paint type" className="mx-3 mt-1 flex h-6 overflow-hidden rounded-[5px] bg-muted">
      {KINDS.map(([kind, label]) => (
        <Tip key={kind} tip={label}>
          <button
            type="button"
            aria-label={label}
            aria-pressed={active === kind}
            onClick={() => onKind(kind)}
            className={cn("grid h-6 flex-1 place-items-center outline-none focus-visible:ring-2 focus-visible:ring-ring", active === kind ? "bg-accent" : "hover:bg-accent/60")}
          >
            <KindArt kind={kind} />
          </button>
        </Tip>
      ))}
    </div>
  )
}

/** Blend modes after which FigCraft's menu has a separator. */
const BLEND_GROUP_ENDS = new Set(["Normal", "Color burn", "Color dodge", "Hard light", "Exclusion"])

/** The paint's own blend mode (FigCraft's `blend_row`). */
export function BlendRow({ blend, blends, onBlend }: { blend: string; blends: string[]; onBlend: (b: string) => void }) {
  return (
    <div className="px-4">
      <DropdownMenu>
        <Tip tip="Blend mode">
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                aria-label={`Blend mode: ${blend}`}
                className="flex h-6 w-full items-center gap-2 rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
              />
            }
          >
            <Blend className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
            <span className="truncate">{blend}</span>
            <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
          </DropdownMenuTrigger>
        </Tip>
        <DropdownMenuContent className="max-h-80 w-52">
          <DropdownMenuGroup>
            {blends.map((b) => (
              <div key={b}>
                <DropdownMenuItem className="text-xs" onClick={() => onBlend(b)}>
                  {b}
                  {b === blend && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
                </DropdownMenuItem>
                {BLEND_GROUP_ENDS.has(b) && <DropdownMenuSeparator />}
              </div>
            ))}
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  )
}

/** The gradient bar with its stops, the stop buttons and the selected stop (FigCraft's
 * `gradient_controls`): a click on the bar adds a stop, a stop drags along it. */
export function GradientControls({ paint, stop, onStop, onEdit }: { paint: PaintView; stop: number; onStop: (i: number) => void; onEdit: OnEdit }) {
  const bar = useRef<HTMLDivElement>(null)
  const dragging = useRef(false)
  const at = (clientX: number) => {
    const r = bar.current?.getBoundingClientRect()
    return r ? Math.min(1, Math.max(0, (clientX - r.left) / Math.max(1, r.width))) : 0
  }
  const sel = paint.stops[stop]
  return (
    <>
      <div className="px-4 py-1.5">
        <div
          ref={bar}
          role="group"
          aria-label="Gradient stops: click to add one"
          className="relative h-4 cursor-copy rounded-[2px] ring-1 ring-border"
          style={checker(4)}
          onClick={(e) => {
            if (e.target !== e.currentTarget) return
            onStop(paint.stops.length)
            void onEdit({ t: "addStop", position: at(e.clientX) }, "done")
          }}
        >
          <span className="pointer-events-none absolute inset-0 rounded-[2px]" style={{ backgroundImage: paint.bar ?? undefined }} />
          {paint.stops.map((s, i) => (
            <button
              key={i}
              type="button"
              aria-label={`Stop ${i + 1}, ${Math.round(s.position * 100)}%`}
              aria-pressed={i === stop}
              className={cn(
                "absolute top-1/2 h-[18px] w-3 -translate-x-1/2 -translate-y-1/2 cursor-ew-resize rounded-[3px] outline-none",
                i === stop ? "ring-2 ring-primary" : "ring-1 ring-white",
              )}
              style={{ left: `${s.position * 100}%`, backgroundColor: s.color.opaque }}
              onPointerDown={(e) => {
                if (e.button !== 0) return
                e.stopPropagation()
                e.currentTarget.setPointerCapture(e.pointerId)
                dragging.current = false
                onStop(i)
              }}
              onPointerMove={(e) => {
                if (!e.currentTarget.hasPointerCapture(e.pointerId)) return
                dragging.current = true
                void onEdit({ t: "moveStop", stop: i, position: at(e.clientX) }, "live")
              }}
              onPointerUp={(e) => {
                if (!e.currentTarget.hasPointerCapture(e.pointerId) || !dragging.current) return
                void onEdit({ t: "moveStop", stop: i, position: at(e.clientX) }, "done")
              }}
              onClick={(e) => e.stopPropagation()}
              onKeyDown={(e) => {
                const d = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0
                if (!d) return
                e.preventDefault()
                onStop(i)
                void onEdit({ t: "moveStop", stop: i, position: Math.min(1, Math.max(0, s.position + (d * (e.shiftKey ? 10 : 1)) / 100)) }, "done")
              }}
            />
          ))}
        </div>
      </div>
      <div className="flex gap-1 px-4">
        <TextButton
          label="Remove stop"
          disabled={paint.stops.length <= 2}
          onClick={() => {
            onStop(0)
            void onEdit({ t: "removeStop", stop }, "done")
          }}
        />
        <TextButton label="Flip" onClick={() => void onEdit({ t: "flip" }, "done")} />
        <TextButton label="Rotate 90°" onClick={() => void onEdit({ t: "rotate" }, "done")} />
      </div>
      {sel && (
        <div className="flex h-6 items-center gap-2 px-4 text-xs">
          <span aria-hidden className="relative size-3.5 overflow-hidden rounded-[2px] ring-1 ring-border ring-inset" style={checker(3.5)}>
            <span className="absolute inset-0" style={{ backgroundColor: sel.color.css }} />
          </span>
          Stop {stop + 1} {sel.color.hex}
        </div>
      )}
    </>
  )
}

/** Previews by image key (they don't change once made). */
const previews = new Map<string, string | null>()

/** The image's preview over a checkerboard (or the Image tab's placeholder) and Upload from
 * computer (FigCraft's `image_well`). */
export function ImageWell({ hash, actions }: { hash: string | null; actions?: ImageActions }) {
  const [, setLoaded] = useState(0)
  const input = useRef<HTMLInputElement>(null)
  useEffect(() => {
    if (!hash || previews.has(hash)) return
    let live = true
    void act("paints", "imagePreview", { hash }).then((url) => {
      previews.set(hash, typeof url === "string" ? url : null)
      if (live) setLoaded((n) => n + 1)
    })
    return () => {
      live = false
    }
  }, [hash])
  const url = hash ? previews.get(hash) : null
  return (
    <>
      <div className="relative mx-4 h-[120px] overflow-hidden rounded-[4px] ring-1 ring-border ring-inset" style={checker(8)}>
        {url && <img src={url} alt="The image" className="absolute inset-0 size-full object-contain" />}
      </div>
      <div className="px-4">
        <input
          ref={input}
          type="file"
          accept="image/*,.heic,.heif,.tif,.tiff"
          className="hidden"
          onChange={(e) => {
            const f = e.target.files?.[0]
            if (f && actions) actions.upload(f)
            e.target.value = ""
          }}
        />
        <TextButton
          label="Upload from computer"
          tip={actions ? undefined : "Uploading here is not in StudCraft yet"}
          disabled={!actions}
          onClick={() => input.current?.click()}
        />
      </div>
    </>
  )
}

const FILTERS: [string, string][] = [
  ["exposure", "Exposure"],
  ["contrast", "Contrast"],
  ["saturation", "Saturation"],
  ["temperature", "Temperature"],
  ["tint", "Tint"],
  ["highlights", "Highlights"],
  ["shadows", "Shadows"],
]

const SCALE_MODES: [string, string][] = [
  ["Fill", "Fill"],
  ["Fit", "Fit"],
  ["Crop", "Crop"],
  ["Tile", "Tile"],
]

/** An image's adjustment presets: the built-in ones and the file's (each deletable), Save as
 * preset… and Reset (FigCraft's `image_presets`). */
function Presets({ info, actions }: { info: ImageInfo; actions?: ImageActions }) {
  const [naming, setNaming] = useState<string | null>(null)
  const why = actions ? undefined : "Presets here are not in StudCraft yet"
  return (
    <>
      <div className="flex gap-1 px-4">
        <DropdownMenu>
          <Tip tip={why ?? "Adjustment presets"}>
            <DropdownMenuTrigger
              disabled={!actions}
              render={
                <button
                  type="button"
                  aria-label={`Adjustment presets: ${info.preset}`}
                  className="flex h-6 w-[152px] items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring disabled:text-muted-foreground/50"
                />
              }
            >
              <span className="truncate">{info.preset}</span>
              <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
            </DropdownMenuTrigger>
          </Tip>
          <DropdownMenuContent className="w-48">
            <DropdownMenuGroup>
              {info.presets.map(([id, label]) => (
                <DropdownMenuItem key={id} className="text-xs" onClick={() => actions?.preset(id)}>
                  {label}
                </DropdownMenuItem>
              ))}
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              {info.saved.map((name) => (
                <DropdownMenuItem key={name} className="text-xs" onClick={() => actions?.preset(name)}>
                  <span className="truncate">{name}</span>
                  <button
                    type="button"
                    aria-label={`Delete preset ${name}`}
                    className="ml-auto grid size-5 place-items-center rounded-[4px] hover:bg-accent"
                    onClick={(e) => {
                      e.stopPropagation()
                      actions?.deletePreset(name)
                    }}
                  >
                    <X className="size-(--icon-dense)" />
                  </button>
                </DropdownMenuItem>
              ))}
              {info.saved.length > 0 && <DropdownMenuSeparator />}
              <DropdownMenuItem className="text-xs" onClick={() => setNaming(`Preset ${info.saved.length + 1}`)}>
                Save as preset…
              </DropdownMenuItem>
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
        <TextButton label="Reset" tip={why ?? "Reset adjustments"} disabled={!actions || info.identity} onClick={() => actions?.preset("reset")} />
      </div>
      {naming !== null && (
        <form
          className="flex gap-1 px-4"
          onSubmit={(e) => {
            e.preventDefault()
            if (naming.trim()) actions?.savePreset(naming.trim())
            setNaming(null)
          }}
        >
          <input
            autoFocus
            aria-label="Preset name"
            value={naming}
            onChange={(e) => setNaming(e.target.value)}
            onFocus={(e) => e.currentTarget.select()}
            onKeyDown={(e) => e.key === "Escape" && setNaming(null)}
            className="h-6 min-w-0 flex-1 rounded-[5px] bg-muted px-2 text-xs outline-none focus-visible:ring-1 focus-visible:ring-ring"
          />
          <button type="submit" disabled={!naming.trim()} className="h-6 rounded-[5px] bg-primary px-2 text-xs text-primary-foreground disabled:opacity-50">
            Save
          </button>
        </form>
      )}
    </>
  )
}

/** An image paint's scale mode, rotation, colour profile, presets and adjustment sliders (FigCraft's
 * `image_controls`). */
export function ImageControls({ info, image, actions, onEdit }: { info: ImageInfo; image: ImageView; actions?: ImageActions; onEdit: OnEdit }) {
  return (
    <>
      <div className="flex items-center gap-1 px-4">
        <div className="grid w-[100px]">
          <Choice value={image.scaleMode} options={SCALE_MODES} label="Image scale mode" onPick={(mode) => void onEdit({ t: "scaleMode", mode }, "done")} />
        </div>
        <Tip tip="Rotate 90°">
          <button
            type="button"
            aria-label="Rotate 90°"
            onClick={() => void onEdit({ t: "rotateImage" }, "done")}
            className="grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          >
            <RotateCw className="size-(--icon-dense)" strokeWidth={1.5} />
          </button>
        </Tip>
      </div>
      <p className="truncate px-4 text-xs text-muted-foreground">{info.profile}</p>
      <Presets info={info} actions={actions} />
      {FILTERS.map(([name, label], k) => (
        <label key={name} className="flex h-5 items-center gap-2 px-4 text-xs">
          <span className="w-[72px] shrink-0">{label}</span>
          <input
            type="range"
            min={-1}
            max={1}
            step={0.01}
            value={image.filters[k] ?? 0}
            aria-label={label}
            className="h-1 min-w-0 flex-1 accent-primary"
            onChange={(e) => void onEdit({ t: "filter", name, value: Number(e.target.value) }, "live")}
            onPointerUp={(e) => void onEdit({ t: "filter", name, value: Number(e.currentTarget.value) }, "done")}
            onKeyUp={(e) => void onEdit({ t: "filter", name, value: Number(e.currentTarget.value) }, "done")}
          />
        </label>
      ))}
    </>
  )
}

const TILES: [string, string][] = [
  ["grid", "Grid"],
  ["horizontalHex", "Horizontal hex"],
  ["verticalHex", "Vertical hex"],
]
const ALIGNS: [string, string][] = [
  ["start", "Start"],
  ["center", "Center"],
  ["end", "End"],
]

/** A pattern's tiled layer, tile type, alignment, scale and spacing (FigCraft's `pattern_controls`). */
export function PatternControls({ picker, pattern, ids, onEdit }: { picker: Picker; pattern: PatternView; ids: string[]; onEdit: OnEdit }) {
  const sources = picker.sources.some(([id]) => id === pattern.source) ? picker.sources : [[pattern.source, picker.sourceName ?? "Missing layer"] as [string, string], ...picker.sources]
  const spec = (f: string) => ({ ids, key: `${picker.key}.${f}` })
  return (
    <>
      <div className="grid px-4">
        <Choice value={pattern.source} options={sources} label="Pattern source" onPick={(source) => void onEdit({ t: "source", source }, "done")} />
      </div>
      <div className="flex gap-1 px-4">
        <div className="grid w-[120px]">
          <Choice value={pattern.tile} options={TILES} label="Tile type" onPick={(tile) => void onEdit({ t: "tile", tile }, "done")} />
        </div>
        <div className="grid w-20">
          <Choice value={pattern.align} options={ALIGNS} label="Pattern alignment" onPick={(align) => void onEdit({ t: "align", align }, "done")} />
        </div>
      </div>
      <div className="grid grid-cols-3 gap-1 px-4">
        <NumberField spec={{ ...spec("patternScale"), min: 1, max: 10000 }} value={pattern.scale} lead={Scaling} suffix="%" label="Pattern scale" />
        <NumberField spec={{ ...spec("patternGapX"), min: 0 }} value={pattern.spacing[0]} lead={MoveHorizontal} label="Horizontal spacing" />
        <NumberField spec={{ ...spec("patternGapY"), min: 0 }} value={pattern.spacing[1]} lead={MoveVertical} label="Vertical spacing" />
      </div>
    </>
  )
}
