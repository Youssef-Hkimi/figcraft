# Step 2 plan: the app shell

Goal: prototype v4's layout (sidebar, top bar, pages) in `apps/studcraft/ui`, with the step 1
canvas inside the Canvas page. Open, save and the layers panel work through FigCraft's engine
commands. Plan: `vault/Briefs/Build plan v2.md`. Reference look: `blockwright-v4/` (frozen, read
only). Reference behaviour: FigCraft's app and `crates/ui-egui/src/panels/layers.rs`.

## What the engine already has (no new engine commands needed so far)
- Files: `file.new`, `file.open {path}`, `file.save` (asks for Save as through `dialog.saveAs`
  when the file has no path), `file.saveAs {path}`, `file.close {index, force?}` (asks through
  `dialog.unsaved`), `file.openRecent` (list, or open one), `doc.list`, `doc.switch`.
- Pages: `page.list`, `page.select`, `page.add`, `page.rename`.
- Layers: `select.set`, `object.rename`, `object.toggleVisible`, `object.toggleLock`,
  `layers.reparent`, `view.zoomSelection`.
- Not in the engine: which rows are open, the Shift-click range and its anchor, revealing the
  canvas selection, where a drop lands. In FigCraft these live in its egui layers panel, so they are
  ported to Rust in `studcraft-bridge` (not re-written in TypeScript); see `decisions.md`.

## Shape
- `src/app/`: the shell (sidebar, top bar, routes) and a small app store.
- `src/features/registry.ts`: the one list. Each feature is a folder with an `index.ts` that
  exports what it adds: a page (sidebar entry and route), a Canvas side panel, top-bar actions,
  app shortcuts. Removing a feature = deleting its folder and its line.
- Features: `home`, `canvas` (page frame + the step 1 canvas), `layers`, `file` (open, save, new,
  files list), `gallery`, `style`, `connections` (empty pages).
- Native Open and Save dialogs run in the Rust side (Tauri dialog plugin), so paths never pass
  through the interface; recent files persist in the app's own settings folder.

## Tasks (each: build and its check; one commit for the step)
1. **Bridge: file state and UI requests.** The tick reply carries the active file (name, unsaved,
   has a path, open file count) and the engine's UI requests (`dialog.saveAs`, `dialog.unsaved`)
   instead of dropping them. Tauri: `open_dialog`, `save_as_dialog`, `quit`; preferences
   (recent files) loaded at start and kept after file commands.
   *Done:* `cargo test -p studcraft-bridge`: Save on a new file asks for Save as; after Save as the
   file isn't unsaved and opens again with the same layers.
2. **Bridge: the layers panel, ported from FigCraft.** Rows (open tree or name filter, icon kind,
   dimmed and locked-above, component tint, top-level bold), click (plain, Shift range from the
   anchor, Ctrl toggle), open/close (Alt: everything inside), reveal the canvas selection, arrow
   keys, drop above/into/below (`layers.reparent`).
   *Done:* tests: a Shift range across frames keeps the frame and not its children; selecting on
   the canvas opens the rows above it; a drop keeps the dragged rows' order; the app builds.
3. **Shell from v4.** v4's shadcn components (sidebar, tooltip, sheet, skeleton, dialog,
   alert-dialog, dropdown-menu, card, empty, sonner, its button), router, the feature registry,
   sidebar (brand, file group with Home/Canvas/Gallery/Style, Files list, Connections), top bar.
   *Done:* `npm run build` and `npm run lint` pass; the app starts on Home.
4. **Pages.** Home (New, Open, recent and open files), Canvas frame (layers left, canvas centre,
   an empty design panel right for step 5), Gallery, Style, Connections as empty pages.
   *Done:* in the running app every sidebar entry shows its page; the canvas draws after going
   to another page and back.
5. **Open, save, new, switch, close.** Top-bar Save and unsaved dot; Ctrl+S, Ctrl+Shift+S, Ctrl+O,
   Ctrl+N; Save on a new file opens the Save dialog; closing a file or the window with unsaved
   changes asks Save / Don't save / Cancel.
   *Done:* in the running app: open the shop, change it, save, the file on disk changed and the dot
   went; a new file saves under a chosen name; it reopens from recent files.
6. **Layers panel.** Rows from task 2 with v4's look (shadcn tokens only): select, Shift/Ctrl,
   open/close, rename (double-click, Enter, Escape), eye and padlock, find, drag to reorder, pages
   (switch, add, rename).
   *Done:* in the running app each of these changes the canvas and the engine's state.
7. **Side-by-side check and gate.** Same file and same clicks in FigCraft's app
   (`--control`, `ui.screenshot`) and in StudCraft (WebView2 remote debugging, screenshot script
   `apps/studcraft/tools/look.mjs`): same rows, same selection after a Shift range, same picture.
   Update `STUDCRAFT.md`, `decisions.md`, commit, report.

## Step 2 gate
Checked in the release build (2026-12-04) with `apps/studcraft/tools/look.mjs` and FigCraft's
control channel; screenshots are in the report to the owner, not in the repository.
- [x] Sidebar, Home, Canvas, Gallery, Style, Connections look like prototype v4 (screenshots).
- [x] Open (dialog and recent files), Save, Save as, New work and survive a restart.
- [x] Unsaved changes are never lost without asking (closing a file, closing the window).
- [x] The layers panel matches FigCraft's for the same file and clicks (same rows, same selection
  after click, Shift and Ctrl, same find results).
- [x] The canvas still pans and zooms as in step 1.

Found and fixed while checking: a file opened from Home fitted the canvas's old size (now fitted
when the canvas shows); double-click to rename did nothing (the list held the pointer from the
press; now only once a drag starts).

Not in step 2: toolbar (step 4), design panel (5), right-click menus (6), Rename-many dialog,
page delete/duplicate/reorder (they come with the right-click menu), Gallery/Style/Connections
content (8).
