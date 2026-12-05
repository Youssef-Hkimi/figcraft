// The design panel (FigCraft's Design panel, `crates/ui-egui/src/panels/right.rs`): the Design tab
// and the zoom menu, then the sections for the selection in FigCraft's order (the page's with
// nothing selected). Which sections show and their values come from the bridge (`design/`); each
// section is a component in `sections/`.

import { useEffect, useState } from "react"
import { ChevronDown } from "@/components/icons"

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { ScrollArea } from "@/components/ui/scroll-area"
import type { Design } from "@/bridge"
import { slot } from "@/app/features"
import { getState, loop, useApp } from "@/app/store"
import { run, Tip } from "./fields"
import { Appearance } from "./sections/Appearance"
import { Effects } from "./sections/Effects"
import { Export } from "./sections/Export"
import { Fill } from "./sections/Fill"
import { Grids } from "./sections/Grids"
import { FrameToolPanel, Header } from "./sections/Header"
import { Layout } from "./sections/Layout"
import { Modes } from "./sections/Modes"
import { Page } from "./sections/Page"
import { Points } from "./sections/Points"
import { Position } from "./sections/Position"
import { Scale } from "./sections/Scale"
import { SectionNode } from "./sections/SectionNode"
import { SelectionColors } from "./sections/SelectionColors"
import { Shape } from "./sections/Shape"
import { Stroke } from "./sections/Stroke"
import { Typography } from "./sections/Typography"

const ZOOMS: [string, string, string][] = [
  ["Zoom in", "view.zoomIn", "Ctrl+="],
  ["Zoom out", "view.zoomOut", "Ctrl+-"],
  ["Zoom to fit", "view.zoomFit", "Shift+1"],
  ["Zoom to 50%", "view.zoom50", ""],
  ["Zoom to 100%", "view.zoom100", "Shift+0"],
  ["Zoom to 200%", "view.zoom200", ""],
  ["Zoom to selection", "view.zoomSelection", "Shift+2"],
]

/** The zoom menu at the tab row's end, showing the zoom. */
function ZoomMenu() {
  const [zoom, setZoom] = useState(1)
  useEffect(() => loop.listen((t) => setZoom(t.zoom)), [])
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            aria-label="Zoom"
            className="ml-auto flex h-6 w-14 items-center rounded-[5px] px-1.5 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          />
        }
      >
        {Math.round(zoom * 100)}%
        <ChevronDown className="ml-auto size-(--icon-dense) text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-52">
        <DropdownMenuGroup>
          {ZOOMS.map(([label, cmd, keys], i) => (
            <div key={cmd}>
              {i === 3 && <DropdownMenuSeparator />}
              <DropdownMenuItem className="text-xs" onClick={() => void run(cmd)}>
                {label}
                {keys && <DropdownMenuShortcut>{keys}</DropdownMenuShortcut>}
              </DropdownMenuItem>
            </div>
          ))}
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The design panel's model, asked for again whenever the selection or the document changes. */
function useDesign(): Design | null {
  const selection = useApp((s) => s.selection)
  const revision = useApp((s) => s.revision)
  const file = useApp((s) => s.file?.uid ?? null)
  // The tool decides some sections too (the Scale tool's, a vector's points).
  const tool = useApp((s) => (s.toolbar?.bar === "main" ? s.toolbar.tool : (s.toolbar?.bar ?? null)))
  const [design, setDesign] = useState<Design | null>(null)
  useEffect(() => {
    let live = true
    void getState()
      .engine?.design()
      .then((d) => live && setDesign(d))
    return () => {
      live = false
    }
  }, [selection, revision, file, tool])
  return design
}

export function DesignPanel() {
  const d = useDesign()
  // FigCraft's `right_panel`: with the Frame tool on, the Design tab lists the frame presets.
  const frameTool = useApp((s) => s.toolbar?.bar === "main" && s.toolbar.tool === "frame")
  // StudCraft's View mode: the fields are read only (the engine refuses edits too); Export works.
  const view = useApp((s) => s.view)
  return (
    <aside
      className="flex w-80 shrink-0 flex-col border-l bg-background"
      aria-label="Design"
    >
      <div className="flex h-10 items-center gap-0.5 border-b px-2">
        <span
          role="tab"
          aria-selected
          className="rounded-[5px] bg-accent px-2 py-1 text-xs font-semibold"
        >
          Design
        </span>
        {d?.prototype && (
          <Tip tip="Prototyping is not in StudCraft yet">
            <span
              role="tab"
              aria-selected={false}
              aria-disabled
              className="rounded-[5px] px-2 py-1 text-xs font-semibold text-muted-foreground/50"
            >
              Prototype
            </span>
          </Tip>
        )}
        <ZoomMenu />
      </div>
      <ScrollArea className="min-h-0 flex-1">
        {frameTool ? (
          <FrameToolPanel />
        ) : (
          d && (
            <>
              {view && (
                <p className="border-b px-4 py-2 text-xs text-muted-foreground">
                  View mode: switch to Edit in the top bar to change things.
                </p>
              )}
              <fieldset disabled={view} className="contents">
              <Page d={d} />
              <Header d={d} />
              <SectionNode d={d} />
              <Scale d={d} />
              <Points d={d} />
              {d.ids.length > 0 && d.position && (
                <Position ids={d.ids} p={d.position} />
              )}
              <Layout d={d} />
              <Shape d={d} />
              <Appearance d={d} />
              <Modes d={d} />
              <Typography d={d} />
              <Fill d={d} />
              <Stroke d={d} />
              <Effects d={d} />
              <SelectionColors d={d} />
              <Grids d={d} />
              </fieldset>
              <Export d={d} />
              {slot("designSection").map(({ id, element: Part }) => (
                <Part key={id} />
              ))}
            </>
          )
        )}
        <div className="h-20" />
      </ScrollArea>
    </aside>
  )
}
