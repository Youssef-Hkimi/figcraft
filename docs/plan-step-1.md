# Step 1 plan: the canvas test (way A vs way B)

Goal: decide where FigCraft's engine runs inside the Tauri app by building both ways small and
measuring them on Yosef's PC. No panels, no v4 design. Plan: `vault/Briefs/Build plan v2.md`.

## What FigCraft's canvas does (the parts we reuse)
- Picture: `figcraft_render` draws a page into a CPU `Pixmap` for a `View` (origin, scale, size).
  `Retained` keeps the last image and redraws only what a pan uncovers or an edit touches
  (`crates/ui-egui/src/canvas/render_worker.rs`: `Job` → `Pixels::Whole` or `Patches`).
- Zoom and pan live in the engine (`ds.view`, `screen_to_page`).
- Input: the canvas turns mouse events into `PointerEvent {kind, x, y (page), sx, sy (screen),
  shift, alt, cmd, ctrl, zoom}` and calls `session.pointer(&ev)` (`canvas.rs`, `canvas/input.rs`).
- On top: `ToolState`'s `Overlay` (marquee, guides, cursor, pen…) and selection handles are plain
  data (`Serialize`); egui draws them (`canvas/handles.rs`, `canvas/overlays.rs`).

## Shape
- `crates/studcraft-bridge` (L6, no egui): holds one engine session; open a file; pages and a
  layers list; set the view (pan, zoom, size); render the view (whole or changed patches, RGBA);
  pointer and key events; overlay + selection box + handle positions in screen pixels;
  `run(id, params)` for any engine command. Plain Rust, compiles native and wasm32. Both ways use it,
  so they differ only in where it runs.
- Way A: `apps/studcraft/src-tauri` wraps the bridge in Tauri commands; pixels go to the interface
  as raw binary (no JSON).
- Way B: `apps/studcraft/engine-wasm` wraps the same bridge with `wasm-bindgen`; the interface
  loads it and draws straight onto the canvas.
- Interface `apps/studcraft/ui` (Vite + React + shadcn preset `b27GcrRo`): one typed bridge file
  `src/bridge.ts` with two back-ends (A: Tauri, B: wasm) and a switch, so both run in one app.

## Tasks (each ends with build, its checks, commit)
1. **Bridge crate.** `studcraft-bridge` with open / view / render / pointer / overlay / run;
   registered in `xtask/src/layers.rs` (L6). Done: `cargo test -p studcraft-bridge` opens
   `examples/ridgeline-app.figcraft`, renders it, drags a layer by pointer events and the layer
   moved; a render equals `figcraft_render::render_view` of the same view.
2. **Tauri + shadcn skeleton.** shadcn skill (`npx skills add shadcn/ui`), `npx shadcn@latest init
   --preset b27GcrRo --template vite` in `apps/studcraft/ui`; Tauri 2 in `src-tauri`; app opens a
   window. Done: `cargo tauri dev` shows the shadcn page.
3. **Test screen.** Canvas area, plain layers list, one corner-radius field (shadcn Input), meter
   (frame rate, drag delay, open time), A/B switch, Open file. Done: renders with dummy data.
4. **Way A.** Tauri commands over the bridge; canvas draws whole images and patches; overlay and
   handles drawn by the interface from bridge positions; pan, zoom, select, move, resize through
   the engine's pointer tools; corner radius through an engine command. Done: ridgeline opens and
   all of that works in the window.
5. **Way B.** `engine-wasm` built for `wasm32-unknown-unknown` with `wasm-bindgen`; same screen,
   same input. Done: same checks as task 4 with the switch on B.
6. **Fonts.** craft-fonts embedded in both (native and wasm builds read `CRAFT_FONTS_DIR`), plus the
   fonts installed on the PC (the shop uses Fredoka): way A scans them at start as FigCraft's app
   does; way B gets their names from the Rust side and each file when text uses it
   (`figcraft_text::fontdb::installed_faces`, `// STUDCRAFT:`), as FigCraft's browser build does.
   Done: text in ridgeline and the shop matches FigCraft's app in a side-by-side screenshot.
7. **Claude through MCP.** FigCraft's MCP server connected to the running app (way A in-process);
   Claude adds a rectangle and it appears live. Way B: relay if small, otherwise a written note of
   what it needs. Done: a rectangle added from Claude Code shows without reload.
8. **Measure and compare.** A built-in scripted run (pan, zoom, drag) on ridgeline and a shop file
   for each way: frame rate while panning, drag delay, open time; screenshots against FigCraft's
   own app (`--control`, `ui.screenshot`). Yosef tries both. Done: the report table.

## Gate (both ways, on Yosef's PC)
- [x] Both files look identical to FigCraft's own app.
- [ ] Zoom and pan smooth (meter close to the screen's refresh rate): pan yes; zoom 12-30 frames a
  second in both ways ([report](step-1-report.md)).
- [x] Select, drag and resize follow the mouse with no visible lag.
- [x] Typing a corner radius updates the canvas at once.
- [x] Claude adds a rectangle through MCP and it appears live.

Then report (table, what felt better, recommendation, worries) and **stop for Yosef's choice**.
Report: [`step-1-report.md`](step-1-report.md). **Decision (2026-12-04): way A**; way B removed (kept in
commit `41d1ff698`).

## Risks
- Disk: D: had 7.3 GB free, C: 5.6 GB at the start of step 1; Tauri and wasm builds need several GB.
- Tauri 2 and the shadcn preset add npm and crate dependencies (licences checked when added).
- FigCraft's `AGENTS.md` rule 11 (no Tauri) is overridden by the owner's plan (`docs/decisions.md`).
