---
name: gui-sizing-rules
description: Always and never rules for the size and position of Roblox GUIs on every device
kind: rule
applies_to: [gui]
version: 1
enabled: true
---

# GUI sizing rules

## Always

- Pick the element's size budget from `gui-position-and-size` before building. Why: a cropped reference shows the look, not the size on screen.
- Use Scale for top-level Position and Size. Why: Offset pixels don't follow the screen.
- Size panels with FitWithinMaxSize and the reference's aspect ratio. Why: the panel fits 4:3, 16:9 and 21:9 without changing shape.
- Give every panel a UISizeConstraint maximum. Why: without it panels become huge on large monitors.
- Set AnchorPoint to the side the element is attached to. Why: the element then stays in place when the screen size changes.
- Size children as fractions of their panel. Why: the inside scales together with the panel.
- Lock square icons, tiles and buttons with UIAspectRatioConstraint 1. Why: otherwise they stretch on other screens.
- Use TextScaled with a UITextSizeConstraint (body 14 to 32, titles 20 to 56). Why: text scales but never becomes unreadable or giant.
- Keep ScreenInsets on CoreUISafeInsets for interactive GUIs. Why: keeps clear of the notch and the Roblox top bar.
- Check every screen on PC, phone, tablet, console and ultra-wide sizes. Why: most size mistakes only show on one device.

## Never

- Never size a GUI from the reference image's pixels alone. Why: that is how panels end up oversized.
- Never let a main panel take more than about 90% of the safe width or 78% of the safe height. Why: it covers the game and hides the close button on phones.
- Never make a tap target smaller than 44×44 px. Why: fingers miss smaller targets.
- Never put buttons or information in the phone's bottom-left or bottom-right corners. Why: Roblox's thumbstick and jump button live there.
- Never shrink below the minimums to make content fit on a phone. Why: reduce content (fewer columns, scrolling) instead.
- Never use Offset for whole panels or HUD buttons. Why: they won't fit small screens or will look tiny on big ones.
- Never let elements touch the screen edge on console. Why: TVs cut the outer 5%.
