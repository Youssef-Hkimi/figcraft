# StudCraft details (moved out of STUDCRAFT.md to keep it short)

## Roblox export (phase 2)
The root frame becomes a ScreenGui with a Frame that fills it (since 2026-12-05, GUI sizing). Each
top-level layer is placed by its constraints: Scale follows the screen (anchored to the side it sits
nearest, by thirds); left, right, centre and left-and-right keep pixels (Offset). Deeper layers are
Scale relative to their parent. Min/max size: UISizeConstraint `SizeLimit` (a limited deeper
layer is anchored at its centre); constrain proportions: UIAspectRatioConstraint `AspectRatio`
(FitWithinMaxSize). `studcraft_core::roblox::layout` places layers the same way for the checks
(test `the_check_places_top_level_layers_exactly_where_the_export_puts_them`). Names ending in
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

## GUI sizing checks (2026-12-05)
Budgets in one place, the top of `crates/studcraft-core/src/roblox.rs` (`PANEL_MAX_SHARE` 90%/78%,
`PANEL_MAX_SIZE`, `PANEL_MIN_SHARE`, `MIN_TAP` 44, `MIN_TEXT` 12/14/18, `TEXT_FLOOR` 14,
`TV_MARGIN` 5%, `TOP_BAR`).
`SIZES`: PC 1920x1080, 1366x768, 2560x1080; phone 844x390, 667x375, tablet 1024x768 (Phone tab);
TV 1920x1080. Per size (`check`): panel size, tap size, text size, text that no longer fits its
box (`TextFit`), safe area / top bar / TV margin, touch-control corners, siblings apart in the
design that run into each other (`Overlap`) and layers inside their parent in the design that
stick out of it (`Spill`, not for the screen frame's own edges). Text: exported with `TextScaled`,
`MaxTextSize` = design size and `MinTextSize` = `TEXT_FLOOR` (or the design size when smaller);
the check measures each text with StudCraft's fonts (one line per paragraph, `TextContent`) and
takes the largest size that fits its box, wrapping where it has words to wrap (`text_shown`). Per design (`check_design`): top-level Offset, panels without a
maximum, square layers without an aspect lock (a locked ancestor counts). A panel: a top-level
layer with children covering at least 25% of the screen frame both ways (a screen-sized wrapper's
children count as top level). `studcraft.roblox.preview` draws each top-level layer (and deeper
ones with their own limits) at its laid-out box; text grows with its piece there (Roblox caps it
at the design size). The check's default answer is short (`check::short`: each problem once, at most 30); `detail: true` gives every size. Problems aren't drawn on the canvas (the Design panel lists them). Skills: `gui-position-and-size` and `gui-sizing-rules` are required
(`studcraft_skills::library::REQUIRED`): always on, copied in full into
`studcraft.agent.instructions`.

## Roblox mode (phase 4)
Devices, insets and limits: `crates/studcraft-core/src/roblox.rs` (one place). The check places the
design exactly as the export does, then judges sizes as the player sees them. Design panel: a
"Roblox" section for the screen the selection is in; Frame tool: "Roblox devices". Hiding ids and
hooks: `docs/hiding.md`. Plan: `docs/plan-phase-4.md`. Screenshots: `docs/images/phase-4/`.

## Sections and the agent connection (phase 5)
- Start screen sidebar, "StudCraft" group: Home, Gallery, Style, Connections (Roblox mode only;
  opens on Home with no file). Logic `crates/studcraft-sections`, drawing
  `crates/studcraft-ui/src/sections`, glue `crates/ui-egui/src/studcraft.rs`. Each section draws
  from its command's JSON, cached per document version (Connections re-reads every 2 s).
- Own agents switch: Connections > "Let AI agents use StudCraft" (`studcraft.connections.agents`)
  writes `%APPDATA%\StudCraft\connections.json` (`$STUDCRAFT_STATE_DIR` overrides). The window
  polls it each second and serves FigCraft's agents channel while on; `figcraft-cli mcp` (no
  flags) then sends calls to the window. A window started with `--control` never serves agents.
- MCP: `studcraft://skills`, `studcraft://skill/{name}`, `studcraft://rule/{name}`
  (`crates/mcp/src/studcraft.rs`), answered through the backend (window or headless).
- Not built (the UI says so): Home's activity timeline; Style's locked style, shape controls and
  versions; a live link to Studio (screens go by file or the Luau script).
