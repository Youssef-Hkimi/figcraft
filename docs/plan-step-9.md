# Step 9: Windows installer and private beta checklist

**Goal:** a setup file a beta tester runs on their own Windows PC to get StudCraft Beta working
like it does here (Roblox mode, skills and rules, the shop example, agents, Send to Studio), an
uninstaller that leaves their designs alone, and a checklist for the private beta: what to try,
what to expect, how to report a problem.

## How it is built
- Tauri's own installer builder makes an NSIS setup `.exe` (approved: it downloads NSIS 3.13 and
  `nsis_tauri_utils` once, from Tauri's GitHub releases). Everyday builds stay without it
  (`bundle.active` stays off); `npm run installer` turns it on with `tauri.installer.conf.json`.
- Per user (no administrator), into `%LOCALAPPDATA%\StudCraft Beta`, with a Start menu shortcut.
  WebView2 is part of Windows 11; the setup fetches Microsoft's small WebView2 installer only if
  it's missing.
- The app reads `studcraft.toml`, `skills/` and `rules/` from the folders above itself, and the
  Home page's examples from the developer's checkout. Installed, those must sit next to the exe:
  the setup ships them, and the examples are looked up next to the exe first.
- Not signed: a code-signing certificate costs money, so testers see Windows' "unknown publisher"
  warning. The checklist says what to click; signing is for the public release.

## Tasks, each with its done check
1. **Ship what the app reads** (`tauri.installer.conf.json` resources: `studcraft.toml`, `skills/`,
   `rules/`, `examples/shop.figcraft`; `examples()` looks in the exe's `examples` folder first).
   *Done:* the installed app shows Roblox mode, the example skill and rule, and the shop example.
2. **The setup file** (NSIS, per user, Start menu, StudCraft's icon, version 0.1.0).
   *Done:* `npm run installer` makes `StudCraft Beta_0.1.0_x64-setup.exe`.
3. **Install, use, uninstall** on this PC without touching the owner's own StudCraft: a silent
   install into a scratch folder, the installed app run with scratch folders for its settings and
   agent files, then the uninstaller. *Done:* the installed app opens the shop example, checks it
   on the devices, sends it to Studio, an agent reaches it; after uninstall the folder, shortcut
   and uninstall entry are gone and the saved files stay.
4. **Private beta checklist** (`docs/beta-checklist.md`): before sending (build, install and
   uninstall checked, known limits), for testers (install steps with the Windows warning, what to
   try, how to report a problem, how to uninstall), and what is not in the beta.
   *Done:* every step in it was done here once.

## Not in this step
Code signing, automatic updates, a crash log file, Mac and Linux, a public download page.

## Result (2026-12-04)
- Built: `apps/studcraft/src-tauri/tauri.installer.conf.json`, `npm run installer` (with
  `tools/after-installer.mjs`), the examples looked up beside the installed program, and
  `docs/beta-checklist.md`. The setup file is about 40 MB.
- Not as planned: the installed program is `StudCraft.exe`. Tauri's setup closes a running program
  of its own name, so with the usual name a test install would have closed the developer's open
  StudCraft windows. The installer build renames `target/release/studcraft-app.exe`; the script
  puts it back.
- Checked on this PC: a silent install into a scratch folder (program, settings file, skills,
  rules, example, licences, Start menu shortcut, Installed apps entry "StudCraft Beta 0.1.0 by
  StudCraft"); the installed program, started from its own folder with scratch settings, showed
  the shop example and Roblox mode, Test it reached it and read the shipped skill and rule, the
  Studio plugin installed; then the silent uninstall removed the program, the shortcut and the
  entry, and left the owner's own StudCraft settings unchanged (compared file by file).
- Not checked: Windows 10, a PC without WebView2, the interactive setup screens (only the silent
  install ran), the unknown-publisher warning a tester sees after downloading, and importing the
  saved file in Roblox Studio with this build (the plugin itself was checked in Studio in phase 2).
