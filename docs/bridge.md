# StudCraft's bridge and app, in detail

Moved from `STUDCRAFT.md`'s "Where things live" table on 2026-12-04. Read the part for the module
you are changing; the Feature map in `STUDCRAFT.md` says which feature uses which.

## `crates/studcraft-bridge` (L6)

- The bridge to the engine: `Bridge` opens a file (path or bytes), view (resize, pan, zoom), `render` → `Frame` (whole, or a shift + uncovered strips on a pan, or patches after an edit; straight-alpha sRGB RGBA), `pointer`, `key` (FigCraft's keymap), `overlay` (`overlay.rs`: FigCraft's canvas overlay rules ported: shape outlines, hover, transform box and handles, size label, constraint lines, shape and arc handles, drop indicators, smart guides and measuring, marquee, frame name labels), `modifiers` (a modifier key re-sends the pointer), `set_labels` (the drawn label boxes, for presses on labels), `autopan` (a drag held at the edge pans), `accent`, `layers`, `run`;
- `tick` = one screen refresh, packed (4-byte JSON length, JSON, pixels), with the active file (`file.rs`) and the engine's UI requests (`dialog.saveAs`, `dialog.unsaved`);
- `layers.rs`: FigCraft's layers panel rules ported (rows, open/closed, Shift range anchor, reveal, arrow keys, drop);
- `toolbar.rs`: FigCraft's floating toolbar model (groups, each group's last tool, Draw mode, the vector edit and shape builder pills, tools refused with a reason), sent with a tick only when it changed;
- `actions.rs`: FigCraft's Actions palette (recents, commands by menu, search, the Assets tab's components and styles; engine commands only);
- `keys.rs`: FigCraft's canvas keys (vector edit and shape builder keys first, Escape steps out before it deselects, Delete ends a pen path, Enter places a shape or edits the selection, arrows nudge, resize, rotate or pan, number keys set opacity, held keys don't repeat commands);
- `design/`: FigCraft's Design panel ported, one module per section (`Bridge::design` lays them out in FigCraft's order with Mixed as `None`;
- `field.rs`: FigCraft's number field maths, typed, stepped and scrubbed as one undo step;
- `<section>.<key>` fields and `design_act` actions per module; fonts through `figcraft-text`, layout through `figcraft-layout`, brushes through `figcraft-pathops`);
- `context_menu/`: FigCraft's right-click menu ported (the right-click's pick, the items for a selection or the canvas with the ones added or swapped for what is selected, Select layer, shortcuts, greyed items with StudCraft's reasons; from the canvas, a layer row or the keyboard);
- `text_edit/`: FigCraft's typing on the canvas ported (keys go to the engine's text editor with FigCraft's shortcuts live, copy and paste of characters keeping their formatting, an IME composition shown before it is committed;
- `Input` `text`, `preedit`, `commit`;
- `overlay.rs`: the caret, selected characters and composition underline as `Overlay.text`), and Typography acts on the selected characters;
- `clipboard.rs`: FigCraft's system clipboard use (Copy mirrors text or SVG, Paste takes another app's newer design layers, picture, SVG or text, Paste here, Paste to replace, Copy as CSS/SVG/PNG/text, Copy link) for the menu, keys and palette; the app gives it Windows' clipboard (`arboard`);
- `hiding.rs`: Roblox mode's hidden list (the palette, the right-click menu and the Design panel leave hidden features out; a hidden feature's key says it is turned off);
- `view_mode.rs`: View and Edit (the engine's read-only gate;
- `for_agent` lifts it while an agent's request runs);
- `roblox/`: the device tabs and their marks on the canvas (`Input::Device`, `devices` and `marks` in a tick), the Roblox section's report and Send to Studio's export;
- `library.rs`: the Gallery's cards and pictures, the Style page's styles and variables and their Markdown description

## `apps/studcraft/`

A Cargo workspace of its own (FigCraft's ci never builds it): `src-tauri/` (window, engine commands, `control.rs`: FigCraft's control channel, one listener; `agents.rs`: the agents switch, port, token file and agent folder, and `studcraft-app.exe mcp` (FigCraft's MCP server on stdio, talking to the open window); `connect.rs`: Set up for Claude Code and Codex, Test it; `studio.rs`: Send to Studio's Save and Copy, the plugin install; `library.rs`: Gallery and Style commands; `fonts.rs`: installed fonts), `prefs.rs`: StudCraft's own `prefs.json` (recent files), native Open/Save dialogs in `main.rs`), `ui/` (React + shadcn; `src/bridge.ts` is the only door to the engine; `src/app/` the shell: store, sidebar, top bar, file actions; features in `src/features/*`, listed once in `src/features/registry.ts`), `src-tauri/tauri.installer.conf.json` and `npm run installer` (the Windows setup file, `docs/beta-checklist.md`), `tools/look.mjs` (screenshots, clicks, gestures in parts and the accessibility tree of the running app over WebView2 remote debugging), `examples/shop.studcraft`

## How FigCraft's canvas works

How FigCraft's canvas works: `figcraft_render` draws a `View` into a CPU `Pixmap`; `Retained`
  redraws only what changed (`ui-egui/src/canvas/render_worker.rs`, `Pixels::Whole`/`Patches`).
  Zoom and pan live in the engine (`ds.view`, `screen_to_page`). Mouse → `PointerEvent` (page and
  screen coordinates, modifiers, zoom) → `session.pointer` (`canvas.rs`, `canvas/input.rs`).
  Overlay (`canvas/tools.rs` `Overlay`) and handles are plain data the interface draws on top.
