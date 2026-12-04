# Step 5 plan: the design panel, section by section

Goal: the panel right of the canvas shows and edits what FigCraft's Design panel does, section by
section, in the same order with the same rows and the same behaviour, drawn in StudCraft's shadcn
style. Plan: `vault/Briefs/Build plan v2.md`. Reference: FigCraft's app and
`crates/ui-egui/src/panels/right.rs` (`design`, `header`, `position`, `page_section`), `right/`
(`paints`, `stroke`, `effects`), `layout_panel.rs`, `typography.rs` (+ `typography/`),
`selection_colors.rs`, `export_panel.rs`, `scale_panel.rs`, `section_panel.rs`, `vector_panel.rs`,
`widgets.rs` (fields, scrubbing, `field_math.rs`).

## How it is built
- **The bridge decides, the interface draws.** `crates/studcraft-bridge/src/design/` ports what each
  FigCraft section reads from the selection (common values, "Mixed", which rows show, what is
  greyed and why) into one `Design` model the interface asks for when the selection or document
  changes. Edits go back as engine commands (`node.set` and the rest FigCraft's panel runs).
- **Fields as FigCraft's:** typed maths (`10+5`, `+10`, `*2`: relative to each layer's own value on
  a mixed selection), arrow keys step (Shift: 10), dragging the label scrubs live and lands as one
  undo step (`begin_interaction` / `commit_interaction`). Ported into the bridge (`field.rs`), so a
  field in the interface only sends the text or the scrub.
- **One component per section** in `ui/src/features/design-panel/sections/`, sharing a few field
  widgets (number field with lead label or icon, colour swatch + hex + opacity, dropdown, icon
  toggle group, section header with + and − buttons).

## Sections (in FigCraft's order), each a task with its done check
Every task: the bridge's part with tests (values, mixed, what shows), the section in the panel,
and a side-by-side screenshot with FigCraft on the same selection.
1. **Frame and fields**: the panel shell (Design tab, zoom menu), the `Design` model, the field
   maths and scrubbing. *Done:* bridge tests for maths and one-undo scrubs.
2. **Header**: the selection's type (or Mixed), frame/group switch, orientation and frame
   presets, component, mask and boolean quick actions.
3. **Position**: alignment (and distribute/tidy for 3+), X, Y, absolute position, rotation with
   rotate and flip, constraints in a frame. Vector edit: the points' fields instead.
4. **Layout**: width and height (Hug/Fill/Fixed), min/max, auto layout (direction, alignment,
   gap, padding, wrap, grid tracks), clip content.
5. **Shape**: an ellipse's arc (start, sweep, ratio), polygon/star points and ratio.
6. **Appearance**: opacity, blend mode, corner radius (and per corner), visibility.
7. **Typography** (text layers): font, weight, size, line height, letter spacing, alignment,
   decoration, case, resizing.
8. **Fill**: paints list (add, remove, reorder, hide), solid colour + hex + opacity, gradients and
   images as FigCraft's picker shows them.
9. **Stroke**: paints, weight, position (inside/center/outside), per side, dashes, caps, joins.
10. **Effects**: shadows, blurs, with their settings.
11. **Selection colours**: the colours used under the selection, editable in place.
12. **Layout grids** (frames).
13. **Export**: settings rows (scale, format), preview, Export button.
14. **Nothing selected**: the page section (background, local variables/styles, page export).

## Not in this step
- Prototype and Inspect tabs, comments, variables and styles editors, component properties
  beyond what FigCraft's Design panel shows inline (they come with the features that need them).

## Result (2026-12-04)
- All 14 sections built, plus the Scale tool's section, vector points and the Frame tool's
  presets. Built in parallel, one module per section (`design/<section>.rs`,
  `sections/<Section>.tsx`, `design-model/<section>.ts`, `tests/it/design_<group>.rs`).
- Checked side by side with FigCraft on the same selections: rectangle (with stroke and effect),
  frame, auto layout frame added with +, ellipse (arc), mixed selection, text, nothing selected,
  the colour picker, the font picker, vector points, the Scale tool, Effects, Selection colours,
  Layout grid and Export added with +. Rows, order, Mixed and greyed rows match; icons are
  lucide's closest.
- By hand in the running app: typed maths (`100*2`), Shift+Up, Escape, leaving a field, a label
  scrub and picking a font each land as one undo step; the panel's model comes back in 1-2 ms.
- Bugs found and fixed: a typed value was committed twice (Enter, then the blur that follows),
  leaving an empty undo step, and Escape committed what was typed instead of dropping it, in all
  seven text fields (shared `useDraft` now); a Points field called a React hook after an early
  return.
- Left greyed or out (with the reason in the panel): variables (binding, choosing, page modes),
  editing styles and library styles, the eyedropper, font downloads, component property editors,
  image fills on text ranges, Prototype. Small known gaps: the colour picker's AA/AAA choice isn't
  saved; FigCraft's "apply variable" hover buttons on fields aren't drawn.
