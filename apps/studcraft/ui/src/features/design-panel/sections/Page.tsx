// The page's sections with nothing selected (FigCraft's `crates/ui-egui/src/panels/right.rs`
// `page_section`): the page's background, the file's colour profile, its local variables and local
// styles, and the page's Export button. What shows is the bridge's (`design/page.rs`); edits go
// through `../fields` (`run`, `act("page", …)`) and the opacity is a number field (`page.opacity`).
// The background's swatch opens the colour picker (its fields are `page.bg.…` keys).

import { useState } from "react"
import { ChevronDown, Grid3x3, Image, Library, Sparkles, Type, type LucideIcon } from "@/components/icons"

import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { Page as P, PageProfile, PageStyleRow } from "@/design-model/page"
import type { PaintEdit, Phase, Picker } from "@/design-model/paints"
import { cn } from "@/lib/utils"
import { PickerPopover } from "../color"
import { act, NumberField, Row, run, Section, Tip, useDraft } from "../fields"
import { PageExport } from "./Export"

/** The background: swatch, hex (or the colour variable it follows) and opacity (FigCraft:
 * `widgets::paint_field` as `page_section` uses it). */
function Background({ p }: { p: P }) {
  const [picker, setPicker] = useState(false)
  const { text, setText, commit } = useDraft((typed) => {
    if (typed !== p.hex) void act("page", "background", { text: typed })
  })
  return (
    <div className="flex h-8 items-center pr-2 pl-4">
      <div className="flex h-6 w-full min-w-0 items-center rounded-[5px] bg-muted text-xs">
        {/* FigCraft's `PickerTarget::PageBackground`: a plain colour (no paint type or blend rows). */}
        <span className="ml-0.5 grid shrink-0">
          <PickerPopover
            paint={p.paint}
            label="Edit colour"
            open={picker}
            onOpenChange={setPicker}
            load={() => act("page", "picker") as Promise<Picker | null>}
            revision={p}
            ids={[p.id]}
            onEdit={(edit: PaintEdit, phase: Phase) => act("page", "edit", { edit, phase })}
            onClose={() => void act("page", "close")}
          />
        </span>
        {p.bound ? (
          <Tip tip="Variables are not in StudCraft yet">
            <span aria-label={`Background colour variable ${p.bound}`} className="mx-2 min-w-0 flex-1 truncate rounded-[4px] bg-accent px-1.5 text-xs text-muted-foreground">
              {p.bound}
            </span>
          </Tip>
        ) : (
          <input
            aria-label="Background colour"
            value={text ?? p.hex}
            onFocus={(e) => {
              setText(p.hex)
              e.currentTarget.select()
            }}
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
              }
            }}
            className="h-6 min-w-0 flex-1 bg-transparent px-2 text-xs outline-none"
          />
        )}
        <span aria-hidden className="h-4 w-px shrink-0 bg-background" />
        <div className="w-12 shrink-0">
          <NumberField spec={{ ids: [p.id], key: "page.opacity", scale: 100, percent: true, min: 0, max: 100 }} value={p.opacity} suffix="%" label="Opacity" />
        </div>
      </div>
    </div>
  )
}

/** File ▸ Color profile: pick sRGB or Display P3, then keep the colours' appearance (convert the
 * values) or keep the values (reinterpret them). FigCraft: `dialogs/color_profile.rs`. */
function ProfileDialog({ p, chosen, setChosen }: { p: P; chosen: string | null; setChosen: (c: string | null) => void }) {
  const pick = p.profiles.find((x) => x.id === chosen)
  const apply = (convert: boolean) => {
    void run("file.colorProfile", { profile: chosen, convert })
    setChosen(null)
  }
  return (
    <Dialog open={chosen !== null} onOpenChange={(open) => !open && setChosen(null)}>
      <DialogContent className="sm:max-w-[380px]">
        <DialogHeader>
          <DialogTitle>Color profile</DialogTitle>
          <DialogDescription className="text-xs">Color values in this file are in this color space.</DialogDescription>
        </DialogHeader>
        <div role="radiogroup" aria-label="Color profile" className="grid gap-1">
          {p.profiles.map((x: PageProfile) => {
            const label = x.id === p.profile ? `${x.label} (current)` : x.label
            return (
              <button
                key={x.id}
                type="button"
                role="radio"
                aria-checked={x.id === chosen}
                aria-label={label}
                onClick={() => setChosen(x.id)}
                className="flex h-7 items-center gap-2 rounded-[5px] px-1 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
              >
                <span className={cn("grid size-3.5 place-items-center rounded-full border", x.id === chosen && "border-primary")}>
                  {x.id === chosen && <span className="size-1.5 rounded-full bg-primary" />}
                </span>
                {label}
              </button>
            )
          })}
        </div>
        {chosen === p.profile || !pick ? (
          <p className="text-xs text-muted-foreground">Choose another profile to change it.</p>
        ) : (
          <>
            <p className="text-xs">
              Keep appearance converts every color value to {pick.label} so colors look the same. Keep values leaves the numbers as they are, so colors shift.
            </p>
            {!pick.srgb && (
              <p className="text-xs text-muted-foreground">The canvas previews colors in sRGB; PNG, JPG and WebP exports that use the file&apos;s profile are tagged Display P3.</p>
            )}
            <DialogFooter>
              <Button size="sm" onClick={() => apply(true)}>
                Keep appearance
              </Button>
              <Button size="sm" variant="outline" onClick={() => apply(false)}>
                Keep values
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  )
}

/** The file's colour profile; another one opens the dialog that asks how to change it. */
function ColorProfile({ p }: { p: P }) {
  const [chosen, setChosen] = useState<string | null>(null)
  const current = p.profiles.find((x) => x.id === p.profile)
  return (
    <Section title="Color profile">
      <div className="flex h-8 items-center pr-2 pl-4">
        <DropdownMenu>
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                aria-label={`Color profile ${current?.label ?? ""}`}
                className="flex h-6 w-[140px] items-center rounded-[5px] bg-muted px-2 text-left text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
              />
            }
          >
            <span className="truncate">{current?.label}</span>
            <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
          </DropdownMenuTrigger>
          <DropdownMenuContent className="w-40">
            <DropdownMenuGroup>
              {p.profiles.map((x) => (
                <DropdownMenuItem key={x.id} className="text-xs" onClick={() => x.id !== p.profile && setChosen(x.id)}>
                  {x.label}
                </DropdownMenuItem>
              ))}
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <ProfileDialog p={p} chosen={chosen} setChosen={setChosen} />
    </Section>
  )
}

const STYLE_ICONS: Record<string, LucideIcon> = { text: Type, paint: Image, effect: Sparkles, grid: Grid3x3 }

/** One local style (FigCraft: `style_picker.rs` `local_styles`' rows): its swatch or icon, name and
 * a text style's size and line height. Editing one is not in StudCraft yet. */
function StyleRow({ s, indent }: { s: PageStyleRow; indent: boolean }) {
  const Icon = STYLE_ICONS[s.kind] ?? Image
  return (
    <Tip tip={`${s.tip}\nEditing styles is not in StudCraft yet`}>
      <button
        type="button"
        aria-label={s.name}
        aria-disabled
        className={cn("flex h-7 w-full items-center gap-2 pr-2 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring", indent ? "pl-7" : "pl-4")}
      >
        {s.swatch ? (
          <span className="size-4 shrink-0 rounded-[3px] ring-1 ring-foreground/15" style={{ background: s.swatch }} />
        ) : (
          <Icon className="size-(--icon-dense) shrink-0 text-muted-foreground" strokeWidth={1.5} />
        )}
        <span className="min-w-0 flex-1 truncate">{s.name}</span>
        {s.meta && <span className="shrink-0 text-xs text-muted-foreground">{s.meta}</span>}
      </button>
    </Tip>
  )
}

export function Page({ d }: { d: Design }) {
  const p = d.page
  if (!p) return null
  const styles = p.styles.length > 0
  return (
    <>
      <Section title="Page">
        <Background p={p} />
      </Section>
      <ColorProfile p={p} />
      <Section title="Local variables" dim={p.variables === 0}>
        <Row>
          <Tip tip="Variables are not in StudCraft yet">
            <button
              type="button"
              aria-label={`Open variables (${p.variables})`}
              aria-disabled
              className="col-span-2 flex h-6 w-[200px] items-center gap-2 rounded-[5px] bg-muted px-2 text-left text-xs text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <Library className="size-(--icon-dense) shrink-0" strokeWidth={1.5} />
              Open variables ({p.variables})
            </button>
          </Tip>
          <span />
        </Row>
      </Section>
      <Section title="Local styles" dim={!styles}>
        {p.styles.map((g) => (
          <div key={g.title} role="group" aria-label={g.title}>
            <div className="flex h-6 items-center px-4 text-xs text-muted-foreground">{g.title}</div>
            {g.folders.map((f) => (
              <div key={f.name}>
                {f.name && (
                  <div className="flex h-6 items-center px-4 text-xs font-semibold">
                    <span className="truncate">{f.name}</span>
                  </div>
                )}
                {f.styles.map((s) => (
                  <StyleRow key={s.id} s={s} indent={f.name !== ""} />
                ))}
              </div>
            ))}
          </div>
        ))}
      </Section>
      <PageExport />
    </>
  )
}
