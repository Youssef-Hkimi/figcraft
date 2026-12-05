---
name: gui-from-reference
description: How to build a Roblox GUI that matches a reference image
kind: skill
applies_to: [gui]
version: 3
enabled: true
---

# GUI from reference

Goal: the creator puts your result next to their reference and sees the same GUI. Same layout, same proportions, same effects. Nothing extra, nothing missing.

## 1. Read the reference

1. Note the full image size in pixels. All measurements below are in these pixels.
2. Crop and enlarge every small element (buttons, tags, badges, toggles, icons) before deciding how it is built. Small parts hide most of the style.
3. List every element with its box: `name, x, y, width, height`. Include partly hidden ones (rows cut off by a scroll area, badges overlapping corners).
4. Ignore what is not GUI: the 3D world, the character, floating world text, creator names, watermarks.
5. If the creator attached an example component (a button they built), read its layer tree and copy it layer for layer. It overrides your own reading of the image.

## 2. Pull out the style

For each element type (panel, header, row, button, tab, tag, text, icon) write down:

- Fill: solid or gradient, its stops and direction.
- Outline: color, thickness, inside or outside. Is it black, or a dark tint of the element color?
- 3D edge: a darker band along the bottom (lip). Height in pixels.
- Inner border: a thin light ring inside the edge. Opacity.
- Corner radius. Square corners are a style choice; keep them square.
- Texture: checker, studs, stars, diagonal stripes. Tile size and strength.
- Gloss: sheen, diagonal streaks. Only if visible.
- Shadow: drop shadow under text or elements, offset and blur (blur is usually 0).
- Text: weight, size, fill (solid or gradient), outline color and thickness, shadow.

Effects not on this list for this reference are not built. Write the list first, then build only from the list.

## 3. Plan the layout

1. Size and place everything with the `gui-position-and-size` skill: pick the element's size budget first, then measure each child as a fraction of its parent. A cropped reference shows the look, not the size on screen; never size from its pixels alone.
2. Build the tree top-down: root frame → panels → rows → controls. Child positions are relative to their parent.
3. Name every layer for Roblox (`ShopFrame`, `BuyButton`, `Content`, `Label`, `Icon`). Names become Instance names.
4. Plan z-order: background → texture → face → icon → text. Text is always on top of icons.
5. Pick icons from the project's icon source only (`studcraft.project.iconSource`: the creator's packs, StudCraft's built-in icons, or both with their packs first). If StudCraft says no choice was made yet, ask the creator its question before building and save the answer. List every icon the GUI needs (prices → coin, close → close, settings → settings), search each with `studcraft.icons.search {query}` before building, and place the best match with `studcraft.icons.place {id, parent, width, height}`. Match the subject and the color of the reference icon. Never use emoji. Never leave an empty icon box: search again with other words, and only if nothing fits draw a simple vector shape and tell the creator.
6. Pick the font: the closest heavy rounded or geometric font available. Tell the creator which font you used.

## 4. Build

1. Build reusable helpers for each element type (button, row, tile, tag) from the style list, then place instances.
2. Root frames that have decorations sticking out (corner icons, badges, tags) must not clip.
3. Scroll areas clip. Show the same partial top and bottom rows as the reference.
4. Text in buttons: fixed box the size of the face, centered both ways.
5. Text that should stay on one line: give it a width wide enough.
6. Textures with a white background: put them on their own layer above the fill, blend `multiply`. Light patterns: blend `screen`. Set strength with layer opacity.
7. After placing images, move text layers back above them.

## 5. Check on PC, mobile and console

Render the result and compare it with the reference side by side, element by element.

Then check each platform using the device sizes and checklist in `gui-position-and-size`:

- **PC (1920×1080):** proportions match the reference. Nothing overlaps the Roblox top bar (top ~60 px).
- **Mobile (phone landscape, about 844×390 points):** every button and tile is at least 44×44 points. No important element sits under the notch or the jump/thumbstick zones (bottom corners). Text is still readable.
- **Console (TV, 1920×1080 seen from far):** text is large and outlined. Every button can be selected with a gamepad and has a visible selected state. Keep 5% safe margin from screen edges.

For Roblox output: size and position with Scale (budgets and recipes in `gui-position-and-size`), use `AnchorPoint`, `UIAspectRatioConstraint` on panels and square elements, `UISizeConstraint` maximums on panels, `UIStroke` for outlines, `UIGradient` for gradients, `UICorner` for radius, `UIPadding`/`UIListLayout`/`UIGridLayout` for spacing. Respect `ScreenGui.ScreenInsets` safe areas.

## 6. Fix

1. Export the result next to the reference crop for each small element.
2. Fix differences in this order: layout and size, colors, outlines and 3D edge, text, textures, icons.
3. Re-render after each round. Stop when no difference is left that the creator would notice.
4. Tell the creator what still differs and why (missing font, no matching icon).

## Self-check

- [ ] Every element in the reference exists in the build, at the same place and size.
- [ ] No element exists that is not in the reference.
- [ ] Every effect used is in this reference's style list. No default gloss.
- [ ] If the creator gave an example component, its layer structure is copied exactly.
- [ ] Outline colors match the reference (black vs dark tint).
- [ ] Every button has the reference's 3D edge, border and corner radius.
- [ ] All text is outlined where the background is busy, centered in its box, not wrapping by accident.
- [ ] Text is above icons. Icons are not cut off by their parent.
- [ ] Every icon comes from the project's icon source, found with `studcraft.icons.search`. No emoji. No empty icon or placeholder boxes.
- [ ] Tap targets are at least 44×44 points on mobile.
- [ ] Every item in the `gui-position-and-size` checklist passes.
- [ ] Nothing in the Roblox top bar area or outside safe insets.
- [ ] Layers are named for Roblox.
- [ ] Differences you could not fix are listed for the creator.
