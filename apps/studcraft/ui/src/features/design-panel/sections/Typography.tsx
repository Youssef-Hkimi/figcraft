// The design panel's Typography section (FigCraft's `crates/ui-egui/src/panels/typography.rs`
// `typography`, `path_row` and `typography/fields.rs` `font_rows`, `paragraph_rows`): the header's
// variable and text style buttons, a bound text's variable, the text style chip, font family
// (the font picker), style and size, line height and letter spacing, paragraph spacing and
// resizing, alignment and the Type settings popover, and text on a path. It edits whole text
// layers. What shows is the bridge's (`design/typography.rs`); edits go through `../fields`
// (`run`, `setProps`, `act("typography", …)`) and number fields.

import { useRef, useState } from "react"
import {
  AlignVerticalJustifyCenter,
  AlignVerticalJustifyEnd,
  AlignVerticalJustifyStart,
  ChevronDown,
  Ellipsis,
  FlipVertical2,
  Grip,
  MoveHorizontal,
  MoveVertical,
  PenTool,
  RotateCcw,
  Square,
  TextAlignCenter,
  TextAlignEnd,
  TextAlignJustify,
  TextAlignStart,
  Type,
  Unlink,
  Variable,
} from "@/components/icons"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { FontRows, StyleChip, Typography as T } from "@/design-model/typography"
import { cn } from "@/lib/utils"
import { act, IconButton, NumberField, Row, run, Section, setProps, Tip } from "../fields"
import { previewStyle, setStyle } from "./typography/style"
import { BoundChip, Greyed, LetterSpacingGlyph, LineHeightGlyph, ParagraphSpacingGlyph, Seg, SpacingField } from "./typography/controls"
import { FontPicker } from "./typography/FontPicker"
import { TypeSettings } from "./typography/TypeSettings"

/** Font sizes offered by the size menu (FigCraft: typography.rs `SIZES`). */
const SIZES = [10, 11, 12, 13, 14, 16, 20, 24, 32, 36, 40, 48, 64, 96, 128]

export function Typography({ d }: { d: Design }) {
  const t = d.typography
  if (!t) return null
  const ids = t.ids
  return (
    <Section
      title="Typography"
      buttons={
        <>
          <Greyed label="Apply variable to text" why="Applying a variable to text is not in StudCraft yet" className="grid size-6 place-items-center rounded-[5px]">
            <Variable className="size-(--icon-dense)" strokeWidth={1.5} />
          </Greyed>
          <Greyed label="Text styles" why="Text styles are not in StudCraft yet" className="grid size-6 place-items-center rounded-[5px]">
            <Grip className="size-(--icon-dense)" strokeWidth={1.5} />
          </Greyed>
        </>
      }
    >
      {t.textVariable !== null && (
        <div className="flex h-8 items-center pr-2 pl-4">
          <BoundChip ids={ids} field="characters" name={t.textVariable} lead={Type} />
        </div>
      )}
      {t.textStyle && <StyleChipRow ids={ids} chip={t.textStyle} />}
      {t.font && <FontRowsView ids={ids} f={t.font} />}
      <ParagraphRows t={t} />
      <PathRows t={t} />
    </Section>
  )
}

/** The text style's chip: its name and local changes, Reset to style and detach.
 * FigCraft: widgets/style_picker.rs `chip` (text). */
function StyleChipRow({ ids, chip }: { ids: string[]; chip: StyleChip }) {
  const tip = chip.mixed
    ? "The selection uses several text styles: picking one is not in StudCraft yet"
    : chip.changes > 0
      ? `Change style (${chip.changes} local changes): picking another style is not in StudCraft yet`
      : "Change style: picking another style is not in StudCraft yet"
  return (
    <div className="flex h-8 items-center gap-1 pr-2 pl-4">
      <Tip tip={tip}>
        <span tabIndex={0} aria-label={`Text style ${chip.name}`} className="flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-[5px] px-1.5 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
          <Type className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
          <span className={cn("truncate", chip.mixed && "text-muted-foreground")}>{chip.name}</span>
          {chip.changes > 0 && <span className="text-muted-foreground">+{chip.changes}</span>}
        </span>
      </Tip>
      {chip.changes > 0 && chip.style !== null && <IconButton icon={RotateCcw} tip="Reset to style" onClick={() => void run("style.apply", { ids, style: chip.style })} />}
      <IconButton icon={Unlink} tip={chip.mixed ? "Detach styles" : "Detach style"} onClick={() => void run("style.detach", { ids, which: "text" })} />
    </div>
  )
}

/** Family, style and size, line height and letter spacing. FigCraft: fields.rs `font_rows`. */
function FontRowsView({ ids, f }: { ids: string[]; f: FontRows }) {
  return (
    <>
      <div className="flex h-8 items-center pr-2 pl-4">
        {f.bound.fontFamily !== null ? <BoundChip ids={ids} field="fontFamily" name={f.bound.fontFamily} /> : <FontPicker ids={ids} family={f.family} />}
      </div>
      {/* The style takes one column; the size and its menu the rest of the row. */}
      <Row>
        {f.bound.fontStyle !== null ? <BoundChip ids={ids} field="fontStyle" name={f.bound.fontStyle} /> : <StyleMenu ids={ids} f={f} />}
        {f.bound.fontSize !== null ? (
          <div className="col-span-2 min-w-0">
            <BoundChip ids={ids} field="fontSize" name={f.bound.fontSize} />
          </div>
        ) : (
          <div className="col-span-2 flex min-w-0 items-center">
            <div className="min-w-0 flex-1">
              <NumberField spec={{ ids, key: "typography.fontSize", min: 1, max: 5000 }} value={f.size} label="Font size" />
            </div>
            <SizeMenu ids={ids} size={f.size} />
          </div>
        )}
      </Row>
      <Row>
        {f.bound.lineHeight !== null ? (
          <BoundChip ids={ids} field="lineHeight" name={f.bound.lineHeight} lead={LineHeightGlyph} />
        ) : (
          <SpacingField ids={ids} field="lineHeight" value={f.lineHeight} number={f.lineHeightValue} glyph={LineHeightGlyph} tip="Line height" />
        )}
        {f.bound.letterSpacing !== null ? (
          <BoundChip ids={ids} field="letterSpacing" name={f.bound.letterSpacing} lead={LetterSpacingGlyph} />
        ) : (
          <SpacingField ids={ids} field="letterSpacing" value={f.letterSpacing} number={f.letterSpacingValue} glyph={LetterSpacingGlyph} tip="Letter spacing" />
        )}
        <span />
      </Row>
    </>
  )
}

/** The style menu: "Apply variable", then the family's styles (hovering one previews it). */
function StyleMenu({ ids, f }: { ids: string[]; f: FontRows }) {
  const [styles, setStyles] = useState<string[] | null>(null)
  // The style the canvas previews (FigCraft: hovering a style shows it on the text).
  const previewing = useRef<string | null>(null)
  const preview = (style: string | null) => {
    if (style === previewing.current) return
    const was = previewing.current
    previewing.current = style
    if (style) void previewStyle(ids, { fontStyle: style })
    else if (was) void run("text.endPreview")
  }
  return (
    <DropdownMenu
      onOpenChange={(open) => {
        if (open && f.family !== null) {
          setStyles(null)
          void act("typography", "styles", { family: f.family }).then((s) => setStyles(Array.isArray(s) ? (s as string[]) : []))
        } else if (!open) {
          preview(null)
        }
      }}
    >
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label="Font style"
            className="flex h-6 min-w-0 items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        <span className={cn("truncate", f.style === null && "text-muted-foreground")}>{f.style ?? "Mixed"}</span>
        <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent className="max-h-80 w-50">
        <DropdownMenuGroup>
          <Tip tip="Applying a variable is not in StudCraft yet">
            <DropdownMenuItem className="text-xs text-muted-foreground/50" closeOnClick={false} aria-disabled>
              Apply variable
            </DropdownMenuItem>
          </Tip>
        </DropdownMenuGroup>
        <DropdownMenuSeparator />
        <DropdownMenuGroup>
          {f.family === null ? (
            <div className="px-2 py-1 text-xs text-muted-foreground">Pick one font family first</div>
          ) : styles !== null && styles.length === 0 ? (
            <div className="px-2 py-1 text-xs text-muted-foreground">Font not installed</div>
          ) : (
            (styles ?? []).map((s) => (
              <DropdownMenuItem
                key={s}
                className="text-xs"
                onPointerEnter={() => preview(s)}
                onFocus={() => preview(s)}
                onClick={() => {
                  previewing.current = null
                  void setStyle(ids, { fontStyle: s })
                }}
              >
                {s}
                {s === f.style && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
              </DropdownMenuItem>
            ))
          )}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The common font sizes beside the size field. */
function SizeMenu({ ids, size }: { ids: string[]; size: number | null }) {
  return (
    <DropdownMenu>
      <Tip tip="Font size">
        <DropdownMenuTrigger
          render={
            <button
              type="button"
              aria-label="Font size"
              className="grid h-6 w-5 shrink-0 place-items-center rounded-[4px] text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            />
          }
        >
          <ChevronDown className="size-(--icon-dense)" />
        </DropdownMenuTrigger>
      </Tip>
      <DropdownMenuContent align="end" className="max-h-90 w-24">
        <DropdownMenuGroup>
          {SIZES.map((v) => (
            <DropdownMenuItem key={v} className="text-xs" onClick={() => void setStyle(ids, { fontSize: v })}>
              {v}
              {size === v && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
            </DropdownMenuItem>
          ))}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** Paragraph spacing and resizing; alignment and Type settings. FigCraft: fields.rs `paragraph_rows`. */
function ParagraphRows({ t }: { t: T }) {
  const ids = t.ids
  const p = t.paragraph
  return (
    <>
      <Row>
        <Tip tip="Paragraph spacing">
          <div className="min-w-0">
            <NumberField spec={{ ids, key: "typography.paragraphSpacing", min: 0, max: 10000 }} value={p.spacing} lead={ParagraphSpacingGlyph} label="Paragraph spacing" />
          </div>
        </Tip>
        <Seg
          label="Resizing"
          items={[
            { value: "widthAndHeight", tip: "Auto width", icon: MoveHorizontal },
            { value: "height", tip: "Auto height", icon: MoveVertical },
            { value: "none", tip: "Fixed size", icon: Square },
            { value: "truncate", tip: "Truncate text", icon: Ellipsis },
          ]}
          active={p.resize}
          onPick={(v) => void setProps(ids, { textAutoResize: v })}
        />
        <span />
      </Row>
      <Row>
        <Seg
          label="Horizontal alignment"
          items={[
            { value: "left", tip: "Align left", icon: TextAlignStart },
            { value: "center", tip: "Align center", icon: TextAlignCenter },
            { value: "right", tip: "Align right", icon: TextAlignEnd },
            { value: "justified", tip: "Justify", icon: TextAlignJustify },
          ]}
          active={p.alignH}
          onPick={(v) => void setProps(ids, { textAlign: v })}
        />
        <Seg
          label="Vertical alignment"
          items={[
            { value: "top", tip: "Align top", icon: AlignVerticalJustifyStart },
            { value: "middle", tip: "Align middle", icon: AlignVerticalJustifyCenter },
            { value: "bottom", tip: "Align bottom", icon: AlignVerticalJustifyEnd },
          ]}
          active={p.alignV}
          onPick={(v) => void setProps(ids, { textAlignVertical: v })}
        />
        <TypeSettings t={t} />
      </Row>
    </>
  )
}

/** Text on a path: where it starts, which side it runs on, and taking it off; or, with a text and
 * a path selected, putting the text on the path. FigCraft: typography.rs `path_row`. */
function PathRows({ t }: { t: T }) {
  const ids = t.ids
  if (t.path) {
    const flip = t.path.flip
    return (
      <Row>
        <NumberField
          spec={{ ids, key: "typography.pathStart", scale: 100, percent: true, min: 0, max: 100 }}
          value={t.path.start === null ? null : t.path.start * 100}
          lead={PenTool}
          label="Start on path"
          suffix="%"
        />
        <div className="flex gap-1">
          <IconButton icon={FlipVertical2} on={flip} tip="Flip text to the other side" onClick={() => void run("text.pathOptions", { ids, flip: !flip })} />
        </div>
        <IconButton icon={Unlink} tip="Remove text from path" onClick={() => void run("text.removeFromPath", { ids })} />
      </Row>
    )
  }
  const sel = t.putOnPath
  if (!sel) return null
  return (
    <div className="flex h-8 items-center pr-2 pl-4">
      <button
        type="button"
        onClick={() => void run("text.onPath", { ids: sel })}
        className="h-6 rounded-[5px] bg-muted px-2.5 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
      >
        Put text on path
      </button>
    </div>
  )
}

