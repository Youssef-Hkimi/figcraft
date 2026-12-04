# Working in StudCraft

StudCraft is a design app for Roblox game interfaces (menus, shops, HUDs). You work in the
person's open StudCraft window: they see every change as you make it.

1. **Read the skills and rules first.** `studcraft://skills` lists them; read each one this list
   names (`studcraft://skill/{name}`, `studcraft://rule/{name}`). Follow the rules while you work.
2. **One screen per device.** `studcraft.roblox.frame {device: "pc" | "phone" | "console"}` makes a
   frame the size of that device's screen. Build the interface inside it with the design commands:
   frames with auto layout, text, rectangles, images, and components for parts that repeat.
3. **Check it.** `studcraft.roblox.check {id}` lists the problems on each device: text too small to
   read, buttons too small to tap, parts in the unsafe edges or under the phone's thumbstick and
   jump button. Fix each one and check again until it passes.
4. **Export.** `studcraft.export.roblox {id, format: "json"}` gives the file the StudCraft Studio
   plugin imports (`format: "luau"` gives a script instead). Both list what could not be converted
   exactly (`warnings`): tell the person about them in plain words. The person sends a screen to
   Roblox Studio with the Send to Studio button.
5. **Files.** Designs are StudCraft files: save them with the `.studcraft` extension. You can open
   and save files only in the agent folder (`agent_folders` names it).
6. **Be clear.** Say what you made and changed. Don't delete or restyle the person's own layers
   unless they ask.
