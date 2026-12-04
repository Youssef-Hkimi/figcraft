# Plan: app experience pack

Prompt (both parts): `C:\Users\noste\Downloads\studcraft-app-experience-prompt.md`.
Branch `app-experience-a`, made from `token-cut` (not merged into `main` yet).

## Part A: StudCraft everywhere users can see

How: the engine keeps its internal names (crates, folders, `apps/figcraft`, `figcraft://` ids).
What a person sees changes in three places only:
- **The file format** is registered once by StudCraft (`.studcraft`, a header inside); the engine
  gets a few small `// STUDCRAFT:` lines so it treats that extension as its own file.
- **Engine text** that reaches the screen (error messages, menu and palette labels, refusal
  reasons) passes through one wording function, `studcraft_core::brand::text`, in the bridge.
- **StudCraft's own text** (Tauri side and interface) is edited directly.

| # | Task | Done when |
|---|---|---|
| A1 | `crates/studcraft-core`: `format.rs` (extension `studcraft`, label "StudCraft file", header member `studcraft.json` = `{"format":"studcraft","version":1}`) and `brand.rs` (FigCraft wording → StudCraft wording). | `cargo test -p studcraft-core` passes with new tests for both. |
| A2 | Engine (marked, listed in `STUDCRAFT.md`): `figcraft-format` lets an app register its file format (extension + header written into every saved archive); `cmd/file/load.rs` `ext()` reads the app's extension as the native one; Save as without an extension, downloads and the thumbnail kind use it; saving a file opened from `.figcraft` writes `<name>.studcraft` beside it (Save as asks if that name is taken). FigCraft's own app registers nothing, so it is unchanged. | `cargo test -p figcraft-format` and the engine's file tests pass. |
| A3 | Bridge: register the format in `Bridge::new`; Save as suggests `<name>.studcraft`; engine errors and labels go through `brand::text`; "Import from file…" asks the interface for an Import dialog (it failed before); Recent files name design files without an extension, an old file saved as `.studcraft` listed once (`recent_files`). | New bridge tests: a new file saves as `.studcraft` with the header and opens again; an old `.figcraft` opens and its next save is `.studcraft`; no label or error says FigCraft. |
| A4 | App (Tauri): Open, Save as and Import dialogs say "StudCraft file" (`.studcraft`; old files open from Recent files or "All files"); example `shop.studcraft`, example names without FigCraft; version text; installer copyright and example; MCP listings say `.studcraft`. | `cargo test` in `apps/studcraft/src-tauri`, `cargo test -p figcraft-mcp studcraft`. |
| A5 | Interface: `features/about` (About page at the sidebar's foot: version, **Open-source licenses** with each project and its licence, a button to open the shipped licence files); it also answers the engine's "About" request. Built as one `AboutSection` so Settings (B1) can move it. Import dialog wired in `features/file`. | `npm run typecheck`, `npm run lint` (only the known toolbar error), screenshot. |
| A6 | Agent docs: `STUDCRAFT.md`, `CLAUDE.md`, `skills/`, `rules/`, `docs/decisions.md` (format and version) say StudCraft and `.studcraft`; FigCraft only where an agent needs it to find engine code. | Read through; search shows FigCraft only in engine pointers. |
| A7 | Check: list every change; search "FigCraft"/"figcraft" in user-visible text again; build, run the tests above, run the app and take screenshots (`tools/look.mjs`); commit "StudCraft branding and .studcraft format". | Result shown to the owner; stop and wait. |

**Status:** A1-A7 built and checked on 2026-12-04 (commit "StudCraft branding and .studcraft format");
waiting for the owner's review. Screenshots: the session notes folder, `app-experience-a-screenshots`.

Not changed on purpose: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` (kept, shipped in the install's
`licenses` folder); FigCraft's README part and `apps/figcraft`; internal ids such as `figcraft://`
links, plugin ids and crate names (people never see them).

## Part B: app experience pack (one task at a time, each committed on its own)

Full text and quality bar: the owner's prompt (Part B). Done check for every task: built, tests
for new Rust, `tsc` and lint on the new files, screenshots of each screen compared with the task's
description and fixed, then committed.

| # | Task | Plan | Done check |
|---|---|---|---|
| B1 | Settings | `studcraft-core` `user.rs` (one `settings.json` in the app's settings folder, saved on every change); app `settings.rs` (Windows start-up through the Run key, agents' folder, folder picker, storage, Clear cache in its own `cache` folder); `features/settings` replaces `features/about` (left menu, sections, `settingsSection` slot for other features) | a change survives a restart; every section screenshotted |
| B2 | Project devices | the file keeps its devices (document `plugin_data`, saved with it); a hidden device loses its tab and checks; `studcraft.agent.instructions` and the MCP instructions name the devices that are on | tests for the bridge and instructions; tabs screenshotted with one device off |
| B3 | Icon packs | packs in the app's settings folder (folder, zip, SVG/PNG files), names, preview grid, count, rename, delete, on/off per project; MCP lists active packs (names; files on request) | import, search and the MCP list tested |
| B4 | Onboarding | Welcome, Highlights, Connect your agent, First project, first-time tips; skippable; Help → Replay the tour; a spot for Google sign-in | each step screenshotted |
| B5 | Home | recent files as a grid of engine thumbnails (cached), pins, search, rename/duplicate/show in folder/remove, New file (blank or starter), empty state | screenshots with files and empty |
| B6 | Connections | big agent cards with logos (Iconify), status, Set up and Test; top status; Manual setup expander with copy; tidy settings box; skills and rules rows | screenshots |
