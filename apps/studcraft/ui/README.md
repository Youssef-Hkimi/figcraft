# StudCraft Beta interface

React + shadcn (preset from `components.json`), served to the Tauri window in `../src-tauri`.
Panels live in `src/features/<feature>/`; they talk to the engine only through `src/bridge.ts`.
See `../../../STUDCRAFT.md` and `../../../docs/plan-step-1.md`.

- `npm run dev` (port 5180) for `npx tauri dev` from `apps/studcraft`.
- `npm run build`, `npx eslint .`, `npx tsc -b --noEmit`.
