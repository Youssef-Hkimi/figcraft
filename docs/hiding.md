# Hiding features (`studcraft.toml`)

`hidden = [...]` lists ids; an entry hides the id and every id under it (`"proto"` hides
`proto.present`). Hidden means not shown in menus, the Actions palette or the panels below; the
commands still exist, so agents and shortcuts can run them. `hidden = []` shows all of FigCraft.
At runtime: `studcraft.settings.get`, `studcraft.settings.hide {id, hidden}`,
`studcraft.settings.reload` (reads the file again). Loading: `crates/studcraft-core/src/lib.rs`.

| Id | What goes | Where the hook is |
|---|---|---|
| any command id or prefix (`collab`, `file.newBoard`) | its main-menu item (a submenu with nothing left goes too) and Actions palette row | `menus.rs` `menu_level`, `menus/palette.rs` |
| `proto` | the Prototype tab of the right panel and the toolbar's Prototype mode | `panels/right.rs`, `toolbar.rs` |
| `collab` | the Share button (live sessions) | `panels/right.rs` |
| `file.newBoard` | Home's "New board" card | `home.rs` |
| `effect.<type>` (`layerBlur`, `backgroundBlur`, `glass`, `noise`, `texture`, `dropShadow`, `innerShadow`) | that type in an effect's type menu | `panels/right/effects.rs` |
| `layer.blend` | the Appearance section's blend-mode button and row | `panels/right/paints.rs` |
| `frame.figcraftPresets` | FigCraft's phone/desktop sizes in the Frame tool (Roblox devices stay) | `panels/frame_presets.rs` |
| `file.newFromTemplate`, `template` | the Actions palette's "New from template…" (FigCraft's sample designs): a fresh install starts empty | `menus/palette.rs`, the React palette |
| `roblox = true` (a switch, not an id) | turns Roblox mode's section and devices on; off without a settings file | `crates/studcraft-core/src/settings.rs` |
| `roblox.frames` | the Frame tool's Roblox devices | `crates/ui-egui/src/studcraft.rs` |
| `roblox.check` | the Design panel's Roblox section | `crates/ui-egui/src/studcraft.rs` |
| `studcraft.home`, `studcraft.gallery`, `studcraft.style`, `studcraft.connections` | that start-screen section's sidebar row, and its `studcraft.<section>.*` commands' menu and palette rows (the open command refuses) | `crates/ui-egui/src/studcraft.rs` (`studcraft_sections::shown`) |

Paths are under `crates/ui-egui/src/`. Every hook is a `// STUDCRAFT:` line calling
`crate::studcraft::shown(id)`.
