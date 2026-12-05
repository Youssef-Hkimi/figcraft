// The Appearance section (FigCraft's `panels/right/paints.rs` `appearance`): show or hide, how a
// mask masks, opacity, corner radius (one for all, or per corner with the corner style and
// smoothing) and the blend mode. What shows is the bridge's (`design/appearance.rs`); edits are
// engine commands (`run`, `setProps`) and number fields (`appearance.<key>`, plain `opacity`).

import { forwardRef, useState } from "react"
import {
  Blend,
  ChevronDown,
  Contrast,
  Eye,
  EyeOff,
  Scan,
  Spline,
  SquareDot,
  SquareRoundCorner,
  Unlink,
  Variable,
  type LucideIcon,
  type LucideProps,
} from "@/components/icons"

import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { Bound, Pick } from "@/design-model/appearance"
import { cn } from "@/lib/utils"
import {
  IconButton,
  NumberField,
  Row,
  run,
  Section,
  setProps,
  Sublabels,
  Tip,
} from "../fields"

/** `SquareRoundCorner` turned to the corner it stands for (its own rounded corner is top right). */
function cornerIcon(turn: string): LucideIcon {
  const Turned = forwardRef<SVGSVGElement, LucideProps>(
    ({ className, ...p }, ref) => (
      <SquareRoundCorner ref={ref} className={cn(turn, className)} {...p} />
    )
  )
  Turned.displayName = `Corner${turn}`
  return Turned as LucideIcon
}
const CORNER_ICONS: Record<string, LucideIcon> = {
  topLeft: cornerIcon("-rotate-90"),
  topRight: SquareRoundCorner,
  bottomLeft: cornerIcon("rotate-180"),
  bottomRight: cornerIcon("rotate-90"),
}

/**
 * A field bound to a variable (FigCraft's `widgets.rs` `bound_field`): the variable's chip (its
 * last name part, the whole name on hover) and a button that detaches it (`variable.bind` with no
 * variable). Picking another variable is not in StudCraft yet.
 */
export function BoundField({
  ids,
  field,
  lead: Lead,
  label,
  bound,
  wide,
}: {
  ids: string[]
  field: string
  lead?: LucideIcon
  label: string
  bound: Bound
  wide?: boolean
}) {
  return (
    <div
      className={cn(
        "flex h-6 min-w-0 items-center rounded-[5px] bg-muted pr-0.5 text-xs",
        wide && "col-span-2",
        !Lead && "pl-1"
      )}
    >
      {Lead && (
        <span
          aria-hidden
          className="grid size-6 shrink-0 place-items-center text-muted-foreground"
        >
          <Lead className="size-3.5" strokeWidth={1.5} />
        </span>
      )}
      <Tip
        tip={`${bound.name}: picking another variable is not in StudCraft yet`}
      >
        <span
          role="button"
          tabIndex={0}
          aria-disabled
          aria-label={`${label}: ${bound.name}`}
          className="h-[18px] min-w-0 flex-1 truncate rounded-[4px] border bg-accent px-1.5 leading-4 outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {bound.short}
        </span>
      </Tip>
      <Tip tip="Detach variable">
        <button
          type="button"
          aria-label={`Detach variable from ${label}`}
          onClick={() =>
            void run("variable.bind", { ids, field, variable: null })
          }
          className="ml-0.5 grid size-[18px] shrink-0 place-items-center rounded-[4px] text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Unlink className="size-(--icon-dense)" strokeWidth={1.5} />
        </button>
      </Tip>
    </div>
  )
}

/** A dropdown across both field columns (FigCraft's `widgets::dropdown` with a lead icon). */
function Dropdown({
  icon: Icon,
  label,
  pick,
  checks,
  onPick,
}: {
  icon: LucideIcon
  label: string
  pick: Pick
  checks?: boolean
  onPick: (v: string) => void
}) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label={`${label}: ${pick.label}`}
            className="col-span-2 flex h-6 min-w-0 items-center gap-1.5 rounded-[5px] bg-muted pr-2 pl-1.5 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <Icon
          className="size-(--icon-dense) shrink-0 text-muted-foreground"
          strokeWidth={1.5}
        />
        <span
          className={cn(
            "truncate",
            pick.current === null && "text-muted-foreground"
          )}
        >
          {pick.label}
        </span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-48">
        <DropdownMenuGroup>
          {pick.options.map((o) =>
            checks ? (
              <DropdownMenuCheckboxItem
                key={o.value}
                closeOnClick
                className="text-xs"
                checked={o.value === pick.current}
                onClick={() => onPick(o.value)}
              >
                {o.label}
              </DropdownMenuCheckboxItem>
            ) : (
              <DropdownMenuItem
                key={o.value}
                className="text-xs"
                onClick={() => onPick(o.value)}
              >
                {o.label}
              </DropdownMenuItem>
            )
          )}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The blend mode dropdown: hovering a mode previews it on the canvas (`text.preview`), as
 * FigCraft's `blend_menu` with `preview_blend` does; closing without a pick puts it back. */
function BlendRow({
  ids,
  blend,
  blends,
}: {
  ids: string[]
  blend: string | null
  blends: { value: string; sep: boolean }[]
}) {
  const preview = (value: string) =>
    void run("text.preview", {
      command: "node.set",
      params: { ids, props: { blend: value } },
    })
  return (
    <>
      <Sublabels a="Blend mode" />
      <Row>
        <DropdownMenu
          onOpenChange={(open) => {
            if (!open) void run("text.endPreview")
          }}
        >
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                aria-label={`Blend mode: ${blend ?? "Mixed"}`}
                className="col-span-2 flex h-6 min-w-0 items-center gap-1.5 rounded-[5px] bg-muted pr-2 pl-1.5 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
              />
            }
          >
            <Blend
              className="size-(--icon-dense) shrink-0 text-muted-foreground"
              strokeWidth={1.5}
            />
            <span
              className={cn(
                "truncate",
                blend === null && "text-muted-foreground"
              )}
            >
              {blend ?? "Mixed"}
            </span>
            <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
          </DropdownMenuTrigger>
          <DropdownMenuContent className="w-52">
            <DropdownMenuGroup>
              {blends.map((b) => (
                <div key={b.value}>
                  <DropdownMenuItem
                    className="text-xs"
                    onPointerEnter={() => preview(b.value)}
                    onFocus={() => preview(b.value)}
                    onClick={() => void setProps(ids, { blend: b.value })}
                  >
                    {b.value}
                  </DropdownMenuItem>
                  {b.sep && <DropdownMenuSeparator />}
                </div>
              ))}
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
        <span />
      </Row>
    </>
  )
}

export function Appearance({ d }: { d: Design }) {
  const a = d.appearance
  const ids = d.ids
  // FigCraft keeps these open across selections (its `indep_corners` and `blend_open` flags).
  const [corners, setCorners] = useState(false)
  const [blendOpen, setBlendOpen] = useState(false)
  if (!a) return null
  const r = a.radius
  const show = `Show/Hide${a.visibleKeys ? `  ${a.visibleKeys}` : ""}`
  return (
    <Section
      title="Appearance"
      buttons={
        <>
          <IconButton
            icon={a.visible ? Eye : EyeOff}
            tip={show}
            onClick={() => void run("object.toggleVisible", { ids })}
          />
          <Tip tip="Applying a variable to visibility is not in StudCraft yet">
            <button
              type="button"
              aria-label="Apply variable to visibility (not in StudCraft yet)"
              aria-disabled
              className="grid size-6 place-items-center rounded-[5px] text-muted-foreground/50 outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <Variable className="size-(--icon-dense)" strokeWidth={1.5} />
            </button>
          </Tip>
          {a.blends.length > 0 && (
            <IconButton
              icon={Blend}
              tip="Blend mode"
              on={blendOpen}
              onClick={() => setBlendOpen(!blendOpen)}
            />
          )}
        </>
      }
    >
      {a.visibleBound && (
        <Row>
          <BoundField
            ids={ids}
            field="visible"
            lead={Eye}
            label="Visible"
            bound={a.visibleBound}
            wide
          />
          <span />
        </Row>
      )}
      {a.mask && (
        <>
          <Sublabels a="Mask" />
          <Row>
            <Dropdown
              icon={SquareDot}
              label="Mask"
              pick={a.mask}
              onPick={(v) => void setProps(ids, { maskType: v })}
            />
            <span />
          </Row>
        </>
      )}
      <Sublabels a="Opacity" b={r ? "Corner radius" : undefined} />
      <Row>
        {a.opacityBound ? (
          <BoundField
            ids={ids}
            field="opacity"
            lead={Contrast}
            label="Opacity"
            bound={a.opacityBound}
          />
        ) : (
          <NumberField
            spec={{
              ids,
              key: "opacity",
              scale: 100,
              percent: true,
              min: 0,
              max: 100,
            }}
            value={a.opacity}
            lead={Contrast}
            label="Opacity"
            suffix="%"
          />
        )}
        {r &&
          (r.bound ? (
            <BoundField
              ids={ids}
              field="cornerRadius"
              lead={SquareRoundCorner}
              label="Corner radius"
              bound={r.bound}
            />
          ) : (
            <NumberField
              spec={{ ids, key: "appearance.cornerRadius", min: 0 }}
              value={r.value}
              lead={SquareRoundCorner}
              label="Corner radius"
            />
          ))}
        {r?.more ? (
          <IconButton
            icon={Scan}
            tip={r.more}
            on={corners}
            onClick={() => setCorners(!corners)}
          />
        ) : (
          <span />
        )}
      </Row>
      {r?.more && corners && (
        <>
          {r.style && (
            <>
              <Sublabels a="Corner style" />
              <Row>
                <Dropdown
                  icon={SquareRoundCorner}
                  label="Corner style"
                  pick={r.style}
                  checks
                  onPick={(v) => void setProps(ids, { cornerStyle: v })}
                />
                <span />
              </Row>
            </>
          )}
          {[r.corners.slice(0, 2), r.corners.slice(2)]
            .filter((pair) => pair.length > 0)
            .map((pair) => (
              <Row key={pair[0].key}>
                {pair.map((c) =>
                  c.bound ? (
                    <BoundField
                      key={c.key}
                      ids={ids}
                      field={c.key}
                      lead={CORNER_ICONS[c.corner]}
                      label={c.label}
                      bound={c.bound}
                    />
                  ) : (
                    <NumberField
                      key={c.key}
                      spec={{ ids, key: `appearance.${c.key}`, min: 0 }}
                      value={c.value}
                      lead={CORNER_ICONS[c.corner]}
                      label={c.label}
                    />
                  )
                )}
                <span />
              </Row>
            ))}
          {r.round && (
            <>
              <Sublabels a="Corner smoothing" />
              <Row>
                <NumberField
                  spec={{
                    ids,
                    key: "appearance.cornerSmoothing",
                    percent: true,
                    min: 0,
                    max: 100,
                  }}
                  value={r.smoothing}
                  lead={Spline}
                  label="Corner smoothing"
                  suffix="%"
                />
                <Tip tip="Set corner smoothing to 60%">
                  <button
                    type="button"
                    aria-label="iOS: set corner smoothing to 60%"
                    onClick={() => void setProps(ids, { cornerSmoothing: 0.6 })}
                    className="h-6 justify-self-start rounded-[5px] border px-2 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    iOS
                  </button>
                </Tip>
                <span />
              </Row>
            </>
          )}
        </>
      )}
      {(blendOpen || a.blendSet) && a.blends.length > 0 && (
        <BlendRow ids={ids} blend={a.blend} blends={a.blends} />
      )}
    </Section>
  )
}
