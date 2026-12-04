# STUDCRAFT.md: read this first

StudCraft Beta is a Windows desktop app for Roblox creators: a fork of FigCraft (pure Rust, egui,
MIT OR Apache-2.0) turned into a Roblox-first GUI studio that AI agents drive over MCP. FigCraft's
engine stays; StudCraft adds Roblox mode, Roblox export plus a Studio plugin, and its own sections.
The owner has almost no coding experience: plain words, and never claim something works unless it
was built and run.

Project context outside this repo: `D:\StudCraft\vault` (brief: `Briefs/Beta brief.md`).

## Base and remotes
- Frozen base: FigCraft `main` at `28824a8886cd1ab0ba1250138dacd1d36d47d02a` (2026-12-04).
  Never pull or merge `upstream` without asking the owner.
- `origin`: https://github.com/Youssef-Hkimi/figcraft (the owner's fork). `upstream`:
  https://github.com/storytold/figcraft. Local clone: `D:\StudCraft\studcraft-beta`.
- Fonts: `../craft-fonts` (storytold/craft-fonts, embedded at build time via `.cargo/config.toml`),
  pinned to `37827adc` (branch `studcraft-frozen`), the commit FigCraft's CI uses. After changing
  it, `cargo clean -p figcraft-text`.
- Windows toolchain: Rust stable (1.100.1 at setup; FigCraft needs >= 1.95, no pinned toolchain),
  `RUSTUP_HOME=D:\Rust\rustup`, `CARGO_HOME=D:\Rust\cargo`, MSVC Build Tools 2022 in `D:\BuildTools`.

## Rules (from the brief; details there)
1. StudCraft code lives in its own crates `crates/studcraft-*`. Create a crate only when its phase
   needs it (phase 1: core, skills; later: export, ui).
2. FigCraft files get only one-call hooks marked `// STUDCRAFT: <why>` (or `# STUDCRAFT:` in
   TOML), each listed below.
3. One feature = one module + one line in `studcraft_core::REGISTRY`.
4. Behaviour is a command: ids `studcraft.*`, registered through `crates/engine/src/studcraft.rs`.
5. Settings, not code: `studcraft.toml` hides features. Hide, never delete FigCraft code.
6. Design values in one theme-token file, `crates/studcraft-ui/src/tokens.rs`; no hard-coded
   colours in panels.
7. FigCraft rules hold: `cargo xtask layers`, no `unwrap`/`expect`/`panic` outside tests, tests
   for new code (one integration binary per crate: `tests/it/main.rs`).
8. Decisions: one dated line each in `docs/decisions.md`.
- Never rebrand inside FigCraft code before phase 3. No Mac/Linux work. Keep `LICENSE-MIT`,
  `LICENSE-APACHE`, `NOTICE`.

## Working cheaply
- Never read the codebase wide (~480k lines): grep for the symbol, read line ranges.
- `cargo check -p <crate>`, `cargo test -p <crate>`, `cargo clippy -p <crate> --all-targets`;
  full `cargo xtask ci` only before a checkpoint commit. Long logs: first error only.
- Same problem after three attempts: stop, explain, propose a smaller step.
- Plan once per phase in `docs/plan-phase-N.md`; every task ends with build, tests, commit.

## FigCraft map (summary of its AGENTS.md and docs/architecture.md)
- Layers (checked by `cargo xtask layers`, `xtask/src/layers.rs`): geom, color (L0); doc (L1);
  layout, text, pathops, collab, plugin (L2); render, format (L3); svg, pdf, vectordrawable (L4);
  engine (L5); ui-egui, mcp, agent, collab-net (L6); then `apps/`. Nothing below L6 uses egui.
- Commands: `crates/engine/src/cmd.rs` (registry, `spec!(id, label, params, history, run)`),
  areas in `crates/engine/src/cmd/*`. ~700 ids; UI, menus, CLI, control channel, MCP and plugins
  all dispatch the same ids. Commands never open dialogs; they request UI.
- Menu catalog: `crates/engine/src/catalog.rs` (`cargo xtask parity`); keymap `keymap.rs`.
- Theme: `crates/ui-egui/src/theme.rs` (`theme::Tokens`); icons drawn in code `icons.rs`.
- MCP server: `crates/mcp/src` (`server.rs`, `tools.rs`, `headless.rs`); docs `docs/mcp.md`.
  Headless: `figcraft-cli mcp --automation-read-root DIR --automation-write-root DIR`.
- In-app agent: `crates/agent`. Control channel: `cargo run -p figcraft -- --control <port>`.
- Code generation (Dev Mode): `crates/engine/src/dev/codegen.rs`, `dev/codegen/`,
  `dev/component_codegen.rs`.
- App entry: `apps/figcraft/src/main.rs`; CLI `apps/figcraft-cli`; web `apps/figcraft-web`.
- Docs: `docs/architecture.md`, `docs/gaps.md`, `docs/control-protocol.md`, `docs/releasing.md`.
- Lints deny `unwrap`/`expect`/`panic`; `unsafe` is forbidden; `figcraft_engine::guard` turns a
  panicking command into an error.

## StudCraft crates
| Crate | Layer | What |
|---|---|---|
| `crates/studcraft-core` | L2 | `REGISTRY` (feature list, empty so far), `studcraft.toml` (`Settings`, runtime `is_shown`/`set_hidden`/`reload`), `search_roots`; `roblox.rs`: devices, insets, limits, `check` |
| `crates/studcraft-skills` | L2 | Loads `skills/*/SKILL.md` and `rules/*.md` (frontmatter only; text on request); logic of the `studcraft.skills.*` commands |
| `crates/studcraft-ui` | L6 | The look: `tokens.rs` (THE theme-token file: shadcn neutral `Palette`, selection blue, radii, sizes), `blocks/` (9 shadcn blocks), `brand.rs`, `about.rs` (FigCraft credit), `roblox.rs` (device preview, finding row) |
| `crates/studcraft-export` | L2 | FigCraft frame → Roblox instance tree (`tree.rs`, `convert.rs`) → Luau (`luau.rs`) or plugin JSON (`json.rs`); `check.rs`: frame → check items, `studcraft.roblox.check` |
| `crates/studcraft-sections` | L2 | Start-screen sections (phase 5): `home`, `gallery`, `style`, `connections` return their commands' JSON; `connections` holds the own agents switch (`%APPDATA%\StudCraft\connections.json`) |

Details moved to `docs/studcraft-details.md`: Roblox export rules (phase 2), skills and rules
files and lookup (phase 1), look and brand (phase 3), Roblox mode (phase 4). Hiding: `docs/hiding.md`.

## Commands added
| Id | Params | Returns |
|---|---|---|
| `studcraft.skills.list` | `{kind?, applies_to?, include_disabled?}` | `{root, items: [frontmatter + file], warnings}` |
| `studcraft.skills.get` | `{name, kind?, reference?}` | the entry with `text` and `references`, or one reference's `text` |
| `studcraft.skills.reload` | `{}` | `{loaded, warnings}` |
| `studcraft.export.roblox` | `{id?, format?: luau\|json\|both, assets?: {imageHash: assetId}, gui?}` | `{gui, objects, code?, json?, warnings}` |
| `studcraft.roblox.devices` | `{}` | `{devices, limits}` |
| `studcraft.roblox.check` | `{id?, devices?: [pc\|phone\|console]}` | `{frame, design, passed, devices: [{…, findings}], export}` |
| `studcraft.roblox.frame` | `{device, x?, y?, parent?, name?}` | `{id}` (a device-sized frame; undoable) |
| `studcraft.settings.get` / `.hide` / `.reload` | `{ids?}` / `{id, hidden?}` / `{}` | `{file, hidden, shown?}` / `{hidden}` / `{file, hidden}` |
| `studcraft.{home,gallery,style,connections}.open` | `{}` | `{section}` (shows it; Roblox mode, not hidden) |
| `studcraft.home.summary` / `.instructions` | `{}` | file, counts, skills, agents / `{text}` for an agent |
| `studcraft.gallery.list` / `.show` | `{kind?, query?, check?}` / `{id}` | `{items, counts}` / `{id, page}` (selects, zooms) |
| `studcraft.style.get` / `.describe` | `{}` | colour, text, effect styles, most used colours / `{text}` |
| `studcraft.connections.get` / `.agents` / `.installPlugin` | `{}` / `{on}` / `{}` | setup lines, link, plugin / `{allowed}` / `{installed}` |

MCP resources (phase 5): `studcraft://skills`, `studcraft://skill/{name}`, `studcraft://rule/{name}`.

Try it headless: `cargo run -p figcraft-cli -- commands` lists them (see `docs/mcp.md` to call one).

## STUDCRAFT hooks in FigCraft files
| File | Hook |
|---|---|
| `Cargo.toml` | `[workspace.dependencies]`: `studcraft-core`, `-skills`, `-export`, `-ui`, `-sections` paths |
| `xtask/src/layers.rs` | `STUDCRAFT` layer table + one `layer.extend` line; `same_layer_ok` skills → core, export → core, sections → core, skills, export; ui-egui → studcraft-ui |
| `crates/ui-egui/Cargo.toml`, `src/lib.rs` | depends on `studcraft-ui`, `-core`, `-export`, `-sections`; `mod studcraft;` |
| `crates/ui-egui/src/studcraft.rs` | new file: look and brand adapter; Roblox section, device presets, `shown`; phase 5 sections glue (StudCraft-owned) |
| `crates/ui-egui/src/home.rs`, `lib.rs`, `app/commands.rs`, `app/control.rs` | sections: sidebar rows and main area; `UiState.studcraft`; `studcraft.*` UI requests; `studcraftSection` in `ui.inspect` |
| `crates/mcp/src/studcraft.rs`, `lib.rs`, `resources.rs`, `server.rs` | skills and rules as resources; a line in the instructions |
| `apps/figcraft/src/agents.rs`, `apps/figcraft-cli/src/live.rs` (+ both `Cargo.toml`) | the own agents switch lets agents in, beside the launcher's |
| `crates/ui-egui/src/panels/right.rs` | Roblox section line in `design`; Prototype tab filter and fallback; Share button behind `collab` |
| `crates/ui-egui/src/panels/frame_presets.rs`, `right/effects.rs`, `right/paints.rs`, `home.rs`, `menus.rs`, `menus/palette.rs`, `toolbar.rs` | Roblox devices first; effect types, blend mode, New board, menu items/submenus, palette rows, Prototype mode skip hidden ids (`docs/hiding.md`) |
| `crates/ui-egui/src/theme.rs` | `Tokens.sc`; `light()`/`dark()` wrapped in `restyle`; `BRAND`/`ACCENT`/`ACCENT_ON` from tokens; palette `install`; `visuals` hook; wordmark; icon |
| `crates/ui-egui/src/i18n.rs` | `tr` and `trn` pass text through `brand::visible` |
| `crates/ui-egui/src/channel.rs` | `name()` is the visible name (window title, About) |
| `crates/ui-egui/src/dialogs.rs` | About body, tab strip, dialog frame |
| `crates/ui-egui/src/app/frame.rs` | toast frame and text colour |
| `crates/ui-egui/src/menus/tree.rs` | menu border and separator colour follow the theme |
| `crates/ui-egui/locales/*.toml`, `src/live_join_tests.rs` | dropped FigCraft's 3 old About strings; test expects the rebranded text; `en.toml` 4 Roblox-mode strings |
| `apps/figcraft/build.rs`, `src/build_channel.rs`, `src/services.rs` | exe product/company name and icon, window icon |
| `README.md`, `ATTRIBUTION.md` | StudCraft header and FigCraft credit; icon and screenshot rows |
| `crates/engine/Cargo.toml` | depends on `studcraft-core`, `-skills`, `-export`, `-sections` |
| `crates/engine/src/lib.rs` | `mod studcraft;` |
| `crates/engine/src/cmd.rs` | `list.extend(crate::studcraft::specs());` in the registry |
| `crates/engine/src/studcraft.rs` | new file: the command adapter (StudCraft-owned) |
| `apps/figcraft/Cargo.toml` | depends on `studcraft-core`, `studcraft-skills` |
| `apps/figcraft/src/main.rs` | `studcraft_core::init(); studcraft_skills::init();` after the logger |
| `crates/text/build.rs` | Windows test fix: `web_catalog_packs_fonts…` compares paths as written (`{:?}`) |
| `CLAUDE.md`, `AGENTS.md` | "StudCraft" section at the top: read this file first |

## Current phase
Phase 5 (sections, own agent connection) done: see `docs/plan-phase-5.md`. Do not start phase 6
without the owner.

## Progress log
- 2026-12-04: phase 1: forked; Rust and MSVC on D:; core and skills crates, `studcraft.skills.*`,
  example skill and rule. ci passes after pinning craft-fonts and one Windows test fix. Run ci with
  `CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0` (16 jobs: Windows error 1450; incremental filled D:).
- 2026-12-04: phase 2: `studcraft-export` (Luau + JSON), `studio-plugin/`, shop example: 184 objects
  in Studio on PC, Xbox and two phones. Lesson: `TextScaled` needs `TextWrapped`.
- 2026-12-04: phase 3: `studcraft-ui` look, "StudCraft Beta" brand, About credit. Shots `docs/images/phase-3/`.
- 2026-12-04: phase 4: Roblox mode (devices, limits, checks, Design panel section), hiding via
  `studcraft.toml`; no file = plain FigCraft (its UI tests rely on it). Shots `docs/images/phase-4/`.
