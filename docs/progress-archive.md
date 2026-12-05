# Progress archive

The full StudCraft progress log, moved from `STUDCRAFT.md` on 2026-12-04. `STUDCRAFT.md` keeps the
last 10 entries as one line each; new entries go there first, and older ones move here.

## Log (oldest first)
- 2026-12-04: phases 1-4 (egui plan): foundation crates and skills commands; Roblox export and
  Studio plugin (184 objects built in Studio on PC, Xbox, two phones; `TextScaled` needs
  `TextWrapped`); egui reskin; Roblox mode. Phase 5 unfinished.
- 2026-12-04: build plan v2 adopted. Tagged `egui-attempt`; removed the egui reskin, `studcraft-ui`,
  `studcraft-sections`, the app rebrand and placeholder icon; FigCraft's app back to original.
- 2026-12-04: step 1 task 1: `studcraft-bridge`; tests on ridgeline: a pan's strips rebuild the same picture as a whole render, a pointer drag moves a layer, a corner radius redraws only patches, Delete goes through FigCraft's keymap.
- 2026-12-04: step 1 tasks 2-5 written: Tauri app (`apps/studcraft`, its own workspace with
  FigCraft's krilla patch and build profiles), test screen (canvas + overlay, layers, corner radius,
  meter, scripted measurement), way A commands, way B crate, control channel for agents.
- 2026-12-04: step 1 tasks 6-7: installed fonts in both ways (way A scans as FigCraft's app does; way
  B gets names, then files on demand); shop and ridgeline match FigCraft's app in same-view
  screenshots; FigCraft's agent server (`mcp --attach`) adds a rectangle live in both ways.
- 2026-12-04: step 1 decided: way A. Removed way B (WebAssembly engine, agent relay, font hand-over,
  the `installed_faces` change to `crates/text`); the app's commands lost their `a_` prefix.
- 2026-12-04: step 2: app shell from prototype v4 (`ui/src/app`, feature registry, Home, Canvas
  page, empty Gallery/Style/Connections), file flows with the system's Open/Save dialogs, unsaved
  questions (file and window), recent files in `prefs.json`, layers panel (rows, Shift/Ctrl,
  open/close, rename, eye, lock, find, drag, pages). Same rows, same Shift/Ctrl selection and same
  find results as FigCraft's app on the shop file.
- 2026-12-04: step 3 (canvas interactions): FigCraft's canvas overlay rules ported to
  `studcraft-bridge/src/overlay.rs` (shape outlines, per-layer selection outlines and the box,
  hover rule, `locked_in` handles, size label rules, constraint lines, shape and arc handles, Scale
  pivot, rotation origin, drop indicators, guides with labels, measured box); input: modifier keys
  re-send the pointer, frame label boxes go back to the engine, edge pan in the tick, triple click.
  Interface: `CanvasOverlay` draws it all, `place.ts` (FigCraft's `place_labels`), `cursor.tsx`
  (drawn rotate and crosshair). 8 new bridge tests; side by side with FigCraft on 14 cases.
- 2026-12-04: step 4 (canvas toolbar): `toolbar.rs` (FigCraft's toolbar model), `actions.rs`
  (Actions palette), `keys.rs` (FigCraft's canvas keys; Escape, Enter, Delete, arrows and number
  keys were missing before), previews in `overlay.rs`; interface `features/toolbar` (pill, flyouts,
  modes, pills, palette with All / Assets / Plugins tabs) in the canvas's new `canvasOverlay`
  slot; tool refusals and unbuilt interface keys show a note; the canvas takes the keyboard when a
  file opens. 17 new bridge tests; side by side with FigCraft (flyout, ellipse, pen and Escape,
  edit pill, shape builder, palette, Draw mode).
- 2026-12-04: step 5 (design panel): `studcraft-bridge/src/design/` (the `Design` model, FigCraft's
  field maths and scrubbing, one module per section with its own fields and actions) and the
  interface's `features/design-panel` (`fields.tsx` shared widgets, `sections/*`, `color/` the
  colour picker), section models in `ui/src/design-model/`. 39 new bridge tests; side by side with
  FigCraft on a rectangle, frame, auto layout frame, ellipse, mixed selection, text, nothing
  selected, the colour picker, effects, grids and export. Bug hunt: a typed value was committed
  twice (an empty undo step) and Escape kept what was typed; fixed in every text field
  (`useDraft`).
- 2026-12-04: step 6 (right-click menu): `studcraft-bridge/src/context_menu/` (the menu as
  FigCraft builds it, Select layer) and `src/clipboard.rs` (FigCraft's copy and paste rules over a
  `Clipboard` the app gives: arboard in `src-tauri/src/clipboard.rs`); the interface's
  `features/context-menu`. 11 new bridge tests; side by side with FigCraft on overlapping layers,
  a rectangle, an instance, a frame, an image, nothing selected, a layer row and Shift+F10. Bug
  hunt: a tall menu scrolled and was cut off; it now moves up to fit.
- 2026-12-04: step 7 (text editing): `studcraft-bridge/src/text_edit/` (FigCraft's
  `text_key_event` and its caret, selection and composition drawing), Typography on a range in
  `design/typography*` and `design/field.rs`; the interface's `features/text-edit` (a hidden typing
  box at the caret takes the keyboard, so the IME works). 11 new bridge tests; side by side with
  FigCraft on a selected word, Ctrl+B, typing, a list from Ctrl+Shift+8, a double-click and Tab.
  Bug hunt: after Enter in a panel field the keyboard went nowhere (the canvas takes it back now),
  and a key pressed just as typing started was dropped (typed now).
- 2026-12-04: step 8 (StudCraft features): bridge `hiding.rs`, `view_mode.rs`, `roblox/`,
  `library.rs`; engine `studcraft_view` (View mode on the read-only gate) and
  `studcraft.agent.instructions`; the app's `agents.rs`, `connect.rs`, `studio.rs`, `library.rs`
  and its `mcp` mode; the interface's `features/{roblox,view-mode,send-to-studio}` and the
  Connections, Gallery, Style and Home pages. New bridge, skills and MCP tests; checked in the
  real app with scratch folders for the agents files, the agent folder and Studio's plugins.
- 2026-12-04: step 9 (installer): `tauri.installer.conf.json` (NSIS, per user, `StudCraft.exe`,
  ships `studcraft.toml`, skills, rules, the shop example and FigCraft's licence files),
  `npm run installer`, examples found beside the installed program; `docs/beta-checklist.md`.
  Installed silently into a scratch folder, used (Roblox mode, the shop example, Test it, the
  plugin install) and uninstalled cleanly.

## Step status when the log was archived

**Build plan v2 is done: step 9, the Windows installer and private beta checklist, approved by the
owner** (commit `a21754216`)
(plan [`docs/plan-step-9.md`](docs/plan-step-9.md), checklist
[`docs/beta-checklist.md`](docs/beta-checklist.md)). `npm run installer` in `apps/studcraft` makes
`target/release/bundle/nsis/StudCraft Beta_<version>_x64-setup.exe`. Step 8 (StudCraft features)
was approved by the owner (commit `33ce49ee2`) (plan
[`docs/plan-step-8.md`](docs/plan-step-8.md)). Roblox mode's hidden list, the device tabs
(PC, Phone, Console) with their marks on the canvas, the Roblox section, View and Edit, Send to
Studio and the plugin install, agents through `studcraft-app.exe mcp` with the Connections page,
the Gallery, the Style page and Home's agent strip, each a registered feature. Step 9 is the plan's last step; Settings are still in no step (asked,
not decided).
- 2026-12-04: app experience Part A: `.studcraft` files with a header (`studcraft_core::format`, engine `app_format`), StudCraft wording for engine text (`studcraft_core::brand`), About page with open-source licenses, Import dialog; 3 bridge tests (`branding.rs`).
- 2026-12-04: step 2: app shell from prototype v4, file flows, recent files, layers panel.
- 2026-12-04: step 4: toolbar, Actions palette, canvas keys (`toolbar.rs`, `actions.rs`, `keys.rs`); 17 bridge tests.
