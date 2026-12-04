# Step 8: StudCraft features

**Goal:** StudCraft's own features on top of the FigCraft replica: Roblox mode, device frames and
tabs with their checks, View and Edit, Send to Studio with the Studio plugin, agents over MCP with
skills and rules, and the Gallery, Style and Home pages. Each is a registered feature (one folder,
one registry line). Real data only: the parts of prototype v4 that were simulated wait until they
have a back end (see "Not in this step").

## How it is built
- Back end that exists: `studcraft-core` (devices, insets, limits, `check`, `studcraft.toml` with
  the hidden list and `roblox`), `studcraft-export` (frame → Roblox tree → Luau and plugin JSON,
  with warnings), `studcraft-skills` (skills and rules as Markdown), the `studcraft.*` engine
  commands, `studio-plugin/` (imports the JSON file).
- New in the bridge: the hidden list applied wherever FigCraft's commands are listed; the device
  tabs, overlay and Roblox section (`roblox/`).
- New in the engine (small, `// STUDCRAFT:`): a View mode switch on FigCraft's own read-only gate
  (the one a "view only" shared file uses), so edits are refused by the engine itself.
- New in the app: the agents channel always available (loopback, a fresh token in a file only this
  user can read) and a small `studcraft-mcp` program that serves FigCraft's MCP tools on it.
- Interface: `features/roblox`, `features/view-mode`, `features/send-to-studio`,
  `features/connections`, `features/gallery`, `features/style`, `features/home`.
- UX reference: prototype v4 (`blockwright-v4/src/pages/*`, `CanvasToolbar.tsx`,
  `CanvasTopActions.tsx`, `Connections.tsx`).

## Tasks, each with its done check
1. **Roblox mode and hiding** (bridge): `studcraft.toml`'s hidden list is applied where the
   interface lists FigCraft's commands: Actions palette, right-click menu, canvas keys (said, not
   run), toolbar, Design panel (hidden effect types, blend mode, the Prototype tab). Roblox mode is
   on in the beta through the file (no switch until Settings are decided). *Done:* tests that a
   hidden command is left out of the palette and menu and its key says why; with nothing hidden
   everything shows.
2. **Roblox device frames**: the Frame tool's presets start with Roblox's devices (PC, Phone,
   Console); a click makes that device's screen (`studcraft.roblox.frame`). *Done:* test that the
   preset makes a frame of the device's size.
3. **Device tabs and checks** (bridge `roblox/`): PC | Phone | Console tabs on the canvas, each
   with a dot for the screen the selection is in (checks running, problems, all passed); the
   chosen device's unsafe areas, the phone's thumbstick and jump zones and the layers with
   problems drawn over that screen; a Roblox section in the Design panel lists the problems (a
   click selects the layer) and what the export can't convert exactly. *Done:* tests that a
   too-small button fails on the phone and is marked, and the dots follow.
4. **View and Edit** (engine flag): a View | Edit switch in the top bar. In View the engine
   refuses edits ("View mode: switch to Edit to change things"): gestures, commands, keys; the
   panel's fields are disabled; only Move and Hand stay. Selecting, inspecting and exporting
   work. Agents work in either mode. Edit by default; no key (E stays the Ellipse tool). *Done:*
   tests that in View a drag moves nothing and a command is refused while selecting works, and an
   agent's command goes through.
5. **Send to Studio**: a top-bar button checks and exports the screen the selection is in, shows
   the problems per device and the export's warnings, then saves the file for the Studio plugin
   or copies the Luau script. "Install the Studio plugin" copies the plugin into Roblox's plugins
   folder (asks first). *Done:* test that the saved JSON has the plugin's format and version; the
   plugin installed into a test folder.
6. **Agents** (app `agents.rs`, `studcraft-mcp`): the app listens on a free loopback port with a
   fresh token written to `%APPDATA%\StudCraft\agents.json`; `studcraft-mcp.exe` reads it and
   serves FigCraft's MCP tools on stdio. The app knows when an agent last talked and what it did.
   *Done:* `studcraft-mcp` adds a rectangle live in the running app; a wrong token is refused.
7. **Connections page**: Claude Code, Codex and Other agent cards: Set up (runs the agent's own
   command to add StudCraft, or shows the settings to paste), Test it, status and last action,
   Disconnect. "What your agent knows": the skills and rules (name, description, on or off),
   Reload, Open folder. A `studcraft.agent.instructions` command gives agents the build, check,
   export loop (the MCP instructions point at it). *Done:* tests for the instructions and the
   skills list; Set up checked against a scratch config, never the user's own.
8. **Gallery**: the open file's screens (top-level frames) and components with pictures from the
   engine; filter (All, Screens, Components), search, sort (Newest, Name); Open on canvas, Send to
   Studio, Export PNG, Copy name for my agent; each screen's check dot; empty states. *Done:* the
   shop example shows its screens and components; a click opens it on the canvas.
9. **Style**: the file's colour, text and effect styles and colour variables as cards (swatches,
   font samples); "Export style description" saves a Markdown file. Editing styles stays greyed as
   in step 5. *Done:* the shop example shows its styles; the export writes the file.
10. **Home**: New, Open, recent files and examples stay; v4's agent strip (connected or not, last
    seen, last action), "Copy instructions for my agent", and the open file's newest screens with
    their check dots. *Done:* with an agent connected the strip says so.

Order: 1, 4, 6 (foundations), then 2, 3, 5, 7, then 8, 9, 10.

## Not in this step (simulated in v4, need a back end first)
Notes for Claude, the full activity timeline, the "Claude is working" lock, locked style profiles
with versions and drafts, auto-send and review states, a live link to Studio (the file is the
transport until a security review), onboarding and projects, tablets and portrait phones.

## Result (2026-12-04)
- Built in the bridge (`hiding.rs`, `view_mode.rs`, `roblox/`, `library.rs`), the engine (View mode
  on the read-only gate, `studcraft.agent.instructions`), FigCraft's MCP server (`Server::named`,
  so agents are told they work in StudCraft), the app (`agents.rs`, `connect.rs`, `studio.rs`,
  `library.rs`, the `mcp` mode) and the interface (`features/roblox`, `view-mode`,
  `send-to-studio`; the Connections, Gallery, Style and Home pages). 8 new bridge tests, 1 skills
  test, 2 MCP tests.
- Not as planned: one program instead of a separate `studcraft-mcp.exe` (`studcraft-app.exe mcp`),
  and craft-control's token files instead of an `agents.json` with the token in it
  (`docs/decisions.md`).
- Checked in the real app, with scratch folders for the agents files, the agent folder and
  Studio's plugins folder: an MCP client started `studcraft-app.exe mcp`, read the skills, opened a
  file in the agent folder (one outside it was refused), and added a rectangle, a colour and a text
  style, a variable and a component, each showing at once on the canvas, the layers, the Gallery
  and the Style page. A wrong or missing token was refused; with agents turned off the agent was
  told so and the token files were gone. Test it on the Connections page reached the window. The
  device tabs on the shop (PC and Console pass, Phone has 6 problems, marked on the canvas and
  listed in the Roblox section), View mode (a drag and Delete changed nothing, the panel read
  only), Send to Studio (the file saved through the real Save dialog, the Luau script copied with
  the user's clipboard saved and put back, the plugin installed after asking), a Gallery tile
  opening its component on the canvas, Export style description, and Home's agent strip.
- Claude Code and Codex aren't installed on this PC, so Set up was only seen offering the command
  to run by hand. These features have no FigCraft counterpart, so there was no side-by-side check.
- Bugs found and fixed: the device marks drew over the Layers and Design panels; long image ids in
  the export notes ran past the panel; the Send to Studio dialog and the install question grew
  wider than their box; text style samples fell back to a serif font.
