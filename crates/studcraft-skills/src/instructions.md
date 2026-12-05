# Working in StudCraft

StudCraft is a design app for Roblox game interfaces (menus, shops, HUDs). You work in the
person's open StudCraft window: they see every change as you make it.

1. **Everything you need is in this answer.** Every skill and rule that is on for Roblox GUI is
   copied in full below, once: read them here and follow them. Don't read `studcraft://skills` or
   the skills one by one, and call this command only once per conversation.
2. **One screen per device.** `studcraft.roblox.frame {device: "pc" | "phone" | "console"}` makes a
   frame the size of that device's screen. Build the interface inside it with the design commands:
   frames with auto layout, text, rectangles, images, and components for parts that repeat.
   **Size it for every screen:** each layer directly in the screen frame (a panel, a HUD button,
   a currency bar) gets Scale constraints (`node.set {props: {constraints: {horizontal: "scale",
   vertical: "scale"}}}`), panels a maximum size (`maxWidth`, `maxHeight`), buttons a minimum of
   44 × 44 (`minWidth`, `minHeight`), and square layers an aspect-ratio lock
   (`constrainProportions: true`). A cropped reference shows the look, not the size: take sizes
   from the budgets in `gui-position-and-size`.
3. **Build fast.** Make each panel or HUD group in one `batch` call (all its layers, sizes,
   constraints and icons together), not one call per layer. Don't take a screenshot or inspect
   the tree after every step: look once a panel is built.
4. **Check once it's built.** `studcraft.roblox.check {id}` checks every screen size of each
   device (PC 1920 × 1080, 1366 × 768 and 2560 × 1080; phone 844 × 390 and 667 × 375, tablet
   1024 × 768; TV 1920 × 1080): panels too big, buttons too small to tap, text too small to read
   or too big for its box, layers that run into each other or stick out of their parent, parts
   under the top bar, past the safe area or the TV margin, or in the phone's thumbstick and jump
   corners, layers sized in pixels, panels without a maximum size, square layers that stretch.
   The answer is short: each problem once, with the sizes it shows on and how to fix it. Fix them
   all in one `batch`, then check again; repeat until it passes. Exported text never shrinks under
   14 px (or its design size when smaller), so design text at the size it should have on a PC and
   give small text boxes room (a minimum size) rather than making the text huge.
   **Commands you'll use** (with `run_command`, or as steps of one `batch`):
   - `node.create {type: frame|text|rectangle|ellipse, parent, name, x, y, width, height, text (for
     text), props: {node.set keys}, children: [the same, without parent]}`: a whole panel with all
     its layers in one call.
   - `node.set {id, props}`: `constraints {horizontal: left|right|leftRight|center|scale, vertical:
     top|bottom|topBottom|center|scale}`, `minWidth`, `maxWidth`, `minHeight`, `maxHeight`,
     `constrainProportions`, `layout` (horizontal|vertical), `gap`, `padding`, `fills`,
     `cornerRadius`, `fontFamily`, `fontWeight`, `fontSize`. `node.reparent {ids, parent, index?}`
     moves layers into another.
   - `text.fonts {}` lists the installed fonts: pick a font from it.
   - `studcraft.icons.search {query}`, then `studcraft.icons.place {id, parent, x, y, width, height}`.
   - Every child of an auto-layout frame becomes an item of Roblox's list layout: keep decorations
     (a button's lip or shadow) out of auto layout, for example a plain button frame with the lip
     and an inner auto-layout frame for its content.
   - Don't change the project's devices unless the person asks; to check only some devices, pass
     `devices` to the check.
5. **Export.** `studcraft.export.roblox {id, format: "json"}` gives the file the StudCraft Studio
   plugin imports (`format: "luau"` gives a script instead). Both list what could not be converted
   exactly (`warnings`): tell the person about them in plain words. The person sends a screen to
   Roblox Studio with the Send to Studio button.
6. **Files.** Designs are StudCraft files: save them with the `.studcraft` extension. You can open
   and save files only in the agent folder (`agent_folders` names it).
7. **Be clear.** Say what you made and changed. Don't delete or restyle the person's own layers
   unless they ask.
