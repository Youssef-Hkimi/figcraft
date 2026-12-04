# StudCraft Beta: phase 1 plan (fork, run, foundation)

Goal: FigCraft builds and runs unchanged on Windows as the start of StudCraft, and rules 1-3 of the
brief (vault `Briefs/Beta brief.md`) are in place. No visible change. Frozen base: see `STUDCRAFT.md`.

| # | Task | Done check |
|---|---|---|
| 1 | Check the PC; install Rust (stable, FigCraft needs >= 1.95, no pinned toolchain), Git, MSVC Build Tools ("Desktop development with C++"), GitHub account | `cargo --version`, `rustc --version`, MSVC found by `cargo build` |
| 2 | Fork `storytold/figcraft`, clone to `D:\StudCraft\studcraft-beta`, `craft-fonts` to `../craft-fonts`, remote `upstream`; record the frozen base | `git remote -v` shows origin (fork) and upstream; base hash in `STUDCRAFT.md` and `docs/decisions.md` |
| 3 | `cargo run --release -p figcraft`, fixing only what Windows needs; then `cargo xtask ci` | App window opens and the user confirms; ci passes or each exception is explained |
| 4 | `STUDCRAFT.md`, `docs/decisions.md`, this plan; "StudCraft" section at the top of `CLAUDE.md` and `AGENTS.md` | Files exist; `STUDCRAFT.md` under ~150 lines |
| 5 | `crates/studcraft-core`: empty feature registry, `studcraft.toml` loading (empty hidden list), registered in `xtask/src/layers.rs` | `cargo test -p studcraft-core`, `cargo xtask layers` |
| 6 | `crates/studcraft-skills`: Markdown skills/rules loader, `studcraft.skills.list` / `.get` (and `.reload`), example skill and rule | `cargo test -p studcraft-skills`; list returns the example skill and rule |
| 7 | Smallest `// STUDCRAFT:` hooks: engine command registry, app startup | `cargo test -p figcraft-engine`; app still looks like FigCraft |
| 8 | Checkpoint: full `cargo xtask ci`, commit, push to the fork | ci result recorded; commit on the fork |

Gate: app builds and opens unchanged; `cargo xtask ci` passes (or each exception explained);
StudCraft crate tests pass; `studcraft.skills.list` returns the example skill and rule;
`STUDCRAFT.md` complete, under ~150 lines. Phase 2 does not start here.
