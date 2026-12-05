---
name: gui-position-and-size
description: How to size and place Roblox GUIs so they fit PC, phone, tablet and console screens without going too big or too small
kind: skill
applies_to: [gui]
version: 1
enabled: true
---

# GUI position and size

Goal: the GUI looks the same size on every screen relative to the screen, never bigger than its budget, never smaller than a finger or readable text needs. Use this skill for every screen you build, together with `gui-from-reference`.

## 1. Know the screens

Roblox sizes are in screen pixels (px). Check every GUI on these sizes:

| Device | Size (px) | Ratio | Watch for |
|---|---|---|---|
| PC | 1920×1080 and 1366×768 | 16:9 | Top bar, very wide monitors |
| Ultra-wide PC | 2560×1080 | 21:9 | Panels stretched too wide |
| Phone (landscape) | 844×390 and 667×375 | about 19.5:9 and 16:9 | Little height, thumb zones, notch |
| Tablet | 1024×768 | 4:3 | Less width, reach from the edges |
| Console (TV) | 1920×1080 | 16:9 | Seen from far, 5% edge margin, gamepad |

The **height** of a landscape screen is the tight side and varies less than the width (21:9 vs 4:3). Size from the height; let the width follow through an aspect ratio.

## 2. Decide the size budget first

Before building, find the element type in this table and use its budget. A cropped reference (just a panel, no game screen around it) tells you the look, **not** the screen size. Never size from the reference image's pixels alone.

Budgets are starting defaults; adjust only if the reference is a full game screenshot that clearly shows a different size.

| Element | How to size it | Min (any device) | Max (at 1080p) |
|---|---|---|---|
| Main panel (shop, inventory, settings) | Fit inside 90% of safe width × 78% of safe height, keeping the reference's width-to-height ratio | none | 1100×800 px |
| Small popup (confirm, reward, notice) | Fit inside 60% × 50% of the safe area, reference ratio | none | 640×420 px |
| Side menu button (HUD) | Square, 10% of screen height | 44×44 px | 96×96 px |
| Currency or stat bar (HUD) | 6.5% of screen height tall, reference ratio | 36 px tall | 64 px tall |
| Close button | Square, 12% of its panel's height | 44×44 px | 80×80 px |
| Main button inside a panel | 9 to 11% of the panel's height tall, reference ratio | 44 px tall | none |
| Grid tile inside a panel | Fill the grid area, square or reference ratio | 44×44 px | none |
| Body text | Scales with its box, limited by a text size constraint | 14 px | 32 px |
| Title text | Scales with its box, limited by a text size constraint | 20 px | 56 px |

If a reference **is** a full game screenshot, measure each element as a fraction of the screenshot's height and width instead, then check it against the table. If it breaks the Min or Max, follow the table and tell the creator.

## 3. Build it in Roblox terms

**Top-level elements (children of the ScreenGui):**

1. Use **Scale**, not Offset, for Position and Size. Offset is fixed pixels and does not follow the screen.
2. Set **AnchorPoint** to the corner or side the element is attached to (recipes in step 4). AnchorPoint (0.5, 0.5) centers the element on its Position.
3. Panels: Size = the budget box (for example `{0.9, 0}, {0.78, 0}`), plus a **UIAspectRatioConstraint** with the reference ratio and **AspectType FitWithinMaxSize**, so the panel becomes the largest box of that ratio that fits. Add a **UISizeConstraint** with the budget's Max (and Min where given).
4. Square HUD buttons: Size Y in Scale (for example `{0, 0}, {0.1, 0}`), **UIAspectRatioConstraint 1**, **UISizeConstraint** Min 44×44.
5. Keep the ScreenGui's **ScreenInsets** on **CoreUISafeInsets** for anything interactive, so nothing goes under the notch or the Roblox top bar.

**Everything inside a panel:**

6. Position and Size in **Scale relative to the panel**, so the inside scales with the panel. Measure children as fractions of the panel, not of the screen.
7. Corners: **UICorner** with a Scale radius (0.5 makes a full pill or circle), so corners stay in proportion.
8. Spacing: **UIPadding** and layout padding in Scale.
9. Lists and grids: **UIListLayout** / **UIGridLayout** inside a **ScrollingFrame** with **AutomaticCanvasSize**. Layouts take over the Position and Size of their children.
10. Text: **TextScaled** on, plus a **UITextSizeConstraint** with the Min and Max from the table. Never go under 14 px on anything a player must read.
11. Square images and icons: **UIAspectRatioConstraint 1**, so they don't stretch.
12. Outlines (**UIStroke**) are in pixels and do not scale. Keep them 2 to 4 px at 1080p; on phones they look thicker, so prefer the lower end.
13. Use **AutomaticSize** only for text that can grow (translations, typed text); Size then acts as a minimum.

Constraints must be children of the object they affect. A UISizeConstraint or UIAspectRatioConstraint wins over a UIListLayout when both control the same object; don't combine them on list items unless you mean it.

## 4. Placement recipes

| Where | AnchorPoint | Position (Scale) |
|---|---|---|
| Center (modal, shop) | (0.5, 0.5) | (0.5, 0.5) |
| Left side menu | (0, 0.5) | (0.015, 0.5) |
| Right side menu | (1, 0.5) | (0.985, 0.5) |
| Top center (timer, title) | (0.5, 0) | (0.5, 0.02) |
| Top right (currency) | (1, 0) | (0.985, 0.02) |
| Bottom center (hotbar) | (0.5, 1) | (0.5, 0.98), PC and console only; see mobile rules |
| Close button on a panel | (0.5, 0.5) | (1, 0) of the panel, so it sits on the corner |

Margins of 1.5 to 2% keep things off the edges on PC; console needs 5% (step 5).

## 5. Device rules

**Phone:**
- Roblox's default touch controls sit in the **bottom-left** (thumbstick) and **bottom-right** (jump) corners. Never put information or buttons there.
- Players use two thumbs: buttons used often go near the bottom corners, but above and beside the default controls, not on them.
- The screen is only about 375 to 390 px tall: a main panel must still leave its close button visible and every tap target at least 44×44 px. If it can't, reduce content (fewer columns) rather than shrinking below the minimums.
- Show only what's needed during play; hide large HUD pieces behind a button.

**Tablet (4:3):** the panel's width is now the limit; FitWithinMaxSize handles this. Check that side menus don't collide with a centered panel. Buttons far from the edges are harder to reach on tablets than on phones.

**Console (TV):** keep everything inside a 5% margin on all sides, text larger (body at least 18 px at 1080p), and every button selectable by gamepad with a visible selected state.

**Ultra-wide:** panels must not stretch; the aspect-ratio constraint keeps them in shape. HUD pieces stay near the edges they are anchored to.

## 6. Check before you finish

Render on every size in step 1 and confirm:

- [ ] Main panels fill no more than about 90% of the safe width and 78% of the safe height, on every device.
- [ ] Nothing changes shape between devices (ratios held by UIAspectRatioConstraint).
- [ ] Every tap target is at least 44×44 px on the phone sizes.
- [ ] All readable text is at least 14 px on phones and 18 px on console.
- [ ] Nothing sits under the notch, the Roblox top bar, or the phone's bottom-left and bottom-right control zones.
- [ ] Console: everything is inside the 5% margin.
- [ ] Top-level Position and Size use Scale; Offset only for strokes and tiny fixed details.
- [ ] Panels have a UISizeConstraint Max, so they don't get huge on big monitors.
- [ ] The close button and the main action are visible without scrolling on the smallest phone.

If a check fails, fix the size budget or the anchoring, not the device frame. Tell the creator what you changed and why.
