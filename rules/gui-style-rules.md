---
name: gui-style-rules
description: Always and never rules for building Roblox GUIs
kind: rule
applies_to: [gui]
version: 3
enabled: true
---

# GUI style rules

## Always

- Match the reference's layout, sizes and spacing by measurement. Why: "close enough" reads as wrong next to the original.
- Copy only the effects the reference shows. Why: each reference is its own style; added effects break it.
- Copy an example component layer for layer when the creator gives one. Why: it is the creator's exact spec.
- Outline all text that sits on images, gradients, textures or the 3D world. Why: plain text disappears on busy backgrounds.
- Give text a hard drop shadow when the reference has one (offset down, no blur). Why: it is part of the cartoon text look.
- Tint outlines to match the reference (black, or a dark shade of the element color). Why: outline color changes the whole mood.
- Build buttons with a visible pressed-down cue: darker bottom lip, border or shadow, as the reference does. Why: players must see what is clickable.
- Make every tap target at least 44×44 points on mobile. Why: smaller targets are missed by fingers.
- Keep 5% margin from screen edges and stay out of the Roblox top bar. Why: TV overscan and core UI cover those areas.
- Give every selectable button a visible gamepad selection state. Why: console players navigate without a mouse.
- Center button text in a fixed box the size of the button face. Why: auto-sized text drifts off center.
- Put text above icons in z-order. Why: labels must stay readable.
- Use icons only from the project's icon source (the creator's packs, StudCraft's built-in icons, or both), found with `studcraft.icons.search` before building and matched by subject and color. Why: consistent art, and the creator chose where icons come from.
- Ask the creator about icons the first time you build a GUI in a project without an icon choice (StudCraft gives the exact question), then save it with `studcraft.project.iconSource`. Why: their own pack makes the GUI match their game.
- Name layers for Roblox (`BuyButton`, `Content`, `Label`). Why: names become Instance names and scripts use them.
- Follow `gui-sizing-rules` for every size and position. Why: the GUI must fit every screen without going too big or too small.
- State any substitution (font, icon) to the creator. Why: they decide if it is acceptable.

## Never

- Never use emoji as icons. Why: they render differently per device and look cheap.
- Never leave empty icon or placeholder boxes. Why: an empty box looks broken; search again with other words, pick the closest icon, and only then draw a simple shape.
- Never add gloss, streaks or textures the reference does not show. Why: it changes the style.
- Never round corners the reference keeps square, or square corners it rounds. Why: corner shape defines a style.
- Never let a root frame clip decorations that stick out (corner icons, badges, tags). Why: they get cut in half.
- Never copy a specific game's logos, character art, creator names or watermarks. Why: they belong to others.
- Never put readable text below 14 px on phones or 18 px on console (as rendered on the device). Why: unreadable on phones and TVs.
- Never ship without rendering and comparing to the reference. Why: most mistakes are only visible in the render.
