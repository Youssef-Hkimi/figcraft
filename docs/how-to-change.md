# How to change StudCraft

Read `STUDCRAFT.md` (its Feature map) and this file; then open only the folders named below.
Paths: the interface is `apps/studcraft/ui/src/`, the app's Rust side `apps/studcraft/src-tauri/src/`.

## Add a feature
1. Make a folder `features/<name>/` with an `index.ts` that exports one `Feature`
   (`src/app/feature.ts` lists what it can add: a page, a canvas panel or overlay, a top-bar
   button, a Design panel section, a sidebar block, or a root for dialogs and shortcuts).
2. Register it: one import and one name in `features/registry.ts`.
3. Talk to the engine only through `src/bridge.ts`:
   - an existing engine command: `run(id, params)` (ids: `crates/engine/src/cmd/*`);
   - something the bridge already offers: its method in `bridge.ts` (see the Feature map);
   - something new: a method in `bridge.ts` → a Tauri command in `src-tauri/src/` (listed in
     `main.rs`'s `generate_handler!`) → the logic in `crates/studcraft-bridge` or a new engine
     command in `crates/engine/src/studcraft.rs`, recorded in `docs/decisions.md`. Never rebuild
     engine behaviour in the interface.
4. Styling: shadcn components and theme tokens only (no hard-coded colours or sizes).
5. A test that guards its behaviour: a bridge test in `crates/studcraft-bridge/tests/it/` (new file,
   added to `main.rs`) or an app test beside the Rust code it uses.
6. Add its row to the Feature map in `STUDCRAFT.md` (one line).
7. Check: `cargo test -p studcraft-bridge` (if touched), `npm run typecheck` and `npm run lint` in
   `apps/studcraft/ui`; then run the app and look at it.

## Change a feature
1. Read only its Feature map row and its folder `features/<name>/`.
2. Follow the row to the bridge methods, bridge module and tests it names; read only those.
3. Change, run its tests and the interface checks, update the row if its commands or tests changed.

## Remove a feature
1. Delete its line (and import) in `features/registry.ts` and its folder `features/<name>/`.
2. Remove its row from the Feature map.
3. If nothing else uses its bridge methods, Tauri commands or bridge module (grep the names),
   remove them too, with their tests and the `generate_handler!` entries.
4. A FigCraft feature is hidden, not deleted: add its id to `hidden` in `studcraft.toml`
   (ids: `docs/hiding.md`).
5. Run the interface checks and the tests of anything removed in Rust.

## Add a skill or a rule (no code)
Skills and rules are Markdown that agents read through the engine.
- Skill: copy `skills/example-skill/` to `skills/<name>/` and edit `SKILL.md` (and `references/`).
- Rule: copy `rules/example-rule.md` to `rules/<name>.md`.
- In the frontmatter set `name`, `description`, `kind` (`skill` or `rule`), `applies_to` (e.g.
  `[gui]`), `version`, `enabled: true`, and remove `example: true`.
- Reload: the Connections page's reload button, or the engine command `studcraft.skills.reload`.
  The installer ships both folders, so no code change is needed.
