# StudCraft decisions

One dated line each. Newest last.

- 2026-12-04: Frozen base is FigCraft `main` at `28824a8886cd1ab0ba1250138dacd1d36d47d02a`; upstream changes only when the owner asks.
- 2026-12-04: Windows toolchain: Rust stable (FigCraft pins none, needs >= 1.95), installed to `D:\Rust`; MSVC Build Tools 2022 to `D:\BuildTools` (C: had 8.8 GB free).
- 2026-12-04: Skills and rules reload through the `studcraft.skills.reload` command in phase 1, not a file watcher (no new dependency).
- 2026-12-04: Frontmatter is a small YAML subset parsed by hand (text, true/false, lists), so no YAML dependency is added.
- 2026-12-04: `studcraft-core` and `studcraft-skills` sit at layer 2 (below the engine, which registers their commands); skills may use core.
- 2026-12-04: Commands are registered by one StudCraft-owned adapter file in the engine (`crates/engine/src/studcraft.rs`) plus one hook line in the registry; the logic stays in the StudCraft crates.
- 2026-12-04: The fork's `main` is reset to the frozen base plus StudCraft commits (GitHub forked a newer upstream `main`, `3a04f974`, which we don't take without asking).
- 2026-12-04: `../craft-fonts` is pinned to `37827adc41fd165f9a9234ac40f94dbad353aa69` (local branch `studcraft-frozen`), the commit FigCraft's own CI uses; newer craft-fonts adds faces (Bengali, Lao) the frozen FigCraft's font test doesn't list.
- 2026-12-04 (phase 2): `studcraft-export` sits at layer 2 (needs only geom, color, doc); the engine registers `studcraft.export.roblox` through `crates/engine/src/studcraft.rs`.
- 2026-12-04 (phase 2, guessed, review): export format is both a self-contained Luau build script (agents run it with the Roblox Studio MCP `execute_luau`, people paste it in the command bar; matches the owner's existing pipeline) and JSON read by the Studio plugin; both are printed from one instance tree so they never disagree. A model file (.rbxmx) is left for later (phase 6) because Studio can't load one without a click either.
- 2026-12-04 (phase 2, guessed, review): transport for phase 2 is a file: the plugin's "Import GUI" button picks the exported JSON (`StudioService:PromptImportFile`). No local network server yet: it needs a port, Studio's HTTP permission and security review; revisit in phase 5 (connections).
- 2026-12-04 (phase 2, guessed, review): sizing: the root frame is centred and takes up to 92% x 90% of the screen, keeps its aspect ratio (`UIAspectRatioConstraint`) and never grows past its design size (`UISizeConstraint`, designs are drawn at 1080p pixels); everything inside is Scale relative to its parent, text is `TextScaled` capped at the design font size. Stroke widths stay in pixels.
- 2026-12-04 (phase 2): the plugin only creates GUI classes (an allow-list), so an export file can never add scripts to a place.
- 2026-12-04 (phase 2): the owner's house naming contract carries over: a layer whose name ends in `Button` or `Tab` becomes a TextButton (ImageButton with an image); text with a drop shadow becomes a holder Frame with `Shadow` and `Text` labels, as in the owner's to_roblox.py.
- 2026-12-04 (phase 2, guessed, review): the shop example (`studio-plugin/examples/shop/build_shop.py`) reuses the owner's roblox-gui-style skill components from `~/.claude/skills` instead of copying them; the Naro icon PNGs stay out of the repo (third-party pack), only their Roblox asset ids appear in the export.
