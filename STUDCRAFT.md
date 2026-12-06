# STUDCRAFT.md: read this first

StudCraft Beta is a **Tauri app** for Windows whose interface is **React + shadcn/ui** (rebuilt from
prototype v4: Home, Canvas, Gallery, Style, Connections, plus FigCraft's design panel, layers,
toolbar and right-click menu rebuilt to behave exactly like FigCraft's), running on **FigCraft's own
engine**, reused, not rewritten. The key rules are in `CLAUDE.md`.

Plan (source of truth): `D:\StudCraft\vault\Briefs\Build plan v2.md`; prompts per step:
`vault\Briefs\Build prompt v2.md`. The first try (egui reskin, phases 1-5) is retired and saved
under Git tag `egui-attempt`; don't bring it back without asking.

## Standing rules (owner, 2026-12-05; every session follows them)
1. **No simulated or fake features.** Everything must really work end to end: no mock data, no
   "simulated" buttons, no placeholder flows. If something can't work yet, it isn't shown.
2. **The app is about StudCraft only.** No names of other software, libraries or licences anywhere
   in the app (Settings, About, menus, onboarding, tooltips, errors). Third-party licence texts stay
   plain files in the install folder, never shown or linked in the app.
3. **Use the shadcn MCP server** (`.mcp.json`, server "shadcn") to look up and add components; use
   real shadcn components for everything they cover, never hand-made versions.
4. **Size and readability**, set once in the theme tokens (`ui/src/index.css`): body 14-15 px,
   secondary text 13 px or more, page titles 22-24 px, buttons, inputs and sidebar items 36-40 px
   tall, UI icons 18-20 px, comfortable padding.

## Rules (besides `CLAUDE.md`)
1. Spec for each rebuilt control: FigCraft's interface code `crates/ui-egui` and `docs/*-parity.md`
   (large files: grep them, read ranges).
2. A missing engine capability is a new engine command, recorded in `docs/decisions.md`.
3. Plan once per step in `docs/plan-step-N.md` (small numbered tasks, each with a done check).
4. Checks: `cargo check -p`, `cargo test -p` for the crates changed and the interface's own checks;
   full `cargo xtask ci` only before a Git checkpoint.
5. `cargo xtask layers` (register new crates in `xtask/src/layers.rs`); integration tests in
   `tests/it/main.rs`.
6. No Mac/Linux work. Keep `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` (shipped as plain files in
   the install's `licenses` folder, never shown or linked in the app); credit FigCraft in the README
   only; no ArtCraft/FigCraft logos or branding.
7. FigCraft's guide rule 11 ("Rust only, no Tauri or webview") is deliberately overridden by the
   owner's plan for StudCraft's own app; it still holds for FigCraft's crates.
8. Adding, changing or removing a feature: [`docs/how-to-change.md`](docs/how-to-change.md).
9. People see only **StudCraft**: never put "FigCraft" or `.figcraft` in text the interface, its
   dialogs or its examples show. Files are StudCraft files (`.studcraft`, "StudCraft file";
   `studcraft_core::format`); `.figcraft` files from before still open and are saved as
   `.studcraft`. Engine text that reaches the screen (errors, menu and palette labels) passes
   through `studcraft_core::brand::text` in the bridge. FigCraft is named only in developer docs.

## Base, remotes, toolchain
- Frozen base: FigCraft `main` at `28824a8886cd1ab0ba1250138dacd1d36d47d02a`.
- `origin` https://github.com/Youssef-Hkimi/figcraft, `upstream` https://github.com/storytold/figcraft.
  Local clone `D:\StudCraft\studcraft-beta`.
- Fonts: `../craft-fonts` pinned to `37827adc` (branch `studcraft-frozen`); embedded via
  `.cargo/config.toml` (`CRAFT_FONTS_DIR`). After changing it: `cargo clean -p figcraft-text`.
- Rust stable in `D:\Rust` (`RUSTUP_HOME=D:\Rust\rustup`, `CARGO_HOME=D:\Rust\cargo`, add
  `D:\Rust\cargo\bin` to PATH in each shell), MSVC Build Tools 2022 in `D:\BuildTools`.
  Run ci with `CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0` (16 jobs: Windows error 1450; incremental fills D:).

## Mac build (private test build)
- Repo `Youssef-Hkimi/studcraft-mac` (private; local `D:\StudCraft\studcraft-mac`) holds only the
  build: Actions → Build StudCraft for Mac → Run workflow (branch or commit; optional Mac-only
  tests) gives a universal, ad-hoc-signed `.dmg` as an artifact. It fetches this repo read-only from
  GitHub, so only pushed code is built. Its Mac settings sit on top of `tauri.installer.conf.json`.
- Rule: Mac fixes go only in macOS-only code (`#[cfg(target_os = "macos")]`, Mac files such as
  `connect/mac.rs`), one "macOS only" commit each, so the Windows app is built exactly as before;
  after each: Windows tests and build, then the Mac workflow. Mac-only tests have "mac" in their name.

## Where things live
FigCraft (summary of its guide, `docs/figcraft-agent-guide.md`, and `docs/architecture.md`)
- Layers (`cargo xtask layers`): geom, color L0; doc L1; layout, text, pathops, collab, plugin L2;
  render, format L3; svg, pdf, vectordrawable L4; engine L5; ui-egui, mcp, agent, collab-net L6;
  then `apps/`. Nothing below L6 uses egui, so the interface is replaceable.
- Engine session and commands: `crates/engine/src/cmd.rs` (registry, `spec!(id, label, params,
  undoable, run)`), areas in `crates/engine/src/cmd/*`; ~700 ids shared by UI, menus, CLI, control
  channel, MCP. Commands never open dialogs; they `request_ui`.
- Pointer tools and canvas logic: `crates/engine/src/canvas/tools.rs` (`ToolId`, `PointerEvent`,
  `Handle`, `Overlay`, `ToolState`), plus `canvas/{snap,guides,shape_handles,textedit,vectoredit}.rs`.
- Renderer: `crates/render/src` (`draw.rs`, `retained.rs` caching, `lod.rs`; pan/zoom benches in
  `pan_bench_tests.rs`, `zoom_bench_tests.rs`). How FigCraft's canvas works: `docs/bridge.md`.
- Menu catalog `crates/engine/src/catalog.rs` (`cargo xtask parity`); keymap `keymap.rs`.
- MCP server `crates/mcp/src` (`server.rs`, `tools.rs`, `headless.rs`, `docs/mcp.md`). Headless:
  `figcraft-cli mcp --automation-read-root DIR --automation-write-root DIR`.
- Code generation (Dev Mode): `crates/engine/src/dev/codegen.rs`.
- FigCraft's app `apps/figcraft` (reference, keep unchanged); run with
  `cargo run -p figcraft -- --control <port> [file]` (`docs/control-protocol.md`, `ui.screenshot`).

StudCraft
| Where | What |
|---|---|
| `crates/studcraft-core` (L2) | `REGISTRY` (feature list, empty), `studcraft.toml` settings (`is_shown`, `set_hidden`, `reload`), `search_roots`, `init()`; `roblox.rs`: devices, screen sizes (`SIZES`), size budgets, `layout`, `check`, `check_design`; `format.rs`: the `.studcraft` file format and its header; `brand.rs`: engine text in StudCraft's words |
| `crates/studcraft-skills` (L2) | Loads `skills/*/SKILL.md` and `rules/*.md` (frontmatter list; full text on request), `init()`; `library::REQUIRED`: the sizing skill and rule, always on |
| `crates/studcraft-export` (L2) | Frame → Roblox instance tree → Luau or plugin JSON; `check.rs` device checks |
| `crates/studcraft-bridge` (L6) | The bridge to the engine: `Bridge` (open, view, `render`, pointer, keys, overlay, `tick`) and one module per area (`layers.rs`, `toolbar.rs`, `actions.rs`, `keys.rs`, `design/`, `context_menu/`, `text_edit/`, `clipboard.rs`, `hiding.rs`, `view_mode.rs`, `roblox/`, `library.rs`). Details: [`docs/bridge.md`](docs/bridge.md) |
| `studio-plugin/` | Roblox Studio import plugin (`StudCraftImport.server.luau`) and the shop example |
| `icon-library/` | StudCraft's built-in icons (`catalog.json` + one file per icon), shipped beside the app; built by `apps/studcraft/tools/icon-library.mjs` |
| `skills/`, `rules/`, `studcraft.toml` | Example skill and rule, GUI skills `gui-from-reference`, `gui-position-and-size`, rules `gui-style-rules`, `gui-sizing-rules`; settings (no file = plain FigCraft) |
| `apps/studcraft/` | Its own Cargo workspace (FigCraft's ci never builds it): `src-tauri/` (window, engine commands, control channel, agents and `studcraft-app.exe mcp`, Send to Studio, Gallery and Style, fonts, `prefs.json`), `ui/` (React + shadcn; `src/bridge.ts` the only door to the engine; `src/app/` the shell; features in `src/features/*`, listed once in `src/features/registry.ts`), `npm run installer` (first `npm run licenses`: `tools/licenses.mjs` writes `licenses/THIRD-PARTY-LICENSES.txt`, shipped in the install's `licenses` folder), `tools/look.mjs` (screenshots, clicks and the accessibility tree of the running app). Details: [`docs/bridge.md`](docs/bridge.md) |
| `docs/studcraft-details.md` | Export rules, skills lookup, Roblox limits (sections on the egui look are history) |

The Tauri app must call `studcraft_core::init()` and `studcraft_skills::init()` at startup
(FigCraft's own app no longer does).

## Feature map
Interface folders are under `apps/studcraft/ui/src/features/`; registration is the name in
`registry.ts`. Engine calls go through `src/bridge.ts` (`tick` inputs are sent by `src/app/loop.ts`;
`run` is an engine command id). Tests: bridge = `crates/studcraft-bridge/tests/it/`, app = `apps/studcraft/src-tauri/src/`.
| Feature | Folder | Registration | Engine commands it uses | Tests |
|---|---|---|---|---|
| Home | `home` | `home` | `recent_cards`, `file_thumbnail` (the file's own `thumbnail.png`, cached), `file_rename`, `file_duplicate`, `file_show`, `open_template` (app `home.rs`; templates hidden on Home until there are real ones), `file.openRecent` (`remove`), settings `pinned`, `gallery`, `thumbnail`, `agents_status`, `reveal` | app `prefs.rs`, `library.rs` |
| Canvas | `canvas` | `canvas` | `tick` (`pointer`, `key`, `mods`, `pan`, `zoom`, `fit`, `resize`, `labels`); bridge `overlay.rs` | bridge `canvas.rs`, `interactions.rs`, `previews.rs` |
| Gallery | `gallery` | `gallery` | `gallery`, `thumbnail` (`src/app/cards.ts`), `reveal`; bridge `library.rs` | bridge `studcraft.rs`; app `library.rs` |
| Style | `style` | `style` | `styles`, `style_description`, `style_save`; bridge `library.rs` | bridge `studcraft.rs`; app `library.rs` |
| Account (Google sign-in) | `account` | Settings → Account, sign-in screen, tour step | `auth_status`, `auth_sign_in`, `auth_cancel`, `auth_set_news`, `auth_sign_out`, `auth_delete_account`; service address and key from `.env.local` at build time (`build.rs`); SQL `docs/supabase-setup.sql` | app `auth.rs` |
| Connections | `connections` | `connections` | `agents_status`, `agents_set`, `agent_apps`, `agent_setup`, `agent_remove`, `agent_test` (Claude desktop app and Cursor by their JSON settings file; Claude Code, incl. the Claude app's built-in copy, and Codex by their own `mcp add`; settings backed up first), `agents_test`, `open_folder`, `skill_set_enabled`, `studcraft.skills.*`; logos `components/brand-logo.tsx` (Iconify `logos`, CC0) | app `agents.rs` (`TEST_AGENT` not counted), `connect.rs`, `control.rs`; `studcraft-skills` (`with_field`) |
| File | `file` | `file` | `open_path`, `open_bytes`, `open_dialog`, `import_dialog`, `save`, `save_as_dialog`, `quit`, `doc.list` (`src/app/files.ts`); `.studcraft` files (`studcraft_core::format`) | bridge `shell.rs`, `branding.rs`; app `prefs.rs` |
| View and Edit | `view-mode` | `viewMode` | `tick` (`view`); bridge `view_mode.rs` | bridge `studcraft.rs` |
| Send to Studio | `send-to-studio` | `sendToStudio` | `roblox_report`, `studio_save`, `studio_copy_luau`, `studio_plugin`, `studio_install_plugin` | bridge `studcraft.rs`; app `studio.rs`; `studcraft-export` |
| Layers | `layers` | `layers` | `layer_rows`, `layer_click`, `layer_open`, `layer_key`, `layer_drop`, `object.*`, `select.set`; bridge `layers.rs` | bridge `shell.rs` |
| Design panel | `design-panel` | `designPanel` | `design`, `field`, `design_act`, `export_dialog`, ~40 `run` ids (`node.set`, `effect.*`, `text.*`); bridge `design/` | bridge `design*.rs` |
| Roblox | `roblox` | `roblox` | `roblox_report` (per device and screen size), `studcraft.roblox.preview`, `tick` (`device`), `select.set`; bridge `roblox/` (only the file's devices: `project_devices`), `hiding.rs`; `ProjectDevices.tsx`: `studcraft.project.devices` | bridge `studcraft.rs`; `studcraft-core`, `studcraft-export` |
| Toolbar | `toolbar` | `toolbar` | `actions`, `run_action`, `tick` (`tool`, `mode`), `tool.place`, `vector.edit.*`; bridge `toolbar.rs`, `actions.rs`, `keys.rs` | bridge `toolbar.rs`, `keys.rs`, `previews.rs` |
| Right-click menu | `context-menu` | `contextMenu` | `context_menu`, `context_menu_run`, `context_menu_select`; bridge `context_menu/`, `clipboard.rs` | bridge `context_menu.rs`; app `clipboard.rs` |
| Text editing | `text-edit` | `textEdit` | `tick` (`text`, `preedit`, `commit`, `key`); bridge `text_edit/` | bridge `text_edit.rs`, `design_text.rs` |
| Settings | `settings` | `settings` | `settings_get`, `settings_set` (one file: `studcraft-core` `user.rs`, `src/app/settings.ts`), `pick_folder`, `storage`, `clear_cache`, `ping`, `open_folder` (`licenses`); answers `dialog.about` (`?s=about`); sections from other features via `settingsSection`; licences in `licenses.ts` | `studcraft-core` `tests/it/user.rs`; `npm run licenses` fails on a package without a licence text |
| Icon packs | `icon-packs` | `iconPacks` | `icon_packs`, `icon_import`, `icon_rename`, `icon_delete`, `icon_search` (app `icons.rs`, packs in `studcraft-core` `icons.rs`, the built-in library in `icon_library.rs` and `icon-library/`, rebuilt with `node apps/studcraft/tools/icon-library.mjs <packs folder>`), `studcraft.project.iconPacks`, `.iconSource` (`IconSource.tsx`, also in the project's settings dialog), `studcraft.icons.place`; a Settings section (`settingsSection`); the first-GUI icon question (`root`: `IconChoiceDialog`, engine request `studcraft.iconChoice`) | `studcraft-core` `tests/it/icons.rs`, `icon_library.rs`; engine `studcraft.rs`; app `icons.rs`; `node --test apps/studcraft/tools/icon-library.test.mjs` |
| Onboarding | `onboarding` | `onboarding` | settings `onboardingDone`, `tipsSeen`; tour's first project: `file.new`, `file.rename`, `studcraft.project.gameType`, `.devices`, `studcraft.roblox.frame`; `agent_apps`, `agent_setup`, `agents_set`, `agents_test`; Help in the top bar (Replay the tour, Show tips again) | engine `studcraft.rs` (game type) |
| Speed meter | `measure` | `measureRuns` | `open_path`, `node.set`, `edit.undo` (scripted runs, off unless the app is started for them) | none |

## Commands added (`crates/engine/src/studcraft.rs`)
| Id | Params | Returns |
|---|---|---|
| `studcraft.view.fitOpened` | `{}` (sent by the canvas, `Input::Fit`, when a file opens or a page is switched) | `{zoom}`: content fitted up to 100%, clear of the canvas bars (`FIT_MARGINS`) |
| `studcraft.skills.list` / `.get` / `.reload` | `{kind?, applies_to?, include_disabled?}` / `{name, kind?, reference?}` / `{}` | items + warnings / entry with `text` / `{loaded, warnings}` |
| `studcraft.export.roblox` | `{id?, format?: luau\|json\|both, assets?, gui?}` | `{gui, objects, code?, json?, warnings}` |
| `studcraft.roblox.devices` / `.check` / `.frame` | `{}` / `{id?, devices?, sizes?}` / `{device, x?, y?, parent?, name?}` | devices, their sizes + limits / per device: the design's findings and each size's, each with a fix / `{id, sizing}` (undoable) |
| `studcraft.roblox.preview` | `{id?, size, scale?, marks?}` | `{size, name, width, height, png}`: the screen at one size, problems outlined |
| `studcraft.settings.get` / `.hide` / `.reload` | `{ids?}` / `{id, hidden?}` / `{}` | hidden list |
| `studcraft.agent.instructions` | `{}` | `{text, skills, rules, devices}`: the build, check, export loop, the skills and rules that apply to `gui` (the sizing skill and rule copied in full), and the devices the open file designs for |
| `studcraft.project.devices` | `{devices?: [pc\|phone\|console]}` | `{devices: [{id, name}]}`: the file's devices (kept in it, undoable; at least one); tabs, checks and agents follow |
| `studcraft.project.gameType` | `{gameType?}` | `{gameType}`: the kind of game the file is for (kept in it); agents are told |
| `studcraft.project.iconPacks` | `{pack?, on?}` | `{source, packs: [{id, name, count, on, builtIn}]}`: the built-in library (`builtin`, its switch sets the source) and the file's packs (on unless turned off; kept in the file, undoable) |
| `studcraft.project.iconSource` | `{source?: mine\|builtin\|both}` | `{source, chosen, ask?}`: where the file's icons come from (kept in it, undoable; both until chosen) |
| `studcraft.icons.search` | `{query, limit?}` | `{icons: [{id, name}], more, source, askUser?}`: a short list from the project's icon source, best first |
| `studcraft.icons.list` / `.get` / `.place` | `{query?, pack?, limit?}` / `{id}` or `{pack, name}` / `{id}` or `{pack, name}`, `x?, y?, parent?, width?, height?` | names of the icons of the packs that are on / the file (`svg`, base64 `data`) / `file.import` of it |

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
| `README.md`, `CLAUDE.md`, `AGENTS.md` | StudCraft header and FigCraft credit; "read STUDCRAFT.md first"; FigCraft's `AGENTS.md` moved to `docs/figcraft-agent-guide.md` |
| `crates/doc/src/lib.rs` | `Document.studcraft` (StudCraft's project settings by key, left out of files without any) |
| `crates/format/src/compact/encode.rs`, `decode.rs` | the `studcraft` map written and read with the document |
| `crates/format/src/app_format.rs` (new), `lib.rs`, `version_store.rs`, `thumbnail.rs` | an app registers its own extension and header (`studcraft.json`), written into every saved archive; the thumbnail reader knows the extension. Nothing registered (FigCraft's own app): unchanged |
| `crates/engine/src/cmd/file/load.rs`, `save.rs` | `ext()` reads the app's extension as the native file; Save as without an extension and downloads use it; a file opened from `.figcraft` is saved as `<name>.studcraft` beside it (Save as is asked when that name is taken) |
| `crates/mcp/src/headless.rs` | an agent's command keeps StudCraft's own UI requests (`studcraft.*`, one of each kind) for the window, e.g. the first-GUI icon question; FigCraft's other requests are still dropped |
| `crates/mcp/src/server.rs`, `studcraft.rs` | `Server::file_extension`: a named server's tool texts say `.studcraft` for `.figcraft` |

`crates/ui-egui`, `apps/figcraft`, `apps/figcraft-cli`, `apps/figcraft-web`, `assets/` and
`ATTRIBUTION.md` are identical to the frozen base.

## Current step
**UI fixes pack** (branch `ui-fixes`, from `app-experience-a`; neither merged): standing rules, light
theme and size tokens, StudCraft-only About, canvas fit on open, real agent setup (Claude desktop
app included) are done. Google sign-in (Part 6) is built (`features/account`, app `auth.rs`) and
tested up to the service; it switches on once `apps/studcraft/.env.local` has the Supabase address
and publishable key. Waiting on the owner: the Supabase and Google setup (steps in
`docs/plan-google-sign-in.md`) and a Central Icons licence key (icons go through
`ui/src/components/icons.ts`).

## Progress log (last 10; full log in [`docs/progress-archive.md`](docs/progress-archive.md))
- 2026-12-04: step 5: Design panel (`design/`, `features/design-panel`); 39 bridge tests; field fixes (`useDraft`).
- 2026-12-04: step 6: right-click menu and clipboard; 11 bridge tests; tall menus now fit.
- 2026-12-04: step 7: text editing on the canvas, Typography on a range; 11 bridge tests.
- 2026-12-04: step 8: Roblox mode, devices, View/Edit, Send to Studio, agents, Gallery, Style, Home.
- 2026-12-04: step 9: Windows installer (`npm run installer`), `docs/beta-checklist.md`; plan v2 done.
- 2026-12-04: token cut: short `CLAUDE.md`, FigCraft's guide to `docs/`, Feature map, `docs/how-to-change.md`.
- 2026-12-04: app experience Part A: `.studcraft` files with a header, StudCraft wording for engine text, About page with open-source licenses, Import dialog.
- 2026-12-05: UI fixes: standing rules; no simulated pages; icons in one module, colour brand logos; light theme and sizes from tokens; About StudCraft only; fit on open (`studcraft.view.fitOpened`); real agent setup and tests.
- 2026-12-05: Google sign-in built (Supabase, PKCE loopback, Credential Manager, Settings → Account); off until `.env.local` has the keys.
- 2026-12-05: GUI sizing (branch `gui-sizing`): owner's sizing skill and rules in; sizing files always given to agents; export follows each top-level layer's constraints, limits and aspect lock; real checks on 7 screen sizes with plain-words fixes on the canvas; screen preview per size. Then: exported text never shrinks under 14 px (checked to fit its box), and layers that run into each other or out of their parent fail.
- 2026-12-05: speed: one agent read (`studcraft.agent.instructions` holds every GUI skill and rule), short checks, no problem labels on the canvas, zoom and pan move the picture at once with half-resolution drafts while zooming.
