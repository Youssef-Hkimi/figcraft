# Phase 3 plan: rebrand to StudCraft Beta and a shadcn-like look

Goal: the app opens as "StudCraft Beta" with a neutral shadcn-like look in light and dark; FigCraft
is credited in About and the README; drawing, menus, panels and the phase 2 export keep working.
Only what people see changes: data folders, the `.figcraft` format, crate names, command ids and
protocols stay. Source: `D:\StudCraft\vault\Briefs\Beta brief.md`, roadmap "shadcn look".

## Tasks (each ends with build, its tests and a check)
1. **`studcraft-ui` crate (L6).** `tokens.rs`: the shadcn neutral preset of the v4 prototype
   (`blockwright-v4/src/index.css`: background, foreground, card, primary, secondary, muted,
   accent, destructive, border, input, ring, radius 10 px) as `Palette::light()`/`dark()`, plus
   the selection blue. Registered at L6 in `STUDCRAFT` (`xtask/src/layers.rs`), and
   `figcraft-ui-egui → studcraft-ui` allowed in `same_layer_ok`.
   Done: `cargo test -p studcraft-ui` (contrast checks) and `cargo xtask layers` pass.
2. **Theme tokens.** `theme::Tokens` gains `sc: Palette`; FigCraft's token values are filled from
   it (`crates/ui-egui/src/studcraft.rs`, StudCraft-owned), egui's base style gets shadcn radius,
   borders and spacing. Brand green constants become the StudCraft blue. All hooks marked.
   Done: `cargo test -p figcraft-ui-egui` passes (tests may change expected brand values only).
3. **Blocks.** `studcraft-ui::blocks`: Button (default, secondary, outline, ghost, destructive),
   Card, Badge, Tabs, Switch, Dialog, Toast, Input, Select; colours only from `Palette`.
   Done: kittest tests click/toggle/select each interactive block.
4. **Rebrand.** Window title, About window and menu entry, wordmark, Windows file info say
   "StudCraft Beta" (visible strings pass through `studcraft_ui::brand`); About uses the blocks and
   credits FigCraft (name, link, MIT OR Apache-2.0); README credit; original placeholder icon
   `assets/app-icon/studcraft.svg` with PNGs and `.ico`, listed in `ATTRIBUTION.md`.
   Done: `cargo xtask assets` passes; no ArtCraft/FigCraft name or logo in StudCraft branding.
5. **Screenshots.** `ui.screenshot` over the control channel, before and after, light and dark,
   compared with the v4 prototype (port 5176). Kept in `docs/images/phase-3/`, registered.
6. **Gate.** `cargo xtask ci` (or explained exceptions); release build opens; draw, menus,
   panels and `studcraft.export.roblox` checked in the running app; `STUDCRAFT.md` updated
   (< ~150 lines); one commit pushed to `origin main`.

## Gate
- The app opens as "StudCraft Beta" with the new look in light and dark.
- Drawing, menus, panels and the phase 2 export still work.
- The About screen credits FigCraft.
- Tests pass, and `cargo xtask ci` passes or each exception is explained.
- `STUDCRAFT.md` updated, under ~150 lines. One commit pushed to `origin main`.

Do not start phase 4.
