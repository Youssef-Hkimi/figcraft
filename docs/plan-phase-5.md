# Phase 5 plan: sections and the local agent connection

Source: `vault/Briefs/Beta brief.md` (phase 5 line) and the roadmap ("Sections and local agent
connection, replaces the ArtCraft-launcher tie"). UX reference: `blockwright-v4/src/pages/` (read
only). Gate: the release app shows each section working (control channel screenshots and the
accessibility tree, `docs/images/phase-5/`), an external MCP client lists and reads a skill,
`cargo xtask ci` passes, one checkpoint commit pushed.

## Where things go
- Logic: new crate `crates/studcraft-sections` (L2: core, skills, export, doc, color). One module
  per section (`home`, `gallery`, `style`, `connections`); each returns the JSON its commands return.
- Drawing: `crates/studcraft-ui/src/sections/` draws a section from that JSON and returns what was
  clicked; it never reads the document itself (the UI is a client of the same commands as agents).
- Glue: `crates/ui-egui/src/studcraft.rs` runs the commands, caches results per document version,
  renders Gallery thumbnails, copies text to the clipboard.
- Placement: the start screen's sidebar (FigCraft's home), a "StudCraft" group above Recents,
  Online and Templates. Shown only in Roblox mode (`roblox = true`), so FigCraft's tests see
  FigCraft unchanged. In Roblox mode the app opens on StudCraft Home.
- Features: `studcraft.home`, `studcraft.gallery`, `studcraft.style`, `studcraft.connections` in
  `studcraft_core::REGISTRY`; hiding one in `studcraft.toml` hides its sidebar row and commands.

## Tasks (each: build, tests, done check)
1. Crate + registry lines + layer table. Done: `cargo test -p studcraft-sections`.
2. Commands (`crates/engine/src/studcraft.rs`): `studcraft.<section>.open`,
   `studcraft.home.summary`, `studcraft.home.instructions`, `studcraft.gallery.list`,
   `studcraft.gallery.show`, `studcraft.style.get`, `studcraft.style.describe`,
   `studcraft.connections.get`, `studcraft.connections.agents`,
   `studcraft.connections.installPlugin`. Done: engine tests.
3. Own agent connection: the open window takes agents when the Connections switch is on
   (`%APPDATA%\StudCraft\connections.json`), without the ArtCraft Launcher; `figcraft-cli mcp`
   finds the window the same way. Hooks: `apps/figcraft/src/agents.rs`, `apps/figcraft-cli/src/live.rs`.
4. MCP: skills and rules as resources (`studcraft://skills`, `studcraft://skill/{name}`,
   `studcraft://rule/{name}`) and a line in the server's instructions. New file
   `crates/mcp/src/studcraft.rs`, hooks in `resources.rs` and `server.rs`. Done: an external MCP
   client (a script speaking JSON-RPC to `figcraft-cli mcp`) lists and reads a skill, headless and
   through the open window.
5. Section drawing + glue + start-screen hooks. Done: release app, screenshots and a11y tree.
6. Gate: `cargo xtask ci`, STUDCRAFT.md, decisions, commit, push, vault status.

## Stubs (said in the UI)
- v4's locked style, versions and shape controls: not built. Style reads the open file's styles
  and colours; it says that editing happens in the Design panel.
- v4's activity timeline: not built (FigCraft keeps no agent activity log for a file yet).
