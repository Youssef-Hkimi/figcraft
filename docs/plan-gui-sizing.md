# Plan: GUI sizing (2026-12-05, branch `gui-sizing`)

Owner's update in `F:/StylesData/update-sizing` (README there). Details: `docs/studcraft-details.md`
→ "GUI sizing checks"; decisions in `docs/decisions.md`.

1. Copy the skills and rules into `skills/` and `rules/`. Done when: all four load and show On in
   Connections → What your agent knows after Reload.
2. Agents always get `gui-position-and-size` and `gui-sizing-rules`. Done when: they are required
   (always on, switch locked), copied in full into `studcraft.agent.instructions`, and
   `studcraft.roblox.frame` names them (tests in `studcraft-skills`, engine).
3. Real checks (`studcraft-core` `roblox.rs`): panel over 90%/78% of the safe area, tap targets
   under 44 × 44 on touch sizes, text under 14 px (phones) / 18 px (console), top bar, safe area,
   TV margin, touch-control corners; top-level Offset, panels without a maximum, square layers
   without an aspect lock. The export places layers the same way (test compares both). Done when:
   each rule has a test and every finding has a plain-words fix shown on the layer.
4. Seven screen sizes (the owner's six and TV 1920 × 1080) per device tab; `studcraft.roblox.check`
   and the Design panel show each. Done when: the check returns every size.
5. Test: an agent builds a shop and a HUD from cropped references in the running app; previews
   (`studcraft.roblox.preview`) at every size. Done when: no panel is oversized on PC and nothing
   overflows the small phone, screenshots sent to the owner, one commit.
