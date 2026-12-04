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
