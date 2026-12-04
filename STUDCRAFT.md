# STUDCRAFT.md: read this first

StudCraft Beta is a Windows app for Roblox creators: a **Tauri app** whose interface is **React +
shadcn/ui** (rebuilt from prototype v4: Home, Canvas, Gallery, Style, Connections, plus FigCraft's
design panel, layers, toolbar and right-click menu rebuilt to behave exactly like FigCraft's), running
on **FigCraft's own engine**, reused, not rewritten. AI agents (Claude, Codex, others) drive the same
engine over MCP; finished GUIs go to Roblox Studio through `studcraft-export` and the Studio plugin.
The owner, Yosef, has almost no coding experience: plain words, exact steps when he must act, and
never claim something works unless it was built and run.

Plan (source of truth): `D:\StudCraft\vault\Briefs\Build plan v2.md`; prompts per step:
`vault\Briefs\Build prompt v2.md`. The first try (egui reskin, phases 1-5) is retired and saved
under Git tag `egui-attempt`; don't bring it back without asking.

## Rules (short)
Parity with FigCraft
1. FigCraft's own app (`apps/figcraft`, unchanged) is the reference. A rebuilt control is done only
   after a side-by-side check with screenshots of both.
2. Never re-implement engine behaviour in the interface. Missing capability = a new engine command,
   recorded in `docs/decisions.md`.
3. Spec for each control: FigCraft's interface code `crates/ui-egui` and `docs/*-parity.md`.

Easy to change later
4. Interface: one folder per feature (`features/design-panel/fill`, `features/context-menu`, …),
   each registered in one list; add or remove = one folder + one line.
5. All visual values from the shadcn theme tokens. No hard-coded colours or sizes.
6. The interface talks to the engine **only** through the one typed bridge file.
7. Back-end StudCraft code stays in `crates/studcraft-*`. Engine changes are small, marked
   `// STUDCRAFT: <why>` and listed below.
8. Hide, don't delete, FigCraft features the beta doesn't show, through settings (`studcraft.toml`).

Token efficiency
9. Read this file first. Never read the codebase wide (~480k lines): grep the symbol, read ranges.
10. Plan once per step in `docs/plan-step-N.md` (small numbered tasks, each with a done check).
11. Build and test only what changed (`cargo check -p`, `cargo test -p`, the interface's own checks);
    full `cargo xtask ci` only before a Git checkpoint.
12. Long logs: first error only. Same problem after three attempts: stop, explain, smaller step.

Also: no `unwrap`/`expect`/`panic` outside tests, `cargo xtask layers` (register new crates in
`xtask/src/layers.rs`), tests for new code (`tests/it/main.rs`). Decisions: one dated line in
`docs/decisions.md`. No Mac/Linux work. No upstream pulls without asking. Keep `LICENSE-MIT`,
`LICENSE-APACHE`, `NOTICE`; credit FigCraft in About and README; no ArtCraft/FigCraft branding.
FigCraft's `AGENTS.md` rule 11 ("Rust only, no Tauri or webview") is deliberately overridden by
the owner's plan for StudCraft's own app; it still holds for FigCraft's crates.

## Base, remotes, toolchain
- Frozen base: FigCraft `main` at `28824a8886cd1ab0ba1250138dacd1d36d47d02a`.
- `origin` https://github.com/Youssef-Hkimi/figcraft, `upstream` https://github.com/storytold/figcraft.
  Local clone `D:\StudCraft\studcraft-beta`.
- Fonts: `../craft-fonts` pinned to `37827adc` (branch `studcraft-frozen`); embedded via
  `.cargo/config.toml` (`CRAFT_FONTS_DIR`). After changing it: `cargo clean -p figcraft-text`.
- Rust stable in `D:\Rust` (`RUSTUP_HOME=D:\Rust\rustup`, `CARGO_HOME=D:\Rust\cargo`, add
  `D:\Rust\cargo\bin` to PATH in each shell), MSVC Build Tools 2022 in `D:\BuildTools`.
  Run ci with `CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0` (16 jobs: Windows error 1450; incremental fills D:).

## Where things live
FigCraft (summary of its `AGENTS.md`, `docs/architecture.md`)
- Layers (`cargo xtask layers`): geom, color L0; doc L1; layout, text, pathops, collab, plugin L2;
  render, format L3; svg, pdf, vectordrawable L4; engine L5; ui-egui, mcp, agent, collab-net L6;
  then `apps/`. Nothing below L6 uses egui, so the interface is replaceable.
- Engine session and commands: `crates/engine/src/cmd.rs` (registry, `spec!(id, label, params,
  undoable, run)`), areas in `crates/engine/src/cmd/*`; ~700 ids shared by UI, menus, CLI, control
  channel, MCP. Commands never open dialogs; they `request_ui`.
- Pointer tools and canvas logic: `crates/engine/src/canvas/tools.rs` (`ToolId`, `PointerEvent`,
  `Handle`, `Overlay`, `ToolState`), plus `canvas/{snap,guides,shape_handles,textedit,vectoredit}.rs`.
- Renderer: `crates/render/src` (`draw.rs`, `retained.rs` caching, `lod.rs`; pan/zoom benches in
  `pan_bench_tests.rs`, `zoom_bench_tests.rs`).
- Menu catalog `crates/engine/src/catalog.rs` (`cargo xtask parity`); keymap `keymap.rs`.
- MCP server `crates/mcp/src` (`server.rs`, `tools.rs`, `headless.rs`, `docs/mcp.md`). Headless:
  `figcraft-cli mcp --automation-read-root DIR --automation-write-root DIR`.
- Code generation (Dev Mode): `crates/engine/src/dev/codegen.rs`.
- FigCraft's app `apps/figcraft` (reference, keep unchanged); run with
  `cargo run -p figcraft -- --control <port> [file]` (`docs/control-protocol.md`, `ui.screenshot`).
- Spec for rebuilt controls: `crates/ui-egui`, `docs/ui-parity.md`, other `docs/*-parity.md`.
- How FigCraft's canvas works: `figcraft_render` draws a `View` into a CPU `Pixmap`; `Retained`
  redraws only what changed (`ui-egui/src/canvas/render_worker.rs`, `Pixels::Whole`/`Patches`).
  Zoom and pan live in the engine (`ds.view`, `screen_to_page`). Mouse → `PointerEvent` (page and
  screen coordinates, modifiers, zoom) → `session.pointer` (`canvas.rs`, `canvas/input.rs`).
  Overlay (`canvas/tools.rs` `Overlay`) and handles are plain data the interface draws on top.

StudCraft
| Where | What |
|---|---|
| `crates/studcraft-core` (L2) | `REGISTRY` (feature list, empty), `studcraft.toml` settings (`is_shown`, `set_hidden`, `reload`), `search_roots`, `init()`; `roblox.rs`: devices, insets, limits, `check` |
| `crates/studcraft-skills` (L2) | Loads `skills/*/SKILL.md` and `rules/*.md` (frontmatter list; full text on request), `init()` |
| `crates/studcraft-export` (L2) | Frame → Roblox instance tree → Luau or plugin JSON; `check.rs` device checks |
| `crates/studcraft-bridge` (L6) | The bridge to the engine: `Bridge` opens a file (path or bytes), view (resize, pan, zoom), `render` → `Frame` (whole, or a shift + uncovered strips on a pan, or patches after an edit; straight-alpha sRGB RGBA), `pointer`, `key` (FigCraft's keymap), `overlay` (`overlay.rs`: FigCraft's canvas overlay rules ported: shape outlines, hover, transform box and handles, size label, constraint lines, shape and arc handles, drop indicators, smart guides and measuring, marquee, frame name labels), `modifiers` (a modifier key re-sends the pointer), `set_labels` (the drawn label boxes, for presses on labels), `autopan` (a drag held at the edge pans), `accent`, `layers`, `run`; `tick` = one screen refresh, packed (4-byte JSON length, JSON, pixels), with the active file (`file.rs`) and the engine's UI requests (`dialog.saveAs`, `dialog.unsaved`); `layers.rs`: FigCraft's layers panel rules ported (rows, open/closed, Shift range anchor, reveal, arrow keys, drop); `toolbar.rs`: FigCraft's floating toolbar model (groups, each group's last tool, Draw mode, the vector edit and shape builder pills, tools refused with a reason), sent with a tick only when it changed; `actions.rs`: FigCraft's Actions palette (recents, commands by menu, search, the Assets tab's components and styles; engine commands only); `keys.rs`: FigCraft's canvas keys (vector edit and shape builder keys first, Escape steps out before it deselects, Delete ends a pen path, Enter places a shape or edits the selection, arrows nudge, resize, rotate or pan, number keys set opacity, held keys don't repeat commands); `design/`: FigCraft's Design panel ported, one module per section (`Bridge::design` lays them out in FigCraft's order with Mixed as `None`; `field.rs`: FigCraft's number field maths, typed, stepped and scrubbed as one undo step; `<section>.<key>` fields and `design_act` actions per module; fonts through `figcraft-text`, layout through `figcraft-layout`, brushes through `figcraft-pathops`); `context_menu/`: FigCraft's right-click menu ported (the right-click's pick, the items for a selection or the canvas with the ones added or swapped for what is selected, Select layer, shortcuts, greyed items with StudCraft's reasons; from the canvas, a layer row or the keyboard); `text_edit/`: FigCraft's typing on the canvas ported (keys go to the engine's text editor with FigCraft's shortcuts live, copy and paste of characters keeping their formatting, an IME composition shown before it is committed; `Input` `text`, `preedit`, `commit`; `overlay.rs`: the caret, selected characters and composition underline as `Overlay.text`), and Typography acts on the selected characters; `clipboard.rs`: FigCraft's system clipboard use (Copy mirrors text or SVG, Paste takes another app's newer design layers, picture, SVG or text, Paste here, Paste to replace, Copy as CSS/SVG/PNG/text, Copy link) for the menu, keys and palette; the app gives it Windows' clipboard (`arboard`); `hiding.rs`: Roblox mode's hidden list (the palette, the right-click menu and the Design panel leave hidden features out; a hidden feature's key says it is turned off); `view_mode.rs`: View and Edit (the engine's read-only gate; `for_agent` lifts it while an agent's request runs); `roblox/`: the device tabs and their marks on the canvas (`Input::Device`, `devices` and `marks` in a tick), the Roblox section's report and Send to Studio's export; `library.rs`: the Gallery's cards and pictures, the Style page's styles and variables and their Markdown description |
| `studio-plugin/` | Roblox Studio import plugin (`StudCraftImport.server.luau`) and the shop example |
| `skills/`, `rules/`, `studcraft.toml` | Example skill and rule; settings (no file = plain FigCraft) |
| `apps/studcraft/` | A Cargo workspace of its own (FigCraft's ci never builds it): `src-tauri/` (window, engine commands, `control.rs`: FigCraft's control channel, one listener; `agents.rs`: the agents switch, port, token file and agent folder, and `studcraft-app.exe mcp` (FigCraft's MCP server on stdio, talking to the open window); `connect.rs`: Set up for Claude Code and Codex, Test it; `studio.rs`: Send to Studio's Save and Copy, the plugin install; `library.rs`: Gallery and Style commands; `fonts.rs`: installed fonts), `prefs.rs`: StudCraft's own `prefs.json` (recent files), native Open/Save dialogs in `main.rs`), `ui/` (React + shadcn; `src/bridge.ts` is the only door to the engine; `src/app/` the shell: store, sidebar, top bar, file actions; features in `src/features/*`, listed once in `src/features/registry.ts`), `src-tauri/tauri.installer.conf.json` and `npm run installer` (the Windows setup file, `docs/beta-checklist.md`), `tools/look.mjs` (screenshots, clicks, gestures in parts and the accessibility tree of the running app over WebView2 remote debugging), `examples/shop.figcraft` |
| `docs/studcraft-details.md` | Export rules, skills lookup, Roblox limits (sections on the egui look are history) |

The Tauri app must call `studcraft_core::init()` and `studcraft_skills::init()` at startup
(FigCraft's own app no longer does).

## Commands added (`crates/engine/src/studcraft.rs`)
| Id | Params | Returns |
|---|---|---|
| `studcraft.skills.list` / `.get` / `.reload` | `{kind?, applies_to?, include_disabled?}` / `{name, kind?, reference?}` / `{}` | items + warnings / entry with `text` / `{loaded, warnings}` |
| `studcraft.export.roblox` | `{id?, format?: luau\|json\|both, assets?, gui?}` | `{gui, objects, code?, json?, warnings}` |
| `studcraft.roblox.devices` / `.check` / `.frame` | `{}` / `{id?, devices?}` / `{device, x?, y?, parent?, name?}` | devices + limits / findings per device / `{id}` (undoable) |
| `studcraft.settings.get` / `.hide` / `.reload` | `{ids?}` / `{id, hidden?}` / `{}` | hidden list |
| `studcraft.agent.instructions` | `{}` | `{text, skills, rules}`: the build, check, export loop and the skills and rules that apply to `gui` |

MCP resources: `studcraft://skills`, `studcraft://skill/{name}`, `studcraft://rule/{name}`
(`crates/mcp/src/studcraft.rs`). Agents reach the open window with `studcraft-app.exe mcp` (`apps/studcraft/src-tauri/src/agents.rs`): it reads the port and token the window wrote and connects again after a restart.

## STUDCRAFT changes in FigCraft files
| File | Change |
|---|---|
| `Cargo.toml` | workspace deps `studcraft-core`, `-skills`, `-export`, `-bridge`; `apps/studcraft` excluded (its own workspace) |
| `xtask/src/layers.rs` | `STUDCRAFT` layer table (bridge at L6), one `layer.extend` line, skills/export → core allowed |
| `crates/engine/Cargo.toml`, `src/lib.rs`, `src/cmd.rs` | deps; `mod studcraft;`; `list.extend(crate::studcraft::specs())` |
| `crates/engine/src/studcraft.rs` | new, StudCraft-owned: the command adapter |
| `crates/mcp/src/lib.rs`, `resources.rs`, `server.rs`, `studcraft.rs` | skills and rules as MCP resources; one line in the instructions; `Server::named` (an app built on the engine tells agents its own name) |
| `crates/mcp/tests/it/protocol.rs` | `resources_and_templates` expects the two StudCraft templates too |
| `crates/text/build.rs` | Windows test fix: font-pack paths compared as written (`{:?}`) |
| `crates/engine/src/lib.rs`, `src/session/new.rs` | `Session.studcraft_view` (View mode), off by default |
| `crates/engine/src/sharing/live.rs`, `src/sharing/live/events.rs` | `STUDCRAFT_VIEW` reason; `live_read_only` also refuses edits in View mode |
| `README.md`, `CLAUDE.md`, `AGENTS.md` | StudCraft header and FigCraft credit; "read STUDCRAFT.md first" |

`crates/ui-egui`, `apps/figcraft`, `apps/figcraft-cli`, `apps/figcraft-web`, `assets/` and
`ATTRIBUTION.md` are identical to the frozen base.

## Current step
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

## Progress log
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
