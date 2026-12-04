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
| `crates/studcraft-core` | L2 | `REGISTRY` (feature list, empty in phase 1), `studcraft.toml` loading (`Settings`, `hidden`), `search_roots` |
| `crates/studcraft-skills` | L2 | Loads `skills/*/SKILL.md` and `rules/*.md` (frontmatter only; text on request); logic of the `studcraft.skills.*` commands |
| `crates/studcraft-ui` | L6 | The look: `tokens.rs` (THE theme-token file: shadcn neutral `Palette` light/dark, selection blue, radii, sizes), `blocks/` (Button, Card, Badge, Tabs, Switch, Dialog, Toast, Input, Select), `brand.rs` (visible name, wordmark), `about.rs` (FigCraft credit) |
| `crates/studcraft-export` | L2 | FigCraft frame → Roblox instance tree (`tree.rs`, `convert.rs`), printed as a Luau build script (`luau.rs`) or plugin JSON (`json.rs`); logic of `studcraft.export.roblox` |

Roblox export: the root frame becomes a ScreenGui with a centred Frame (fits 92%x90% of the screen,
keeps its aspect, never past design size); children are Scale relative to their parent; names
ending in `Button`/`Tab` become TextButtons; auto layout → UIListLayout + UIPadding; text with a drop
shadow → holder Frame with `Shadow` + `Text`; effects, vectors and masks are reported as warnings.
Studio side: `studio-plugin/` (README there) builds the JSON in StarterGui; agents can run `code`
with the Roblox Studio MCP `execute_luau` instead. Example: `studio-plugin/examples/shop/`.

Skills and rules (no code change to add one): `skills/<name>/SKILL.md` (+ optional
`references/*.md`), `rules/<name>.md`. Frontmatter: `name` (= folder/file name), `description`,
`kind` (skill|rule), `version` required; `applies_to` (list), `enabled` (default true), `example`
(default false) optional. A broken file logs a warning and is skipped. Changes are picked up by
`studcraft.skills.reload` (no file watcher yet). Root folder: `$STUDCRAFT_SKILLS_ROOT`, else the
first of the current directory and the exe's folder and its parents that has `skills/` or `rules/`.
Settings file: `$STUDCRAFT_TOML`, else the first `studcraft.toml` found the same way.

Look and brand (phase 3): `theme::Tokens` gets `sc: Palette` and its values from
`studcraft_ui::tokens` via `crates/ui-egui/src/studcraft.rs`; panels keep using `Tokens`. New UI
uses the blocks, colours only from `Palette::get(ctx)`. Visible "FigCraft" in translated text
becomes "StudCraft Beta" (`brand::visible` in `tr`); ids, data folders and `.figcraft` keep their
names. Icon: `assets/app-icon/studcraft.svg` (placeholder); PNG/ICO rendered with resvg 0.48.1
(`D:/Rust/tools/bin/resvg.exe`). Before/after screenshots: `docs/images/phase-3/`.

## Commands added
| Id | Params | Returns |
|---|---|---|
| `studcraft.skills.list` | `{kind?, applies_to?, include_disabled?}` | `{root, items: [frontmatter + file], warnings}` |
| `studcraft.skills.get` | `{name, kind?, reference?}` | the entry with `text` and `references`, or one reference's `text` |
| `studcraft.skills.reload` | `{}` | `{loaded, warnings}` |
| `studcraft.export.roblox` | `{id?, format?: luau\|json\|both, assets?: {imageHash: assetId}, gui?}` | `{gui, objects, code?, json?, warnings}` |

Try it headless: `cargo run -p figcraft-cli -- commands` lists them (see `docs/mcp.md` to call one).

## STUDCRAFT hooks in FigCraft files
| File | Hook |
|---|---|
| `Cargo.toml` | `[workspace.dependencies]`: `studcraft-core`, `-skills`, `-export`, `-ui` paths |
| `xtask/src/layers.rs` | `STUDCRAFT` layer table + one `layer.extend` line; `same_layer_ok` skills → core, ui-egui → studcraft-ui |
| `crates/ui-egui/Cargo.toml`, `src/lib.rs` | depends on `studcraft-ui`; `mod studcraft;` |
| `crates/ui-egui/src/studcraft.rs` | new file: the look and brand adapter (StudCraft-owned) |
| `crates/ui-egui/src/theme.rs` | `Tokens.sc`; `light()`/`dark()` wrapped in `restyle`; `BRAND`/`ACCENT`/`ACCENT_ON` from tokens; palette `install`; `visuals` hook; wordmark; icon |
| `crates/ui-egui/src/i18n.rs` | `tr` and `trn` pass text through `brand::visible` |
| `crates/ui-egui/src/channel.rs` | `name()` is the visible name (window title, About) |
| `crates/ui-egui/src/dialogs.rs` | About body, tab strip, dialog frame |
| `crates/ui-egui/src/app/frame.rs` | toast frame and text colour |
| `crates/ui-egui/src/menus/tree.rs` | menu border and separator colour follow the theme |
| `crates/ui-egui/locales/*.toml`, `src/live_join_tests.rs` | dropped FigCraft's 3 old About strings; test expects the rebranded text |
| `apps/figcraft/build.rs`, `src/build_channel.rs`, `src/services.rs` | exe product/company name and icon, window icon |
| `README.md`, `ATTRIBUTION.md` | StudCraft header and FigCraft credit; icon and screenshot rows |
| `crates/engine/Cargo.toml` | depends on `studcraft-skills`, `studcraft-export` |
| `crates/engine/src/lib.rs` | `mod studcraft;` |
| `crates/engine/src/cmd.rs` | `list.extend(crate::studcraft::specs());` in the registry |
| `crates/engine/src/studcraft.rs` | new file: the command adapter (StudCraft-owned) |
| `apps/figcraft/Cargo.toml` | depends on `studcraft-core`, `studcraft-skills` |
| `apps/figcraft/src/main.rs` | `studcraft_core::init(); studcraft_skills::init();` after the logger |
| `crates/text/build.rs` | Windows test fix: `web_catalog_packs_fonts…` compares paths as written (`{:?}`) |
| `CLAUDE.md`, `AGENTS.md` | "StudCraft" section at the top: read this file first |

## Current phase
Phase 3 (rebrand and reskin) done: see `docs/plan-phase-3.md`. Do not start phase 4 without the owner.

## Progress log
- 2026-12-04: forked at the frozen base; Rust and MSVC installed on D:; phase 1 plan; core and
  skills crates, three `studcraft.skills.*` commands, example skill and rule, startup hooks.
- 2026-12-04: phase 1 gate: release build opens unchanged; `studcraft.skills.list` returns the
  example skill and rule in the running app; `cargo xtask ci` passes (7648 tests) after pinning
  craft-fonts and one Windows test fix. Run ci with `CARGO_BUILD_JOBS=6` here: 16 jobs ran out of
  memory (Windows error 1450). nextest is not installed (ci falls back to `cargo test`).
- 2026-12-04: phase 2: `studcraft-export` crate and `studcraft.export.roblox` (Luau + JSON),
  `studio-plugin/` (Import GUI, GUI classes only), shop example designed through `figcraft-cli run`.
  Built in Studio: 184 objects, 0 skipped; fits PC, Xbox, iPhone 17 Pro and Galaxy A16 landscape.
  Lesson: Roblox `TextScaled` text needs `TextWrapped` on, or it renders tiny when built off-screen.
  Phone close button is 34-38 px (house rule wants 44): a design-side fix, not the exporter's.
  `cargo xtask ci` passes (7660 tests).
- 2026-12-04: phase 3: `studcraft-ui` (tokens, 9 blocks, brand, About), shadcn neutral look in light
  and dark, "StudCraft Beta" name, placeholder icon, About credits FigCraft, README credit. Checked in
  the release build over the control channel: title, drawing, menus, panels, About, export (9
  objects). Shots: `docs/images/phase-3/`. Guessed decisions in `docs/decisions.md`.
