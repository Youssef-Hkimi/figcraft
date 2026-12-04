# Step 1 report: way A vs way B

**Decision (Yosef, 2026-12-04): way A.** Way B was removed afterwards; its code is in commit
`41d1ff698`.

Plan: [`plan-step-1.md`](plan-step-1.md). Way A runs FigCraft's engine in the app's Rust side and
sends the interface only the changed parts of the picture. Way B runs the same engine inside the
interface as WebAssembly. Both wrap `studcraft_bridge::Bridge`, so the input, tools and overlay are
the same.

## Measurements
Release build on Yosef's PC, 2026-12-04: canvas 944 × 852, screen refreshing 175 times a second,
the same scripted input for both ways (`ui/src/features/measure/measure.ts`; start the app with
`STUDCRAFT_MEASURE=<folder>` to repeat it). One run, so expect some spread.

| | A: ridgeline | A: shop | B: ridgeline | B: shop |
|---|---|---|---|---|
| Pan, frames per second | 175 | 175 | 175 | 174 |
| Zoom, frames per second | 27 | 25 | 30 | 12 |
| Engine time per zoom frame, ms | 9 | 12 | 32 | 79 |
| Drag delay (mouse move to screen), average / worst ms | 12 / 17 | 22 / 45 | 12 / 44 | 32 / 64 |
| Corner radius to screen, ms | 26 | 15 | 31 | 15 |
| File open, ms | 22 | 4 | 26 | 45 |
| Engine start, ms | 70 | | 393 | |

## Gate checks
- **Looks like FigCraft's app**: same-view screenshots against FigCraft's own window
  (`ui.screenshot`). Ridgeline: 0.8 % of pixels differ (edges of overlay text and FigCraft's hover
  outline), both ways. Shop: 0.03 %, both ways, after the PC's installed fonts were added (Fredoka).
- **Pan**: smooth in both (the screen's full rate).
- **Zoom**: not smooth yet in either (12–30 frames a second), for different reasons; see below.
- **Drag and resize**: follow the mouse in both; way A is faster on the image-heavy shop.
- **Corner radius**: shows within two screen refreshes in both.
- **Agent rectangle**: FigCraft's own agent server (`figcraft-cli mcp --attach`) added a rectangle
  that appeared live, selected and in the layers list, in both ways (way B through a relay).

## What the numbers mean
- Way A's engine draws a zoom frame in about 10 ms, but sending the whole picture (3 MB) to the
  interface costs about 25 ms more. That cost is in our code and can be cut: smaller pictures while
  zooming, stretching the held picture between frames, or a faster channel.
- Way B's engine is 3–7 times slower as WebAssembly, and it runs on the interface's own thread, so a
  slow frame also freezes the buttons and panels. Fixing that means a background worker, and the
  engine stays slower.
- Way B starts 0.3 s later (it loads a 37 MB engine file).

## Recommendation: way A
- The engine is much faster native, and its weak spot (moving pictures to the interface) is ours to fix.
- Agents get FigCraft's full agent backend in-process; way B answers only five relayed methods
  (no screenshots, pointer or events yet).
- Fonts and files come straight from disk; way B needs each handed over by the Rust side.
- Way B's only real advantage, running in a plain browser, isn't a goal (Windows app).

## Worries
1. Zoom must reach the screen's rate before the panels are built on top (way A: cut the transfer).
2. Overlay text (frame names, size label) is drawn by the browser, not egui: tiny edge differences.
3. The hover outline follows the layer's box, not its exact shape (FigCraft follows the shape).
4. Occasional slow drag frames on image-heavy files (45 ms worst in way A).
5. Tauri goes against FigCraft's "no webview" rule; accepted in `decisions.md`.
