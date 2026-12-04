# Phase 4 plan: Roblox mode

Source: `D:\StudCraft\vault\Briefs\Beta brief.md` ("4: Roblox mode (frames, limits, warnings); hide
non-Roblox features via `studcraft.toml`") and `Beta roadmap.md` (hide blur, glass, blend modes,
boards, prototyping, live sessions). UX reference: the frozen v4 prototype's device frames, safe
zones and checks panel (`blockwright-v4/src/preview/layout.ts`, `mock/checks.ts`), not copied.

## Gate
Release build opens and shows Roblox mode (checked over the control channel with `ui.screenshot`
and the accessibility tree); `cargo xtask ci` passes; tests cover the limits, warnings and hiding;
`STUDCRAFT.md` under ~150 lines with its log updated; guessed decisions marked; one commit pushed.

## Tasks (each: build, tests, done check)
1. **Devices and limits** in `studcraft-core::roblox`: PC 1920x1080, Phone 844x390 (landscape,
   points), Console 1920x1080 (TV); top bar, notch, home-indicator and TV-edge insets; touch
   controls; `MIN_TAP` 44, per-device minimum text, `MAX_TEXT` 100, `ROOT_FILL` shared with the
   exporter. Done: `place` keeps the root inside the GUI area on every device (test).
2. **Checks** (`roblox::check`): tap size (touch), text too small / too big, past the safe area,
   TV edge (console), under the phone's thumbstick or jump button. Sizes are what the player sees:
   design size times the export's scale on that device. A layer past the edge is reported once
   with its children. Done: `crates/studcraft-core/tests/it` (one test per rule).
3. **Frame → items** in `studcraft-export::check` (what the export keeps: no hidden layers, masks
   or vector shapes; buttons by the house naming), plus the exporter's own "can't convert"
   warnings. Done: export `tests/it` (items, JSON, bad devices refused).
4. **Commands** (engine adapter): `studcraft.roblox.devices`, `studcraft.roblox.check`,
   `studcraft.roblox.frame`, `studcraft.settings.get|hide|reload`. Done: engine unit test builds a
   device frame by command and the phone fails a 200x80 button that PC and console pass.
5. **Hiding**: `studcraft.toml` ships Roblox mode's list; settings live at runtime in core
   (`is_shown`, `set_hidden`, `reload`). Hooks: main menu items and emptied submenus, Actions
   palette, Prototype tab, Share button (live sessions), Home's New board, effect types, blend mode.
   Ids: `docs/hiding.md`. Done: core test that the shipped file hides the roadmap's list and keeps
   save, drop shadow and the Roblox export.
6. **UI**: Design panel "Roblox" section for the screen the selection is in (device tabs with
   problem counts, device preview with safe area, top bar, touch controls and coloured boxes,
   problem rows that select their layer, export warnings); Frame tool "Roblox devices" presets.
   Drawing in `studcraft-ui::roblox`, wiring in `crates/ui-egui/src/studcraft.rs`.
   Done: release build, control channel screenshots and accessibility tree.
7. **Checkpoint**: `cargo xtask ci`, docs, commit, push.

## Not in phase 4 (later)
- Tablet frame (the brief names PC, mobile, console only); portrait phones.
- Gamepad reach check (v4's "gamepad can reach every button"): needs a focus-path model.
- Canvas overlays on the design itself (the preview is in the panel); per-device editing.
- Limits from `studcraft.toml` (they are constants in `roblox.rs` for now).
- Translations of the check messages (English, like the rest of the beta's new text).
- Keyboard shortcuts of hidden features still run, and agents can still call hidden commands.
