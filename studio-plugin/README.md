# StudCraft Studio plugin

`StudCraftImport.server.luau` builds a GUI that StudCraft exported (`studcraft.export.roblox`) in
Roblox Studio's `StarterGui`. It only creates GUI classes, so an export file can't add scripts.

## Install (once)
1. Copy `StudCraftImport.server.luau` to `%LOCALAPPDATA%\Roblox\Plugins\StudCraftImport.lua`.
2. Restart Roblox Studio. A **StudCraft** toolbar with **Import GUI** appears on the Plugins tab.

## Use
1. Export: run `studcraft.export.roblox` on a frame (MCP, `figcraft-cli run`, or the control
   channel). Save the result's `json` as a file, e.g. `ShopGui.json`.
2. In Studio: **Plugins → StudCraft → Import GUI**, pick the file. The GUI appears in
   `StarterGui` (one undo step; a GUI with the same name is replaced). Warnings go to Output.

Agents can skip the file: the export's `code` is a Luau script that builds the same GUI; run it with
the Roblox Studio MCP `execute_luau` or paste it in Studio's command bar.

## Example
`examples/shop/build_shop.py` designs the phase 2 shop through FigCraft commands and exports it;
`examples/shop/ShopGui.json` and `ShopGui.luau` are its output.
