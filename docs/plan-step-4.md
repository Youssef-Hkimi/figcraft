# Step 4 plan: the toolbar, one tool per task

Goal: the floating toolbar at the bottom of the canvas works and looks as FigCraft's does, side by
side, and every tool on it does on the canvas what it does in FigCraft. Plan:
`vault/Briefs/Build plan v2.md`. Reference: FigCraft's app and `crates/ui-egui/src/toolbar.rs`,
`menus/palette.rs`, `canvas/overlays.rs` (`pen_overlay`, `crosshair_overlay`, `vector_overlay`,
`pick_outline`), `canvas/builder.rs`.

## What already works (steps 1 to 3)
- Pointer input goes to the engine's tools, so a tool chosen by its key (R, O, F, P…) already
  draws. Keys go through FigCraft's keymap in the bridge.
- The canvas draws the selection, guides and cursors from the bridge's overlay.

## What is missing
- No toolbar at all: no way to see or pick a tool with the mouse.
- Nothing shows the drawing in progress for some tools: the pen's path and handles, the pencil's
  line, the placement crosshair (Enter), a vector's points while editing (a double click on a
  shape enters it), the shape builder's regions, the path the text-on-path tool would pick.
- Keys bound to interface actions (Ctrl+K for Actions) do nothing and say nothing.

## Tasks (each with its done check)
1. **Toolbar model in the bridge** (`toolbar.rs`, ported from `toolbar.rs`): FigCraft's tool
   groups (and Draw mode's), the tool each group shows (the current one, else the last one picked
   from it), labels and shortcuts as FigCraft writes them, which pill shows (main, vector edit,
   shape builder, view only), the mode (Draw or Design). Choosing a tool remembers it in its group;
   Draw mode picks the pencil, Design leaves it. Sent with a tick only when it changed.
   *Done:* bridge tests: the group shows the remembered tool; Draw mode swaps the groups; vector
   edit and the shape builder switch the pill.
2. **The pill** (`ui/src/features/toolbar/`, one registration line): 48 high, 12 above the
   canvas's bottom edge, centred; 32×32 tool cells 8 apart, flyout carets, the Actions button, a
   divider, the mode switcher (Draw, Design; Prototype, Animation and Inspect shown greyed with
   "Not in StudCraft yet", as StudCraft has no such panels). Tooltips "Label  Shortcut". Each
   group's caret opens its list above the pill (check, icon, label, shortcut); Escape or a click
   elsewhere closes it. Enter on the chosen shape or frame tool places one.
   *Done:* side-by-side screenshot with FigCraft's pill matches in size, order and states.
3. **One tool per task**, each drawn on the canvas and compared with FigCraft: Move, Hand, Scale;
   Frame, Section, Slice; Rectangle, Line, Arrow, Ellipse, Polygon, Star; Pen, Pencil, Shape
   builder; Text, Text on a path; Comment. A tool StudCraft can't finish yet (text typing comes in
   step 7, comments have no panel) is greyed with the reason, never silently broken.
   *Done:* for each tool, a shape drawn in both apps on the same scene; screenshots match.
4. **Previews the tools need** (bridge `overlay.rs` sends them, the canvas draws them): pen path
   (anchors, handles, the segment to the pointer), pencil line in its colour and weight, the
   placement crosshair, vector edit points and handles, the shape builder's regions, the text on
   a path pick outline.
   *Done:* bridge tests (the pen's anchors show, points show in vector edit) and screenshots.
5. **Vector edit and shape builder pills**: the edit tools and Done (Esc); Merge, Remove, the hint
   and Done (Enter). *Done:* double click a shape: the edit pill shows; Done leaves.
6. **Actions palette** (ported from `menus/palette.rs`): the Actions button or Ctrl+K opens it
   above the pill, as wide; search over commands by menu with Recents first; Up, Down, Enter,
   Escape; only engine commands that need no parameters (FigCraft's assets and plugins tabs are not
   in StudCraft). *Done:* search "group", Enter groups the selection; it shows under Recents.
7. **Interface keys and requests**: a key bound to an interface action (Ctrl+K) reaches the
   interface; an engine request StudCraft can't answer yet shows a short note instead of nothing.
   *Done:* Ctrl+K opens Actions; a not-yet-built request shows the note.
8. **Bug hunt**: every tool and pill state tried in both apps; fixes with tests where the bridge
   changed. *Done:* list of what was tried in `docs/plan-step-4.md` (below), all passing.

## Not in this step
- FigCraft's help button (its items open windows StudCraft doesn't have yet).
- Board files' toolbar (StudCraft makes design files).
- The design panel (step 5), the right-click menu (step 6), text typing (step 7).

## Bug hunt results (side by side with FigCraft's app, same scene and view)
Tried in both apps: the shape flyout and drawing an ellipse (the group then shows Ellipse); the pen
(three points, Escape, Escape); a double click on a shape (edit pill, hover hatch); the shape
builder on two overlapping shapes (pill, hint, hatch); Actions by Ctrl+K and the button (search
"group", Enter, Recents, tabs); Draw mode and back; greyed tools and their notes.

Found and fixed:
- Canvas keys skipped FigCraft's key path: Escape deselected instead of ending a pen path and
  leaving vector editing; Enter, Delete in a pen path, the arrows (nudge, resize, rotate, pan, the
  placement crosshair), number keys (opacity) and vector edit keys did nothing; held keys repeated
  commands. Ported to `keys.rs` (5 tests).
- Actions lacked FigCraft's All / Assets / Plugins & widgets tabs and its row spacing; Assets now
  lists the file's components and styles (placing or applying them); Plugins says they aren't in
  StudCraft yet. Palette commands now run as FigCraft's menus run them (Open asks for the file).
- After New file the keyboard stayed on the sidebar button, so shortcuts did nothing until a click
  on the canvas; the canvas now takes the keyboard when a file opens.
- "Copy as png is not in StudCraft yet" now uses the menu's name ("Copy as PNG").

Left as is (FigCraft's own rule, the same code): right after the shape builder starts on a changed selection, the
hint reads "Select overlapping shapes" until the pointer moves.

