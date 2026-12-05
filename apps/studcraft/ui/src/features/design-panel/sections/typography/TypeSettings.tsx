// The Type settings popover (FigCraft's `panels/typography/fields.rs` `type_settings`,
// `decoration_details`, `position_row`): Basics (decoration and how it looks, letter case, list,
// list spacing, paragraph indent, hanging punctuation and list, Korean word breaks, vertical trim,
// wrap style, text direction, truncation and max lines), Details (position and OpenType features)
// and, for a variable font, Variable (named instances and axes). The values come from the
// section's model; what the font offers from `act("typography", "face")`.

import { useEffect, useState } from "react"
import { Popover } from "@base-ui/react/popover"
import { Ellipsis } from "@/components/icons"

import type { FaceInfo, TypeSettings as S, Typography } from "@/design-model/typography"
import { cn } from "@/lib/utils"
import { act, fmt, NumberField, run, setProps, Tip } from "../../fields"
import { setStyle } from "./style"
import { Caption, Check, FieldRow, Seg, TypedField } from "./controls"
import { VariableTab } from "./VariableTab"

type Tab = "basics" | "details" | "variable"

/** The underline and strikethrough samples draw their own line. */
const DECORATIONS = [
  { value: "none", tip: "None", sample: "—" },
  { value: "underline", tip: "Underline", sample: <span className="underline">U</span> },
  { value: "strikethrough", tip: "Strikethrough", sample: <span className="line-through">S</span> },
] as const

const CASES = [
  { value: "original", tip: "As typed", sample: "—" },
  { value: "upper", tip: "Uppercase", sample: "AG" },
  { value: "lower", tip: "Lowercase", sample: "ag" },
  { value: "title", tip: "Title case", sample: "Ag" },
  // Small capitals drawn from capitals (FigCraft: glyphs.rs `small_caps_sample`).
  {
    value: "smallCaps",
    tip: "Small caps",
    sample: (
      <span>
        A<span className="text-[8.5px]">G</span>
      </span>
    ),
  },
] as const

export function TypeSettings({ t }: { t: Typography }) {
  const [open, setOpen] = useState(false)
  const [tab, setTab] = useState<Tab>("basics")
  const [face, setFace] = useState<FaceInfo | null>(null)
  // What the font offers, asked again whenever the panel's model changes while open.
  useEffect(() => {
    if (!open) return
    let live = true
    void act("typography", "face", { ids: t.ids }).then((f) => live && setFace((f as FaceInfo | null) ?? null))
    return () => {
      live = false
    }
  }, [open, t])
  const tabs: [Tab, string][] = [
    ["basics", "Basics"],
    ["details", "Details"],
  ]
  if (face?.variable) tabs.push(["variable", "Variable"])
  const shown = tabs.some(([k]) => k === tab) ? tab : "basics"
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Tip tip="Type settings">
        <Popover.Trigger
          render={
            <button
              type="button"
              aria-label="Type settings"
              aria-pressed={open}
              className={cn(
                "grid size-6 place-items-center rounded-[5px] text-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring",
                open && "bg-accent",
              )}
            />
          }
        >
          <Ellipsis className="size-(--icon-dense)" strokeWidth={1.5} />
        </Popover.Trigger>
      </Tip>
      <Popover.Portal>
        <Popover.Positioner className="isolate z-50 outline-none" side="bottom" align="end" sideOffset={4}>
          <Popover.Popup
            aria-label="Type settings"
            className="z-50 max-h-(--available-height) w-66 overflow-y-auto rounded-2xl bg-popover p-3 text-popover-foreground shadow-lg ring-1 ring-foreground/5 outline-none dark:ring-foreground/10"
          >
            <div role="tablist" aria-label="Type settings" className="mb-1 flex gap-3">
              {tabs.map(([k, label]) => (
                <button
                  key={k}
                  type="button"
                  role="tab"
                  aria-selected={shown === k}
                  onClick={() => setTab(k)}
                  className={cn("text-[11.5px] font-semibold outline-none focus-visible:ring-2 focus-visible:ring-ring", shown === k ? "text-foreground" : "text-muted-foreground")}
                >
                  {label}
                </button>
              ))}
            </div>
            <div role="tabpanel">
              {shown === "basics" && <Basics ids={t.ids} s={t.settings} />}
              {shown === "details" && <Details ids={t.ids} s={t.settings} face={face} />}
              {shown === "variable" && face?.variable && <VariableTab ids={t.ids} v={face.variable} />}
            </div>
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}

// FigCraft: fields.rs `type_settings` (Basics)
function Basics({ ids, s }: { ids: string[]; s: S }) {
  const set = (props: Record<string, unknown>) => void setProps(ids, props)
  return (
    <div>
      <Caption>Decoration</Caption>
      <Seg label="Decoration" items={[...DECORATIONS]} active={s.decoration} onPick={(v) => void setStyle(ids, { textDecoration: v })} />
      {s.look && <DecorationDetails ids={ids} look={s.look} />}
      <Caption>Letter case</Caption>
      <Seg label="Letter case" items={[...CASES]} active={s.case} onPick={(v) => void setStyle(ids, { textCase: v })} />
      <Caption>List style</Caption>
      <Seg
        label="List style"
        items={[
          { value: "none", tip: "No list", sample: "—" },
          { value: "bulleted", tip: "Bulleted list", sample: "•" },
          { value: "numbered", tip: "Numbered list", sample: "1." },
        ]}
        active={s.list}
        onPick={(v) => void run("text.listStyle", { ids, style: v })}
      />
      <div className="h-1.5" />
      <FieldRow label="List spacing">
        <NumberField spec={{ ids, key: "typography.listSpacing", min: 0, max: 10000 }} value={s.listSpacing} label="List spacing" />
      </FieldRow>
      {s.indentOff ? (
        <Tip tip="Paragraph indent applies to left-aligned text">
          <div aria-disabled>
            <FieldRow label="Paragraph indent">
              <NumberField spec={{ ids, key: "typography.paragraphIndent", min: 0, max: 10000 }} value={s.indent} label="Paragraph indent" disabled />
            </FieldRow>
          </div>
        </Tip>
      ) : (
        <FieldRow label="Paragraph indent">
          <NumberField spec={{ ids, key: "typography.paragraphIndent", min: 0, max: 10000 }} value={s.indent} label="Paragraph indent" />
        </FieldRow>
      )}
      <div className="h-1" />
      <Check on={s.hangingPunctuation} label="Hanging punctuation" onToggle={() => set({ hangingPunctuation: !s.hangingPunctuation })} />
      <Check on={s.hangingList} label="Hanging list" onToggle={() => set({ hangingList: !s.hangingList })} />
      <Check on={s.keepWords} label="Keep words whole (Korean)" onToggle={() => set({ wordBreak: s.keepWords ? "normal" : "keepAll" })} />
      <Caption>Vertical trim</Caption>
      <Seg
        label="Vertical trim"
        items={[
          { value: "none", tip: "Standard", sample: "Standard" },
          { value: "capHeight", tip: "Cap height to baseline", sample: "Ag" },
        ]}
        active={s.trim}
        onPick={(v) => set({ leadingTrim: v })}
      />
      <Caption>Wrap style</Caption>
      <Seg
        label="Wrap style"
        items={[
          { value: "auto", tip: "Auto: as many words as fit on each line", sample: "Auto" },
          { value: "balance", tip: "Balance: every line close to the same length", sample: "Balance" },
          { value: "pretty", tip: "Pretty: full lines, no one word alone on the last", sample: "Pretty" },
        ]}
        active={s.wrap}
        onPick={(v) => void run("text.wrapStyle", { ids, style: v })}
      />
      {s.directionShown && (
        <>
          <Caption>Text direction</Caption>
          <Seg
            label="Text direction"
            items={[
              { value: "auto", tip: "Auto: by the first letter with a direction", sample: "Auto" },
              { value: "ltr", tip: "Left to right", sample: "→" },
              { value: "rtl", tip: "Right to left", sample: "←" },
            ]}
            active={s.direction}
            onPick={(v) => void run("text.direction", { ids, direction: v })}
          />
        </>
      )}
      <Caption>Truncate text</Caption>
      <Seg
        label="Truncate text"
        items={[
          { value: "off", tip: "Don't truncate", sample: "Off" },
          { value: "on", tip: "Truncate with an ellipsis", sample: "…" },
        ]}
        active={s.truncating === null ? null : s.truncating ? "on" : "off"}
        onPick={(v) => void act("typography", "truncate", { ids, on: v === "on" })}
      />
      {/* Max lines only matter while truncating; no limit shows "Auto". */}
      {s.truncating === true && (
        <div className="pt-1">
          <FieldRow label="Max lines">
            <NumberField
              spec={{ ids, key: "typography.maxLines", min: 0, max: 10000 }}
              value={s.maxLines ? s.maxLines : null}
              empty={s.maxLines === null ? "Mixed" : "Auto"}
              label="Max lines"
            />
          </FieldRow>
        </div>
      )}
    </div>
  )
}

// FigCraft: fields.rs `decoration_details`
function DecorationDetails({ ids, look }: { ids: string[]; look: NonNullable<S["look"]> }) {
  const lengths = [["textDecorationThickness", "Thickness", look.thickness] as const]
  const all = look.offset ? [...lengths, ["textDecorationOffset", "Offset", look.offset] as const] : lengths
  return (
    <>
      <Caption>Decoration style</Caption>
      <Seg
        label="Decoration style"
        items={[
          { value: "solid", tip: "Solid", sample: "Solid" },
          { value: "dotted", tip: "Dotted", sample: "Dotted" },
          { value: "wavy", tip: "Wavy", sample: "Wavy" },
        ]}
        active={look.style}
        onPick={(v) => void setStyle(ids, { textDecorationStyle: v })}
      />
      <div className="h-1" />
      {all.map(([key, label, l]) => (
        <FieldRow key={key} label={label}>
          <NumberField
            spec={{ ids, key: `typography.${key}`, step: 0.5 }}
            value={l.px}
            empty={l.percent !== null ? `${fmt(l.percent)}%` : l.auto ? "Auto" : "Mixed"}
            label={label}
          />
          {!l.auto && (
            <Tip tip="Back to the font's value">
              <button
                type="button"
                aria-label={`${label}: Auto`}
                onClick={() => void setStyle(ids, { [key]: "auto" })}
                className="shrink-0 rounded-[4px] px-1 text-xs text-primary outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
              >
                Auto
              </button>
            </Tip>
          )}
        </FieldRow>
      ))}
      {look.skipInk !== null && <Check on={look.skipInk} label="Skip ink" onToggle={() => void setStyle(ids, { textDecorationSkipInk: !look.skipInk })} />}
      <FieldRow label="Colour">
        <TypedField
          value={look.color || null}
          empty={look.color === null ? "Mixed" : "Auto"}
          label="Decoration colour"
          onTyped={(text) => void act("typography", "decorationColor", { ids, text })}
          className="flex-1"
        />
      </FieldRow>
    </>
  )
}

// FigCraft: fields.rs `type_settings` (Details), `position_row`
function Details({ ids, s, face }: { ids: string[]; s: S; face: FaceInfo | null }) {
  return (
    <div>
      <div className="truncate py-1 text-xs text-muted-foreground">{face?.name ?? ""}</div>
      <Caption>Position</Caption>
      <Seg
        label="Position"
        items={[
          { value: "none", tip: "None", sample: "—" },
          { value: "superscript", tip: "Superscript", sample: "X²" },
          { value: "subscript", tip: "Subscript", sample: "X₂" },
        ]}
        active={s.position}
        onPick={(v) => void setStyle(ids, { textPosition: v })}
      />
      <div className="h-1" />
      <div role="group" aria-label="OpenType features" className="max-h-80 overflow-y-auto">
        {s.features.map((f) => {
          const supported = !face?.features || face.features.includes(f.tag)
          return (
            <Check
              key={f.tag}
              on={f.on}
              label={f.label}
              tag={f.tag}
              disabled={!supported}
              why={supported ? undefined : "Not in this font"}
              onToggle={() => void act("typography", "feature", { ids, tag: f.tag })}
            />
          )
        })}
      </div>
    </div>
  )
}
