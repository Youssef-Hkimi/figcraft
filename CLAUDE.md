# StudCraft Beta

StudCraft Beta is a Windows app for Roblox creators: a Tauri app (`apps/studcraft`) with a React +
shadcn interface, on FigCraft's own Rust engine (reused, not rewritten). AI agents drive the same
engine over MCP; finished GUIs go to Roblox Studio through `studcraft-export` and the Studio plugin.

**Read [`STUDCRAFT.md`](STUDCRAFT.md) first**: more rules, where things live, the Feature map and
the current step. FigCraft's original agent guide is
[`docs/figcraft-agent-guide.md`](docs/figcraft-agent-guide.md): read it only when a task touches
FigCraft's own crates, its checks or its contribution rules.

When asked to add, change or remove a feature: read STUDCRAFT.md, docs/how-to-change.md and only
that feature's folder. Don't explore the rest of the codebase.

## Key rules
1. The owner has almost no coding experience: plain words, exact numbered steps when they must
   act; never claim something works unless it was built and run.
2. FigCraft's own app (`apps/figcraft`) is the reference and stays unchanged; a rebuilt control is
   done only after a side-by-side check with screenshots of both.
3. The interface talks to the engine only through `apps/studcraft/ui/src/bridge.ts`. Never
   re-implement engine behaviour in the interface: a missing capability is a new engine command.
4. One folder per feature in `ui/src/features/`, one line in its `registry.ts`; colours and sizes
   only from the shadcn theme tokens; hide FigCraft features through `studcraft.toml`, don't delete.
5. Engine changes are small, marked `// STUDCRAFT: <why>` and listed in STUDCRAFT.md; StudCraft's
   own back-end code stays in `crates/studcraft-*`.
6. No `unwrap`/`expect`/`panic` outside tests; fix a lint instead of silencing it. New code gets
   tests; never delete, weaken or skip a test to make a check pass.
7. Clean room: never copy another product's code, assets or wording, and don't name a feature after
   another company's product. Check a new dependency's licence first (guide, rule 26). No secrets
   or personal details in code, logs or fixtures.
8. Say plainly when something is unsupported or partial; never present it as done.
9. Ask before anything a new commit can't undo (publishing, pushing, deleting branches or tags,
   spending money) and before any upstream pull.
10. Tokens: grep the symbol and read line ranges, never the codebase wide. Build and test only what
    changed; long logs: first error only; same problem after three tries: stop and explain.
11. Each decision: one dated line in `docs/decisions.md`.
12. People see only StudCraft: the app and its files are "StudCraft" and `.studcraft`; never show
    "FigCraft", `.figcraft` or any other software, library or licence name in the app (engine text
    goes through `studcraft_core::brand::text`). Licence texts are plain files in the install
    folder only. FigCraft is named only where an agent needs it to find engine code.
13. No simulated or fake features: everything shown really works end to end, or it isn't shown.
14. Use the shadcn MCP server and real shadcn components; sizes come from the theme tokens (body
    14-15 px, secondary 13 px+, titles 22-24 px, controls and sidebar items 36-40 px, icons
    18-20 px). Details: STUDCRAFT.md → Standing rules.
