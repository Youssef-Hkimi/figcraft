# Step 6 plan: the right-click menu

Goal: a right-click on the canvas or on a layer row (or Shift+F10 / the Menu key) opens the same
menu FigCraft's does, with the same items in the same order, the same items added or swapped for
what is selected, the same shortcuts, and the same "Select layer" list; drawn in StudCraft's shadcn
style. Plan: `vault/Briefs/Build plan v2.md`. Reference: FigCraft's app and
`crates/ui-egui/src/menus.rs` (`popups`, `invoke`), `menus/select_layer.rs`, `menus/clipboard.rs`,
`canvas/input.rs` (`open_context_menu`), `a11y.rs` (`context_menu`), `panels/layers.rs` (row
right-click), `chat.rs` (`context_menu`).

## How it is built
- **The bridge decides, the interface draws.** `crates/studcraft-bridge/src/context_menu/` ports
  what the menu shows: the right-click's pick (the layer under the pointer, Ctrl for the nested
  one, locked layers too, a frame's name label as the frame), the items for a selection or for
  the empty canvas, the items FigCraft adds or swaps (sections, convert, combine as variants,
  crop and vectorize for images, Go to main component for instances, Remove guide), the
  "Select layer" list, and each item's shortcut. Running an item goes back to the bridge.
- **Greyed exactly like FigCraft:** an item FigCraft can't run is greyed. An item StudCraft can't
  do yet is greyed too, with the reason as its tooltip (the agent chat, crop mode on the canvas,
  hiding the interface, rulers, the pixel grid).
- **The system clipboard as FigCraft uses it** (`clipboard.rs`, ported from `menus/clipboard.rs`):
  Copy also puts the text or SVG on the system clipboard, Paste takes what another app copied
  (an image, SVG, text) when it is newer than our own copy, Paste here pastes at the pointer,
  Copy as CSS / SVG / PNG and Copy link fill the system clipboard. The same code serves Ctrl+C,
  Ctrl+X, Ctrl+V, Ctrl+Shift+V and the Actions palette. The app gives the bridge the system
  clipboard (`arboard`, as FigCraft's app); tests use one in memory.
- **The interface:** `ui/src/features/context-menu/` (the menu, opened from the canvas, a layer
  row or the keyboard), drawn with the shadcn dropdown menu at the pointer. The browser's own
  right-click menu no longer shows, except in text fields.

## Tasks, each with its done check
1. **Model and opening** (bridge): items, order, insertions, shortcuts, greyed with reasons, the
   right-click pick. *Done:* tests: a right-click on a locked layer picks it and Lock/Unlock
   unlocks it; an instance gets Go to main component instead of Create component; frames get
   Convert to section; nothing selected gives the canvas items.
2. **Select layer** (bridge): every layer under the point, nested ones deeper, locked marked,
   the selected checked; only with two or more. *Done:* tests for one and two layers.
3. **Clipboard** (bridge + app): Copy mirror, Paste from another app, Paste here, Paste to replace,
   Copy as CSS / SVG / PNG, Copy link. *Done:* tests: Copy link gives the layer's link, Paste here
   lands at the point, text from another app pastes as a text layer.
4. **Menu** (interface): canvas, layer rows, Shift+F10 and the Menu key; closes on a pick, Escape
   or a click outside. *Done:* side by side with FigCraft on a rectangle, a frame, an instance,
   two overlapping layers (Select layer), nothing selected, and a layer row.

## Not in this step
- The main menu (FigCraft's top-left menu); the Actions palette already reaches its commands.
- Crop mode, rulers, the pixel grid, hiding the interface and the agent chat: greyed with the
  reason until their own work.

## Result (2026-12-04)
- Built in the bridge (`context_menu/` with `select_layer.rs`, and `clipboard.rs`, FigCraft's
  `menus/clipboard.rs` behaviour) and the interface (`features/context-menu`); the app's clipboard
  is the system's (arboard). 11 new bridge tests.
- Checked side by side with FigCraft: two overlapping layers (Select layer, the nested one further
  in, the selected one checked), a rectangle, an instance (Go to main component works), a frame
  (Convert to section), an image (Crop image greyed, Vectorize), nothing selected, a layer row
  (selects only that row), Shift+F10 on the canvas and from the layers list. Items, order and
  shortcuts match.
- With the real Windows clipboard: Copy link, Copy as SVG, and text copied in another app pasted
  as a text layer.
- Bug found and fixed: a tall menu scrolled and was cut off at the window's bottom; it now moves up
  to fit, as FigCraft's does.
- Greyed with the reason (not in StudCraft yet): Crop image, Show/Hide UI, Rulers, Pixel grid, the
  agent items. The Fill section's crop button is greyed with the same reason.
- Not tried by hand: Copy as PNG into another app, pasting a picture from another app, pasting
  layers copied in FigCraft.
