# StudCraft Beta: phase 2 plan (prove the Roblox export)

Goal: a go/no-go answer to "can a screen designed in FigCraft become real Roblox GUI objects?".
One shop screen is designed through FigCraft's command system, a new `studcraft-export` crate turns
it into Roblox GUI objects, a `studcraft.export.*` command exposes it, and a small Studio plugin
builds it in `StarterGui`. Checked in Studio at PC, phone and console sizes.

Format and transport (details and reasons in `docs/decisions.md`): the export is one neutral tree of
Roblox instances, written two ways: a self-contained **Luau build script** (agents run it through
the Roblox Studio MCP `execute_luau`, people paste it in the command bar) and **JSON** (the Studio
plugin's "Import file" button reads it). No network transport in phase 2.

| # | Task | Done check |
|---|---|---|
| 1 | This plan | File exists; gate below |
| 2 | `crates/studcraft-export` (L2): FigCraft frame → instance tree (ScreenGui, Frame, TextLabel, TextButton, ImageLabel, UICorner, UIStroke, UIGradient, UIPadding, UIListLayout, UITextSizeConstraint, UIAspectRatioConstraint, UISizeConstraint), Scale-based sizes, warnings for what Roblox can't draw; Luau and JSON writers | `cargo test -p studcraft-export`; clippy clean |
| 3 | Register it: `STUDCRAFT` table in `xtask/src/layers.rs`, workspace dependency, engine dependency | `cargo xtask layers` |
| 4 | `studcraft.export.roblox` command in `crates/engine/src/studcraft.rs` (`{id?, format?, assets?}` → `{gui, code, json, warnings}`) | `cargo test -p figcraft-engine studcraft`; `figcraft-cli commands --filter studcraft` lists it |
| 5 | Shop design: `studio-plugin/examples/shop/build_shop.py` writes a `figcraft-cli run` script (house style, owner's Naro icons) ending with the export step | `figcraft-cli run` saves `shop.figcraft`, renders a PNG and prints the export |
| 6 | Studio plugin `studio-plugin/StudCraftImport.server.luau`: toolbar button, picks an export JSON, builds it under `StarterGui` (replaces a GUI of the same name), one undo step | Builds the shop in Studio from the JSON |
| 7 | Check in Studio: build the shop with the generated Luau, screenshots at PC (1920x1080), phone (landscape) and console (1920x1080 TV) sizes | Screenshots in the notes folder; problems listed |
| 8 | Checkpoint: `STUDCRAFT.md`, `docs/decisions.md`, full `cargo xtask ci`, one commit pushed to `origin main` | ci result recorded; commit on the fork |

Gate: plan written; the shop exports and appears correctly in Studio (screenshots per device);
export crate tests pass; `cargo xtask ci` passes (or each exception explained); `STUDCRAFT.md`
updated (hooks, crates, commands, progress log, under ~150 lines); one commit pushed to
`origin main`. Phase 3 does not start here.
