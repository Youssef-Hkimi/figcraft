# StudCraft details (moved out of STUDCRAFT.md to keep it short)

## Roblox export (phase 2)
The root frame becomes a ScreenGui with a centred Frame (fits 92%x90% of the screen, keeps its
aspect, never past design size); children are Scale relative to their parent; names ending in
`Button`/`Tab` become TextButtons; auto layout → UIListLayout + UIPadding; text with a drop shadow →
holder Frame with `Shadow` + `Text`; effects, vectors and masks are reported as warnings. Studio
side: `studio-plugin/` (README there) builds the JSON in StarterGui; agents can run `code` with the
Roblox Studio MCP `execute_luau` instead. Example: `studio-plugin/examples/shop/`.

## Skills and rules (phase 1)
No code change to add one: `skills/<name>/SKILL.md` (+ optional `references/*.md`),
`rules/<name>.md`. Frontmatter: `name` (= folder/file name), `description`, `kind` (skill|rule),
`version` required; `applies_to` (list), `enabled` (default true), `example` (default false)
optional. A broken file logs a warning and is skipped. Changes are picked up by
`studcraft.skills.reload` (no file watcher yet). Root folder: `$STUDCRAFT_SKILLS_ROOT`, else the
first of the current directory and the exe's folder and its parents that has `skills/` or `rules/`.
Settings file: `$STUDCRAFT_TOML`, else the first `studcraft.toml` found the same way.

## Look and brand (phase 3)
`theme::Tokens` gets `sc: Palette` and its values from `studcraft_ui::tokens` via
`crates/ui-egui/src/studcraft.rs`; panels keep using `Tokens`. New UI uses the blocks, colours only
from `Palette::get(ctx)`. Visible "FigCraft" in translated text becomes "StudCraft Beta"
(`brand::visible` in `tr`); ids, data folders and `.figcraft` keep their names. Icon:
`assets/app-icon/studcraft.svg` (placeholder); PNG/ICO rendered with resvg 0.48.1
(`D:/Rust/tools/bin/resvg.exe`). Before/after screenshots: `docs/images/phase-3/`.

## Roblox mode (phase 4)
Devices, insets and limits: `crates/studcraft-core/src/roblox.rs` (one place). The check places the
design exactly as the export does, then judges sizes as the player sees them. Design panel: a
"Roblox" section for the screen the selection is in; Frame tool: "Roblox devices". Hiding ids and
hooks: `docs/hiding.md`. Plan: `docs/plan-phase-4.md`. Screenshots: `docs/images/phase-4/`.
