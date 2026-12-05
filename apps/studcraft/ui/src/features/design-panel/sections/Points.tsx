// The selected points' section while a vector is edited (FigCraft's `crates/ui-egui/src/panels/
// vector_panel.rs` `points`): alignment, position and dimensions of the points, corner radius,
// handle mirroring, and the stroke's cap and join at them; with the Variable width tool, the
// selected width point. What shows is the bridge's (`design/points.rs`); every edit is a
// `vector.edit.*` command on the selected points.

import {
  AlignCenterHorizontal,
  AlignCenterVertical,
  AlignEndHorizontal,
  AlignEndVertical,
  AlignHorizontalDistributeCenter,
  AlignStartHorizontal,
  AlignStartVertical,
  Spline,
  SquareRoundCorner,
} from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { Points as P } from "@/design-model/points"
import { act, Choice, NumberField, Row, run, Section, Segmented, Sublabels, Tip, useDraft } from "../fields"

function Note({ text }: { text: string }) {
  return <p className="px-4 pb-2 text-xs text-muted-foreground">{text}</p>
}

/**
 * X or Y of the points. With one value it is a number field (typed, stepped, scrubbed). Showing
 * Mixed, what is typed or stepped goes to the bridge as it is (`act("points", "position")`): a
 * value sets every point's own coordinate, `+10` or `*2` applies to each point's own. FigCraft:
 * `number_field_mixed` and `point_edit`.
 */
function PointField({ ids, axis, value }: { ids: string[]; axis: "x" | "y"; value: number | null }) {
  const label = axis.toUpperCase()
  const { text, setText, commit } = useDraft((typed) => {
    if (typed) void act("points", "position", { axis, text: typed })
  })
  if (value !== null) return <NumberField spec={{ ids, key: `points.${axis}` }} value={value} lead={label} label={label} />
  return (
    <div className="flex h-6 min-w-0 items-center rounded-[5px] bg-muted text-xs ring-ring/60 focus-within:ring-1 hover:ring-1 hover:ring-border">
      <span aria-hidden className="grid size-6 shrink-0 place-items-center text-muted-foreground select-none">
        {label}
      </span>
      <input
        aria-label={label}
        value={text ?? ""}
        placeholder="Mixed"
        onFocus={() => setText("")}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault()
            commit()
            e.currentTarget.blur()
          } else if (e.key === "Escape") {
            e.preventDefault()
            setText(null)
            e.currentTarget.blur()
          } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
            e.preventDefault()
            void act("points", "position", { axis, steps: e.key === "ArrowUp" ? 1 : -1, big: e.shiftKey })
          }
        }}
        className="h-6 w-full min-w-0 bg-transparent pr-2 outline-none placeholder:text-muted-foreground"
      />
    </div>
  )
}

/** The Variable width tool's selected width point. FigCraft: `width_point`. */
function WidthPointFields({ ids, p }: { ids: string[]; p: P }) {
  const w = p.width
  if (!w) return <Note text="Drag the stroke to add a width point" />
  const key = (field: string) => `points.${field}.${w.index}`
  return (
    <>
      <Sublabels a="Position" b="Width" />
      <Row>
        <NumberField spec={{ ids, key: key("t"), scale: 100, percent: true }} value={w.t} suffix="%" label="Position" />
        <NumberField spec={{ ids, key: key("width"), min: 0 }} value={w.width} lead={Spline} label="Width" />
        <span />
      </Row>
      {/* Each side's reach from the centre line (Alt-drag a handle on the canvas for one side). */}
      <Sublabels a="Left side" b="Right side" />
      <Row>
        <NumberField spec={{ ids, key: key("left"), min: 0 }} value={w.left} lead={Spline} label="Left side width" />
        <NumberField spec={{ ids, key: key("right"), min: 0 }} value={w.right} lead={Spline} label="Right side width" />
        <span />
      </Row>
    </>
  )
}

/** Alignment of the selected points (the commands with no ids act on them); distribute from three
 * points, no tidy up. FigCraft: `right.rs` `align_row` with `AlignTarget::Points`. */
function AlignRow({ count }: { count: number }) {
  const align = (cmd: string) => () => void run(cmd, {})
  return (
    <>
      <Sublabels a="Alignment" />
      <Row>
        <Segmented
          items={[
            { icon: AlignStartVertical, tip: "Align left", onClick: align("align.left") },
            { icon: AlignCenterVertical, tip: "Align horizontal centers", onClick: align("align.hcenter") },
            { icon: AlignEndVertical, tip: "Align right", onClick: align("align.right") },
          ]}
        />
        <Segmented
          items={[
            { icon: AlignStartHorizontal, tip: "Align top", onClick: align("align.top") },
            { icon: AlignCenterHorizontal, tip: "Align vertical centers", onClick: align("align.vcenter") },
            { icon: AlignEndHorizontal, tip: "Align bottom", onClick: align("align.bottom") },
          ]}
        />
        {count > 2 ? (
          <DropdownMenu>
            <Tip tip="Distribute and tidy">
              <DropdownMenuTrigger
                render={
                  <button
                    type="button"
                    aria-label="Distribute and tidy"
                    className="grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                  />
                }
              >
                <AlignHorizontalDistributeCenter className="size-(--icon-dense)" strokeWidth={1.5} />
              </DropdownMenuTrigger>
            </Tip>
            <DropdownMenuContent className="w-60">
              <DropdownMenuGroup>
                <DropdownMenuItem className="text-xs" onClick={align("distribute.horizontal")}>
                  Distribute horizontal spacing
                </DropdownMenuItem>
                <DropdownMenuItem className="text-xs" onClick={align("distribute.vertical")}>
                  Distribute vertical spacing
                </DropdownMenuItem>
              </DropdownMenuGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        ) : (
          <span />
        )}
      </Row>
    </>
  )
}

/** A point style from its menu: "layer" is the layer's own (null). */
const style = (v: string) => (v === "layer" ? null : v)

export function Points({ d }: { d: Design }) {
  const p = d.points
  if (!p) return null
  const ids = d.ids
  if (p.widthTool)
    return (
      <Section title={p.title}>
        <WidthPointFields ids={ids} p={p} />
      </Section>
    )
  return (
    <Section title={p.title}>
      {/* Alignment first; the count is the engine's, so it shows when only another edited layer has points selected. */}
      {p.count > 0 && <AlignRow count={p.count} />}
      {p.empty ? (
        <Note text="Select points to edit their position, radius and mirroring" />
      ) : (
        <>
          <Sublabels a="Position" />
          <Row>
            <PointField ids={ids} axis="x" value={p.x} />
            <PointField ids={ids} axis="y" value={p.y} />
            <span />
          </Row>
          {p.size && (
            <>
              <Sublabels a="Dimensions" />
              <Row>
                <NumberField spec={{ ids, key: "points.w", min: 0 }} value={p.size.width} lead="W" label="Width" />
                <NumberField spec={{ ids, key: "points.h", min: 0 }} value={p.size.height} lead="H" label="Height" />
                <span />
              </Row>
            </>
          )}
          <Sublabels a="Corner radius" />
          <Row>
            <NumberField spec={{ ids, key: "points.radius", min: 0 }} value={p.radius} lead={SquareRoundCorner} label="Corner radius" />
            <span />
            <span />
          </Row>
          <Sublabels a="Mirroring" />
          <Row>
            <div className="col-span-2 grid">
              <Choice value={p.mirroring} options={p.mirrorings} label="Mirroring" onPick={(mode) => void run("vector.edit.mirroring", { mode })} />
            </div>
            <span />
          </Row>
          {/* The stroke where it ends and turns at these points. */}
          <Sublabels a="End point" b="Join" />
          <Row>
            <Choice value={p.cap} options={p.caps} label="End point" onPick={(v) => void run("vector.edit.strokeCap", { cap: style(v) })} />
            <Choice value={p.join} options={p.joins} label="Join" onPick={(v) => void run("vector.edit.strokeJoin", { join: style(v) })} />
            <span />
          </Row>
        </>
      )}
    </Section>
  )
}
