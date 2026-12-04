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

## Part B: app experience pack (later, one task per session)

B1 Settings, B2 Project devices, B3 Icon packs, B4 Onboarding, B5 Home, B6 Connections. The full
text and quality bar are in the same prompt file (Part B). Each session: read `STUDCRAFT.md` and
this file, plan its task here, then build, screenshot, compare, fix, show the owner, commit.
B1 moves the About section (A5) into Settings → About.
