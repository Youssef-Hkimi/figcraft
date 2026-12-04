# Step 3 plan: canvas interactions

Goal: on the Canvas page, selecting, hovering, moving, resizing, rotating, snapping, smart guides
and the size label behave and look as in FigCraft's app, side by side. Plan:
`vault/Briefs/Build plan v2.md`. Reference behaviour: FigCraft's app and
`crates/ui-egui/src/canvas/{overlays,outline,measure_overlay,input,autopan,cursors}.rs`.

## What already works (step 1 and 2)
- Pointer events go to the engine's own tools (`Session::pointer`), so select, move, resize,
  rotate, marquee and snapping already run on FigCraft's code. The bridge sends a simple overlay:
  one selection box, 4 or 2 handles, the size label, a hover box, marquee, guide lines (no labels),
  the cursor and frame name labels.

## What is missing (found by reading FigCraft's canvas code)
- Outlines follow the shape (ellipses, stars, rounded rectangles), one per selected layer, with a
  box around a multi-selection; hover only with the Move or Scale tool and the "highlight on
  hover" preference, and not while measuring.
- Handles: none on a layer locked by a locked parent (`locked_in`), while measuring, in Dev Mode,
  on a connector; 8×8 white squares.
- Size label: only with the "show dimensions" preference, not while measuring; "· 2x" while
  scaling.
- Smart guides: dashed lines, point markers, distance labels in red pills placed so they never
  overlap each other or the size label; the measured box (Alt).
- Constraint lines of a selected child in a frame; shape handles (corner radius, star ratio,
  ellipse arc) and their readouts; the Scale tool's pivot; the rotation origin.
- Drop indicators while moving into frames or auto layout (target box, insert line, grid cell).
- Clicking a frame's name label selects and drags the frame: the engine needs the drawn label
  boxes (`session.tool.labels`), which only the interface can measure.
- Input: a modifier pressed or let go during a drag or hover counts at once (Shift constrains,
  Alt measures) without moving the mouse; a drag held at the canvas edge pans (autopan).
- Cursors: the rotate and crosshair cursors are drawn by FigCraft, not system cursors.

## Where the logic goes
- What to draw and when (every rule above): ported from `ui-egui` into the bridge
  (`crates/studcraft-bridge/src/overlay.rs`), returned as plain shapes in screen pixels: outlines
  as SVG path data, boxes as 4 corners, circles, lines with dashes, pills with text and colour.
- Only drawing that needs the browser's text sizes stays in the interface: label placement
  (`place_labels`, ported as is) and pill widths. Recorded in `decisions.md`.
- Autopan in the bridge's tick (the engine's `autopan_velocity` and `view.autopan`).

## Tasks (each: build and its check; one commit for the step)
1. **Bridge overlay parity** (`overlay.rs`, ported from `overlays.rs`, `outline.rs`).
   Shape outlines, per-layer selection outlines and the multi-select box, the hover rule,
   `locked_in` and the other handle rules, guides with label/dashed/point, measured box, drop
   target/insert line/grid cell, constraint lines, shape and arc handles with readouts, Scale pivot,
   rotation origin, "show dimensions" and the scale suffix.
   *Done:* `cargo test -p studcraft-bridge`: an ellipse's outline is a curve, a rectangle's a box;
   two selected layers give two outlines and a box; a child of a locked frame has no handles;
   the hover outline is gone while hovering a selected layer; an Alt-hover over another layer gives
   a measured box and labelled guides and no handles.
2. **Bridge input parity.** A `labels` input (the drawn label boxes, screen pixels) sets
   `session.tool.labels`; a `mods` input re-sends the last pointer (hover or move) with the new
   keys; autopan on each tick while a drag is held near the edge.
   *Done:* tests: a press on a frame's label selects the frame; Shift pressed mid-drag snaps the
   move to one axis without a new pointer move; a drag held past the right edge pans the view right
   and the layer keeps up with the pointer.
3. **Interface drawing** (`features/canvas`). Draw the new overlay with shadcn and canvas tokens:
   outlines from paths, 8×8 handles, dashed lines, markers, circles, pills; guide and readout
   labels placed by a port of `place_labels` clear of the size label; send label boxes back;
   modifier keys send `mods`; a held drag keeps ticking (autopan); drawn rotate and crosshair
   cursors (an SVG cursor following the pointer); a triple click counts as a double.
   *Done:* `npm run build` passes; in the app the overlay shows each case of task 1.
4. **Side by side with FigCraft.** Same file (`examples/shop.figcraft`), same gestures in both
   apps: hover, click select, Shift-click add, marquee, move with snapping guides and distance
   labels, Shift-move on one axis, resize a corner, Shift resize, Alt resize from the centre,
   rotate, Alt measure, select a frame by its label, a rounded rectangle and an ellipse outline.
   *Done:* screenshots of both for each, in the notes folder; differences fixed or listed.
5. **Docs and gate.** `STUDCRAFT.md` (current step, log, where things live), `decisions.md`,
   vault `Status.md`; commit and push; report to Yosef and wait.

## Not in step 3
Toolbar and tools other than Move (step 4); context menu (step 6); text editing (step 7); vector
edit, pen, crop, gradients and image handles, auto layout padding and gap handles, the smart
selection spacing handles, rulers and ruler guides, prototype connections, comments, Dev Mode
overlays (later steps). They keep working in the engine; the interface just doesn't draw them yet.
