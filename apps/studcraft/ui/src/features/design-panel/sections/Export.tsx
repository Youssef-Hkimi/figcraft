// The design panel's Export section (FigCraft's `crates/ui-egui/src/panels/export_panel.rs`): a row
// per export setting (size, suffix, format, its advanced options, remove; a PDF's print settings
// under it), a preview, and the "Export N layers" button. What shows is the bridge's
// (`design/export.rs`); edits are `export.*` commands, or `act("export", …)` where FigCraft's panel
// works something out first; the button asks where to save through the app (`exportDialog`).

import { useEffect, useRef, useState, type ReactNode } from "react"
import { Popover } from "@base-ui/react/popover"
import { Check, ChevronDown, ChevronRight, Ellipsis, Minus, Plus } from "@/components/icons"
import { toast } from "sonner"

import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuShortcut, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import type { Design } from "@/bridge"
import type { Export as E, ExportRow } from "@/design-model/export"
import { getState } from "@/app/store"
import { cn } from "@/lib/utils"
import { act, IconButton, run, Section, Tip, useDraft } from "../fields"

/** Export through the app's dialogs (one file: Save; several: a folder) and say what was written.
 * FigCraft: `export_layers` (and the page's `page_section`). */
export async function exportWith(params: { ids: string[] } | { page: true }) {
  const engine = getState().engine
  if (!engine) return
  try {
    const said = await engine.exportDialog(params)
    if (said) toast(said)
  } catch (e) {
    toast.error(String(e))
  }
}

/** A full-width outlined button row (FigCraft: `wide_button`): one line, a long name ends with an
 * ellipsis and shows in full on hover. */
export function WideButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <div className="flex h-10 items-center pr-2 pl-4">
      <Tip tip={label}>
        <button
          type="button"
          aria-label={label}
          onClick={onClick}
          className="h-6 w-full truncate rounded-[5px] border px-2 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        >
          {label}
        </button>
      </Tip>
    </div>
  )
}

/** A checkbox in a popover (FigCraft: `widgets::checkbox`). */
export function CheckRow({ label, on, onClick }: { label: string; on: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={on}
      aria-label={label}
      onClick={onClick}
      className="flex h-7 w-full items-center gap-2 rounded-[5px] px-2 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
    >
      <span className={cn("grid size-3.5 shrink-0 place-items-center rounded-[3px] border", on && "border-primary bg-primary text-primary-foreground")}>
        {on && <Check className="size-(--icon-dense)" strokeWidth={2} />}
      </span>
      {label}
    </button>
  )
}

/** A radio button in a popover (FigCraft: `widgets::radio`). */
function RadioRow({ label, on, onClick }: { label: string; on: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      role="radio"
      aria-checked={on}
      aria-label={label}
      onClick={onClick}
      className="flex h-7 w-full items-center gap-2 rounded-[5px] px-2 text-left text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
    >
      <span className={cn("grid size-3.5 shrink-0 place-items-center rounded-full border", on && "border-primary")}>
        {on && <span className="size-1.5 rounded-full bg-primary" />}
      </span>
      {label}
    </button>
  )
}

/** A popover opened by `trigger` (FigCraft: a toggle-button popup, 216 wide, closed by a click
 * outside). */
function Pop({ trigger, tip, onOpen, children }: { trigger: React.ReactElement; tip: string; onOpen?: () => void; children: ReactNode }) {
  return (
    <Popover.Root onOpenChange={(open) => open && onOpen?.()}>
      <Tip tip={tip}>
        <Popover.Trigger render={trigger} />
      </Tip>
      <Popover.Portal>
        <Popover.Positioner className="isolate z-50" side="bottom" align="end" sideOffset={4}>
          <Popover.Popup className="w-54 rounded-xl bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/10 outline-none">{children}</Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  )
}

/** A text field that commits on Enter, Tab or leaving (Escape cancels). */
function TextField({ value, label, placeholder, className, onCommit }: { value: string; label: string; placeholder?: string; className?: string; onCommit: (v: string) => void }) {
  const { text, setText, commit } = useDraft((typed) => {
    if (typed !== value) onCommit(typed)
  })
  return (
    <input
      aria-label={label}
      value={text ?? value}
      placeholder={placeholder}
      onFocus={(e) => {
        setText(value)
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
      className={cn("h-6 min-w-0 rounded-[5px] bg-muted px-2 text-xs outline-none placeholder:text-muted-foreground hover:ring-1 hover:ring-border focus:ring-1 focus:ring-ring/60", className)}
    />
  )
}

/** The size: typed ("2x", "512w", "0.5") or picked from the presets (FigCraft: `combo_field`). */
function SizeField({ value, presets, onSet }: { value: string; presets: string[]; onSet: (s: string) => void }) {
  return (
    <div className="flex h-6 w-[52px] shrink-0 items-center rounded-[5px] bg-muted hover:ring-1 hover:ring-border">
      <TextField value={value} label="Size" className="w-full bg-transparent pr-0 pl-1.5 hover:ring-0 focus:ring-0" onCommit={onSet} />
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<button type="button" aria-label="Size presets" className="grid h-6 w-3.5 shrink-0 place-items-center text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring" />}
        >
          <ChevronDown className="size-(--icon-dense)" />
        </DropdownMenuTrigger>
        <DropdownMenuContent className="w-24">
          <DropdownMenuGroup>
            {presets.map((p) => (
              <DropdownMenuItem key={p} className="text-xs" onClick={() => onSet(p)}>
                {p}
                {p === value && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
              </DropdownMenuItem>
            ))}
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  )
}

/** The format menu (FigCraft: `setting_row`'s dropdown; "XML" says what it is on hover). */
function FormatMenu({ e, row, onPick }: { e: E; row: ExportRow; onPick: (ext: string) => void }) {
  const current = e.formats.find((f) => f.ext === row.format)
  const trigger = (
    <DropdownMenuTrigger
      render={
        <button
          type="button"
          aria-label={`Format ${current?.label ?? ""}`}
          className="flex h-6 w-[54px] shrink-0 items-center rounded-[5px] bg-muted px-1.5 text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
        />
      }
    >
      {current?.label}
      <ChevronDown className="ml-auto size-(--icon-dense) text-muted-foreground" />
    </DropdownMenuTrigger>
  )
  return (
    <DropdownMenu>
      {current?.tip ? <Tip tip={current.tip}>{trigger}</Tip> : trigger}
      <DropdownMenuContent className="w-28">
        <DropdownMenuGroup>
          {e.formats.map((f) => {
            const item = (
              <DropdownMenuItem key={f.ext} className="text-xs" onClick={() => onPick(f.ext)}>
                {f.label}
                {f.ext === row.format && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
              </DropdownMenuItem>
            )
            return f.tip ? (
              <Tip key={f.ext} tip={f.tip}>
                {item}
              </Tip>
            ) : (
              item
            )
          })}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

function Label({ children }: { children: ReactNode }) {
  return <div className="px-2 pt-2 pb-1 text-xs text-muted-foreground">{children}</div>
}

/** A setting's advanced options (FigCraft: `advanced_options`): its checkboxes, then XML's
 * compatibility mode or the pixel formats' colour profile. */
function Advanced({ e, row, update }: { e: E; row: ExportRow; update: (p: Record<string, unknown>) => void }) {
  return (
    <>
      {row.options.map((o) => (
        <CheckRow key={o.key} label={o.label} on={o.on} onClick={() => update({ [o.key]: !o.on })} />
      ))}
      {row.compat !== null && (
        <div role="radiogroup" aria-label="Compatibility">
          <Label>Compatibility</Label>
          {e.compat.map(([key, label]) => (
            <RadioRow key={key} label={label} on={row.compat === key} onClick={() => row.compat !== key && update({ vdCompat: key })} />
          ))}
        </div>
      )}
      {row.profile !== null && (
        <div role="radiogroup" aria-label="Color profile">
          <Label>Color profile</Label>
          {e.profiles.map(([key, label]) => (
            <RadioRow key={key} label={label} on={row.profile === key} onClick={() => row.profile !== key && update({ colorProfile: key })} />
          ))}
        </div>
      )}
    </>
  )
}

/** A PDF setting's print settings: a summary row that opens them (FigCraft: `print_row`,
 * `print_options`). The bleed is typed with a unit ("3 mm", "0.125 in", "9 pt"). */
function PrintRow({ ids, index, row }: { ids: string[]; index: number; row: ExportRow }) {
  const p = row.print
  if (!p) return null
  const print = (params: Record<string, unknown>) => void act("export", "print", { ids, index, ...params })
  return (
    <div className="flex h-[26px] items-center pr-2 pl-4">
      <Pop
        tip="PDF print settings"
        trigger={
          <button
            type="button"
            aria-label={`PDF print settings: ${p.summary}`}
            className="flex h-6 w-full min-w-0 items-center rounded-[5px] pr-1 pl-2 text-xs text-muted-foreground outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring data-[popup-open]:bg-accent"
          >
            <span className="truncate">{p.summary}</span>
            <Ellipsis className="ml-auto size-(--icon-dense) shrink-0" strokeWidth={1.5} />
          </button>
        }
      >
        <div className="flex items-center gap-2 px-2 py-1">
          <span className="text-xs text-muted-foreground">Bleed</span>
          <TextField value={p.bleed} label="Bleed" placeholder="0 mm" className="flex-1" onCommit={(bleed) => print({ bleed })} />
        </div>
        <CheckRow label="Crop marks" on={p.cropMarks} onClick={() => print({ cropMarks: !p.cropMarks })} />
        <CheckRow label="Bleed marks" on={p.bleedMarks} onClick={() => print({ bleedMarks: !p.bleedMarks })} />
        <CheckRow label="CMYK colour" on={p.cmyk} onClick={() => print({ cmyk: !p.cmyk })} />
        {p.needsBleed && <div className="px-2 py-1 text-xs text-muted-foreground">Bleed marks need a bleed</div>}
      </Pop>
    </div>
  )
}

/** One export setting (FigCraft: `setting_row`). `focus`: the user worked on this row, so the
 * preview shows it. */
function SettingRow({ e, ids, index, row, focus }: { e: E; ids: string[]; index: number; row: ExportRow; focus: () => void }) {
  const update = (params: Record<string, unknown>) => {
    focus()
    void run("export.update", { ids, index, ...params })
  }
  return (
    <>
      <div className="flex h-8 items-center gap-1 pr-2 pl-4">
        {row.size !== null && (
          <SizeField
            value={row.size}
            presets={e.sizes}
            onSet={(size) => {
              focus()
              void act("export", "size", { ids, index, size })
            }}
          />
        )}
        <TextField value={row.suffix} label="Suffix" placeholder="Suffix" className="w-0 flex-1" onCommit={(suffix) => update({ suffix })} />
        <FormatMenu e={e} row={row} onPick={(format) => update({ format })} />
        <Pop
          tip="Export settings"
          onOpen={focus}
          trigger={
            <button
              type="button"
              aria-label="Export settings"
              className="grid size-[22px] shrink-0 place-items-center rounded-[5px] outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring data-[popup-open]:bg-accent"
            >
              <Ellipsis className="size-(--icon-dense)" strokeWidth={1.5} />
            </button>
          }
        >
          <Advanced e={e} row={row} update={update} />
        </Pop>
        <IconButton icon={Minus} tip="Remove export setting" onClick={() => void run("export.remove", { ids, index })} />
      </div>
      <PrintRow ids={ids} index={index} row={row} />
    </>
  )
}

// Whether the preview is open, kept while the app runs (FigCraft: `app.ui.export_thumb`).
const PREVIEW_OPEN = "studcraft.exportPreview"

/** Re-render the preview at most this often (ms) while the document changes. */
const PREVIEW_REFRESH = 300
/** Height of the preview box. */
const PREVIEW_H = 160

/** A "Preview" disclosure row; open, it shows the layer as the active setting exports it (FigCraft:
 * `preview`). The picture is the bridge's. */
function Preview({ d, e, index, setIndex }: { d: Design; e: E; index: number; setIndex: (i: number) => void }) {
  const [open, setOpen] = useState(() => sessionStorage.getItem(PREVIEW_OPEN) === "1")
  const [src, setSrc] = useState<string | null>(null)
  // The picture's size in the box: it fits, never past its own pixels.
  const [size, setSize] = useState<[number, number] | null>(null)
  const box = useRef<HTMLDivElement>(null)
  const last = useRef<{ key: string; at: number } | null>(null)
  const ids = d.ids
  const row = e.rows[index]
  // A new layer or options that change what is drawn render at once; other changes at most every
  // PREVIEW_REFRESH.
  const key = JSON.stringify([e.preview, index, row?.options.find((o) => o.key === "contentsOnly")?.on, row?.options.find((o) => o.key === "includeBoundingBox")?.on])
  useEffect(() => {
    if (!open) return
    let live = true
    const l = last.current
    const wait = l && l.key === key ? Math.max(0, PREVIEW_REFRESH - (performance.now() - l.at)) : 0
    const timer = setTimeout(() => {
      const px = Math.round((box.current?.clientWidth ?? 296) * window.devicePixelRatio)
      void act("export", "preview", { ids, index, px }).then((r) => {
        if (!live) return
        setSrc(typeof r === "string" ? r : null)
        last.current = { key, at: performance.now() }
      })
    }, wait)
    return () => {
      live = false
      clearTimeout(timer)
    }
  }, [d, open, key, ids, index])

  const toggle = () => {
    sessionStorage.setItem(PREVIEW_OPEN, open ? "0" : "1")
    setOpen(!open)
  }
  // Fit the box (8 in from each side), never past the picture's own pixels.
  const fit = (w: number, h: number) => {
    const fw = (box.current?.clientWidth ?? 296) - 16
    const k = Math.max(0, Math.min(fw / w, (PREVIEW_H - 16) / h, 1 / Math.max(window.devicePixelRatio || 1, 0.5)))
    setSize([w * k, h * k])
  }
  const Icon = open ? ChevronDown : ChevronRight
  return (
    <>
      <div className="flex h-7 items-center gap-1 pr-2 pl-4">
        <button
          type="button"
          aria-expanded={open}
          aria-label="Preview"
          onClick={toggle}
          className="flex h-6 min-w-0 flex-1 items-center gap-1.5 rounded-[5px] px-1 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Icon className="size-(--icon-dense) text-muted-foreground" />
          Preview
        </button>
        {e.rows.length > 1 && row && (
          <DropdownMenu>
            <DropdownMenuTrigger
              render={
                <button
                  type="button"
                  aria-label={`Preview setting ${row.short}`}
                  className="flex h-6 w-[76px] shrink-0 items-center rounded-[5px] bg-muted px-1.5 text-xs outline-none hover:ring-1 hover:ring-border focus-visible:ring-2 focus-visible:ring-ring"
                />
              }
            >
              <span className="truncate">{row.short}</span>
              <ChevronDown className="ml-auto size-(--icon-dense) shrink-0 text-muted-foreground" />
            </DropdownMenuTrigger>
            <DropdownMenuContent className="w-32">
              <DropdownMenuGroup>
                {e.rows.map((r, i) => (
                  <DropdownMenuItem key={r.short} className="text-xs" onClick={() => setIndex(i)}>
                    {r.short}
                    {i === index && <DropdownMenuShortcut>✓</DropdownMenuShortcut>}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
      {open && (
        <div className="pr-2 pb-2 pl-4">
          <div
            ref={box}
            role="img"
            aria-label={`Preview of ${e.button?.replace(/^Export /, "") ?? "the export"}`}
            className="grid place-items-center overflow-hidden rounded-[4px] border"
            style={{ height: PREVIEW_H, backgroundImage: "repeating-conic-gradient(var(--muted) 0 25%, transparent 0 50%)", backgroundSize: "16px 16px" }}
          >
            {src && (
              <img
                src={src}
                alt=""
                onLoad={(ev) => fit(ev.currentTarget.naturalWidth || 1, ev.currentTarget.naturalHeight || 1)}
                style={size ? { width: size[0], height: size[1] } : { visibility: "hidden" }}
              />
            )}
          </div>
        </div>
      )}
    </>
  )
}

export function Export({ d }: { d: Design }) {
  // The setting the preview shows (FigCraft: `export_preview_index`): the row last worked on.
  const [index, setIndex] = useState(0)
  const e = d.export
  if (!e) return null
  const ids = d.ids
  const shown = e.rows.length ? Math.min(index, e.rows.length - 1) : 0
  const tip = e.mixed ? "Replace mixed export settings" : "Add export setting"
  return (
    <Section title="Export" dim={e.rows.length === 0} buttons={<IconButton icon={Plus} tip={tip} onClick={() => void act("export", "add", { ids })} />}>
      {e.mixed && <p className="px-4 pb-2 text-xs text-muted-foreground">Click + to replace mixed content</p>}
      {e.rows.map((row, i) => (
        <SettingRow key={i} e={e} ids={ids} index={i} row={row} focus={() => setIndex(i)} />
      ))}
      {e.preview && <Preview d={d} e={e} index={shown} setIndex={setIndex} />}
      {e.button && <WideButton label={e.button} onClick={() => void exportWith({ ids })} />}
    </Section>
  )
}

/** The page's Export section: the whole page as one PNG (FigCraft: `export_panel.rs`
 * `page_section`). */
export function PageExport() {
  return (
    <Section title="Export">
      <WideButton label="Export page as PNG" onClick={() => void exportWith({ page: true })} />
    </Section>
  )
}
