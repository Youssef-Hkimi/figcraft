// The Position section (FigCraft's `panels/right.rs` `position_fields`): alignment (distribute and
// tidy up from three layers), X and Y, absolute position in an auto layout frame, rotation with
// rotate and flip, and constraints in a frame. What shows is the bridge's (`design/position.rs`).

import {
  AlignCenterHorizontal,
  AlignCenterVertical,
  AlignEndHorizontal,
  AlignEndVertical,
  AlignHorizontalDistributeCenter,
  AlignStartHorizontal,
  AlignStartVertical,
  Angle,
  FlipHorizontal2,
  FlipVertical2,
  Pin,
  RotateCw,
} from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Position as P } from "@/bridge"
import { cn } from "@/lib/utils"
import { Choice, IconButton, NumberField, Row, run, Section, Segmented, setProps, Sublabels, Tip } from "../fields"

const H_CONSTRAINTS: [string, string][] = [
  ["left", "Left"],
  ["right", "Right"],
  ["leftRight", "Left & right"],
  ["center", "Center"],
  ["scale", "Scale"],
]
const V_CONSTRAINTS: [string, string][] = [
  ["top", "Top"],
  ["bottom", "Bottom"],
  ["topBottom", "Top & bottom"],
  ["center", "Center"],
  ["scale", "Scale"],
]

export function Position({ ids, p }: { ids: string[]; p: P }) {
  const align = (cmd: string) => () => void run(cmd, { ids })
  const body = (
    <div className={cn(p.nested && "pointer-events-none opacity-50")}>
      <Sublabels a="Alignment" />
      <Row>
        <Segmented
          disabled={!p.can_align}
          why={p.align_why}
          items={[
            { icon: AlignStartVertical, tip: "Align left", onClick: align("align.left") },
            { icon: AlignCenterVertical, tip: "Align horizontal centers", onClick: align("align.hcenter") },
            { icon: AlignEndVertical, tip: "Align right", onClick: align("align.right") },
          ]}
        />
        <Segmented
          disabled={!p.can_align}
          why={p.align_why}
          items={[
            { icon: AlignStartHorizontal, tip: "Align top", onClick: align("align.top") },
            { icon: AlignCenterHorizontal, tip: "Align vertical centers", onClick: align("align.vcenter") },
            { icon: AlignEndHorizontal, tip: "Align bottom", onClick: align("align.bottom") },
          ]}
        />
        {p.distribute ? (
          <DropdownMenu>
            <Tip tip="Distribute and tidy">
              <DropdownMenuTrigger
                render={<button type="button" aria-label="Distribute and tidy" className="grid size-6 place-items-center rounded-[5px] outline-none hover:bg-accent" />}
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
                <DropdownMenuItem className="text-xs" disabled={!p.can_tidy} onClick={align("arrange.tidy")}>
                  Tidy up
                </DropdownMenuItem>
              </DropdownMenuGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        ) : (
          <span />
        )}
      </Row>
      <Sublabels a="Position" />
      <Row>
        <NumberField spec={{ ids, key: "x" }} value={p.x} lead="X" label="X" />
        <NumberField spec={{ ids, key: "y" }} value={p.y} lead="Y" label="Y" />
        {p.parent_auto_layout ? (
          <IconButton
            icon={Pin}
            on={p.absolute === true}
            tip={p.absolute ? "Use auto layout" : "Ignore auto layout (absolute position)"}
            onClick={() => void setProps(ids, { absolute: !p.absolute })}
          />
        ) : (
          <span />
        )}
      </Row>
      <Sublabels a="Rotation" />
      <Row>
        <NumberField spec={{ ids, key: "absoluteRotation" }} value={p.rotation} lead={Angle} label="Rotation" suffix="°" />
        <Segmented
          items={[
            { icon: RotateCw, tip: "Rotate 90° right", onClick: align("object.rotateRight") },
            // lucide names these icons by their axis line: the mirrored-left-right picture is FlipVertical2.
            { icon: FlipVertical2, tip: "Flip horizontal", onClick: align("object.flipH") },
            { icon: FlipHorizontal2, tip: "Flip vertical", onClick: align("object.flipV") },
          ]}
        />
        <span />
      </Row>
      {p.in_frame && (
        <>
          <Sublabels a="Constraints" />
          <Row>
            <Choice value={p.horizontal} options={H_CONSTRAINTS} label="Horizontal constraint" onPick={(v) => void setProps(ids, { constraints: { horizontal: v } })} />
            <Choice value={p.vertical} options={V_CONSTRAINTS} label="Vertical constraint" onPick={(v) => void setProps(ids, { constraints: { vertical: v } })} />
            <span />
          </Row>
        </>
      )}
    </div>
  )
  return <Section title="Position">{p.nested ? <Tip tip="Layers in an instance take their position from the main component">{body}</Tip> : body}</Section>
}
