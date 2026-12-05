// The design panel's Stroke section (FigCraft's `panels/right/paints.rs` `paints(…, fills: false)`
// and `right/stroke.rs`): the paint list (shared with Fill), then once there is a stroke its
// position, weight, the individual strokes menu (rectangles and frames) with per-side weights, and
// the advanced settings: stroke style and dashes, dash cap, width profile, brush, join and miter
// angle, and a line's or vector's start and end points. What shows is the bridge's
// (`design/stroke.rs`); edits go through `../fields` (`run`, `setProps`, `act("stroke", …)`).

import { useState } from "react"
import { ChevronDown, Ellipsis, FlipHorizontal2, Menu, MoveHorizontal, RotateCw, Scaling, Scan } from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { Advanced, Settings } from "@/design-model/stroke"
import { cn } from "@/lib/utils"
import { HexField } from "../color"
import { act, Choice, IconButton, NumberField, Row, run, setProps, Sublabels, Tip } from "../fields"
import { PaintList } from "./Fill"

const POSITIONS: [string, string][] = [
  ["inside", "Inside"],
  ["center", "Center"],
  ["outside", "Outside"],
]
const SIDES: [string, string][] = [
  ["all", "All"],
  ["top", "Top"],
  ["right", "Right"],
  ["bottom", "Bottom"],
  ["left", "Left"],
  ["custom", "Custom"],
]
const JOINS: [string, string][] = [
  ["miter", "Miter"],
  ["bevel", "Bevel"],
  ["round", "Round"],
]
const STYLES: [string, string][] = [
  ["solid", "Solid"],
  ["dash", "Dash"],
  ["custom", "Custom"],
]

/** A dropdown field showing `text` (a value its menu doesn't list, such as a custom profile). */
function Dropdown({ text, options, value, label, onPick }: { text: string; options: [string, string][]; value: string | null; label: string; onPick: (v: string) => void }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label={`${label}: ${text}`}
            className="flex h-6 min-w-0 flex-1 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <span className={cn("truncate", text === "Mixed" && "text-muted-foreground")}>{text}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-44">
        <DropdownMenuGroup>
          {options.map(([v, l]) => (
            <DropdownMenuItem key={v} className="text-xs" onClick={() => onPick(v)}>
              {l}
              {v === value && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
            </DropdownMenuItem>
          ))}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The Individual strokes menu (FigCraft's sides button): every side, one side, or each its own. */
function SidesMenu({ ids }: { ids: string[] }) {
  return (
    <DropdownMenu>
      <Tip tip="Individual strokes">
        <DropdownMenuTrigger
          render={
            <button
              type="button"
              aria-label="Individual strokes"
              className="grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            />
          }
        >
          <Scan className="size-(--icon-dense)" strokeWidth={1.5} />
        </DropdownMenuTrigger>
      </Tip>
      <DropdownMenuContent className="w-36">
        <DropdownMenuGroup>
          {SIDES.map(([v, l]) => (
            <DropdownMenuItem key={v} className="text-xs" onClick={() => void act("stroke", "sides", { ids, side: v })}>
              {l}
            </DropdownMenuItem>
          ))}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** Position, weight, the sides menu and the advanced toggle; per-side weights under them. */
function Basics({ ids, s, advanced, setAdvanced }: { ids: string[]; s: Settings; advanced: boolean; setAdvanced: (on: boolean) => void }) {
  return (
    <>
      <div className="flex h-8 items-center gap-2 pr-2 pl-4">
        <div className="flex min-w-0 flex-1">
          <Dropdown
            text={POSITIONS.find(([v]) => v === s.align)?.[1] ?? "Mixed"}
            options={POSITIONS}
            value={s.align}
            label="Stroke position"
            onPick={(v) => void setProps(ids, { strokeAlign: v })}
          />
        </div>
        <div className="min-w-0 flex-1">
          <NumberField spec={{ ids, key: "stroke.weight", min: 0 }} value={s.weight} lead={Menu} label="Stroke weight" />
        </div>
        <div className="flex shrink-0 gap-1">
          {s.sided && <SidesMenu ids={ids} />}
          <IconButton icon={Ellipsis} tip="Advanced stroke" on={advanced} onClick={() => setAdvanced(!advanced)} />
        </div>
      </div>
      {s.sides &&
        [0, 2].map((first) => (
          <Row key={first}>
            {(["T", "R", "B", "L"] as const).slice(first, first + 2).map((lead, k) => (
              <NumberField
                key={lead}
                spec={{ ids, key: `stroke.side.${first + k}`, min: 0 }}
                value={s.sides?.[first + k] ?? null}
                lead={lead}
                label={`${lead}: ${["Top", "Right", "Bottom", "Left"][first + k]} stroke weight`}
              />
            ))}
            <span />
          </Row>
        ))}
    </>
  )
}

/** Stroke style (Solid, Dash, Custom) and the dashes (FigCraft's `dash_settings`). */
function Dashes({ ids, a }: { ids: string[]; a: Advanced }) {
  // Custom was picked for these layers (a two-number pattern still shows as Custom then).
  const selection = ids.join(",")
  const [chosen, setChosen] = useState<string | null>(null)
  const dashed = a.dashes.length > 0
  const custom = dashed && (a.dashes.length > 2 || chosen === selection)
  const style = !dashed ? "solid" : custom ? "custom" : "dash"
  return (
    <>
      <Sublabels a="Stroke style" />
      <Row>
        <Choice
          value={style}
          options={STYLES}
          label="Stroke style"
          onPick={(v) => {
            setChosen(v === "custom" ? selection : null)
            void act("stroke", "dashStyle", { ids, style: v })
          }}
        />
      </Row>
      {dashed && custom && (
        <>
          <Sublabels a="Dashes" />
          <div className="flex h-8 items-center pr-2 pl-4">
            <HexField
              value={a.dashText}
              label="Dashes"
              className="flex-1 rounded-[5px] bg-muted px-2 hover:ring-1 hover:ring-border focus-visible:ring-1 focus-visible:ring-ring"
              onCommit={(text) => {
                setChosen(selection)
                void act("stroke", "dashes", { ids, text })
              }}
            />
          </div>
        </>
      )}
      {dashed && !custom && (
        <>
          <Sublabels a="Dash" b="Gap" />
          <Row>
            <NumberField spec={{ ids, key: "stroke.dash", min: 0 }} value={a.dash[0]} label="Dash" />
            <NumberField spec={{ ids, key: "stroke.gap", min: 0 }} value={a.dash[1]} label="Gap" />
            <span />
          </Row>
        </>
      )}
      {dashed && (
        <>
          <Sublabels a="Dash cap" />
          <Row>
            <Choice value={a.dashCap} options={a.dashCaps} label="Dash cap" onPick={(v) => void setProps(ids, { dashCap: v })} />
          </Row>
        </>
      )}
    </>
  )
}

/** Width profile and brush (FigCraft's `width_profile_row`, `brush_row`); their shape art is not drawn. */
function ProfileAndBrush({ ids, a }: { ids: string[]; a: Advanced }) {
  const profile = a.profiles.find(([, l]) => l === a.profile)?.[0] ?? null
  const brushes: [string, string][] = [["none", "None"], ...a.brushes]
  const brush = brushes.find(([, l]) => l === a.brush)?.[0] ?? null
  const sc = a.scatter
  return (
    <>
      <Sublabels a="Width profile" />
      <div className="flex h-8 items-center gap-1 pr-2 pl-4">
        <Dropdown
          text={a.profile ?? "Mixed"}
          options={a.profiles}
          value={profile}
          label="Width profile"
          onPick={(v) => void run("stroke.widthProfile", { ids, preset: v })}
        />
        <IconButton icon={FlipHorizontal2} tip="Flip width profile" disabled={!a.canFlip} onClick={() => void act("stroke", "flipProfile", { ids })} />
      </div>
      <Sublabels a="Brush" />
      <div className="flex h-8 items-center pr-2 pl-4">
        <Dropdown
          text={a.brush ?? "Mixed"}
          options={brushes}
          value={brush}
          label="Brush"
          onPick={(v) => void run("stroke.brush", { ids, preset: v === "none" ? null : v })}
        />
      </div>
      {sc && (
        <>
          <Sublabels a="Spacing" b="Scatter" />
          <Row>
            <NumberField spec={{ ids, key: "stroke.brushSpacing", step: 0.1, min: 0 }} value={sc.spacing} lead={MoveHorizontal} label="Brush spacing" suffix="×" />
            <NumberField spec={{ ids, key: "stroke.brushScatter", step: 0.1, min: 0 }} value={sc.scatter} lead={Ellipsis} label="Brush scatter" suffix="×" />
            <span />
          </Row>
          <Sublabels a="Size jitter" b="Rotation jitter" />
          <Row>
            <NumberField spec={{ ids, key: "stroke.brushSizeJitter", percent: true, min: 0, max: 100 }} value={sc.sizeJitter} lead={Scaling} label="Brush size jitter" suffix="%" />
            <NumberField spec={{ ids, key: "stroke.brushRotationJitter", percent: true, min: 0, max: 100 }} value={sc.rotationJitter} lead={RotateCw} label="Brush rotation jitter" suffix="%" />
            <span />
          </Row>
        </>
      )}
    </>
  )
}

/** The advanced stroke settings (FigCraft's `stroke_settings`). */
function AdvancedSettings({ ids, a }: { ids: string[]; a: Advanced }) {
  return (
    <div className="pb-1">
      <Dashes ids={ids} a={a} />
      <ProfileAndBrush ids={ids} a={a} />
      <Sublabels a="Join" b={a.join === "miter" ? "Miter angle" : undefined} />
      <Row>
        <Choice value={a.join} options={JOINS} label="Join" onPick={(v) => void setProps(ids, { strokeJoin: v })} />
        {a.join === "miter" ? <NumberField spec={{ ids, key: "stroke.miter" }} value={a.miter} label="Miter angle" suffix="°" /> : <span />}
        <span />
      </Row>
      {a.openPaths && (
        <>
          <Sublabels a="Start point" b="End point" />
          <Row>
            <Choice value={a.startCap} options={a.caps} label="Start point" onPick={(v) => void setProps(ids, { startCap: v })} />
            <Choice value={a.endCap} options={a.caps} label="End point" onPick={(v) => void setProps(ids, { endCap: v })} />
            <span />
          </Row>
        </>
      )}
    </div>
  )
}

export function Stroke({ d }: { d: Design }) {
  // FigCraft keeps the advanced settings open across selections.
  const [advanced, setAdvanced] = useState(false)
  if (!d.stroke) return null
  const s = d.stroke.settings
  return (
    <PaintList ids={d.ids} p={d.stroke.paints}>
      {s && (
        <>
          <Basics ids={d.ids} s={s} advanced={advanced} setAdvanced={setAdvanced} />
          {advanced && <AdvancedSettings ids={d.ids} a={s.advanced} />}
        </>
      )}
    </PaintList>
  )
}
