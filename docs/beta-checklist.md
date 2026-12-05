# StudCraft Beta: private beta checklist

Three parts: what to check before sending the setup file, a page to send to testers, and what is
not in this beta. The setup file is made with `npm run installer` in `apps/studcraft` and ends up
in `target/release/bundle/nsis/StudCraft Beta_<version>_x64-setup.exe`.

## 1. Before sending a build
- [ ] All checks pass for what changed (`STUDCRAFT.md`, Checks) and the change is pushed.
- [ ] Version raised in `apps/studcraft/src-tauri/tauri.conf.json` (`version`) when testers
      already have an older one; the setup replaces it in place.
- [ ] `npm run installer` made the setup file. Its first step (`npm run licenses`) wrote
      `apps/studcraft/licenses/THIRD-PARTY-LICENSES.txt` and ended with "Wrote …"; it stops with
      "No licence text for: …" when a new dependency has none: find its licence before shipping.
- [ ] Installed on a PC (or a test folder) and opened from the Start menu: Home offers no example
      or template (a fresh install starts empty); a new file with a frame shows the device tabs
      (Roblox mode is on); the Connections page
      lists the example skill and rule; Test it says "Works".
- [ ] Send to Studio saves a file; the Studio plugin installs and imports it in Roblox Studio.
- [ ] Uninstalled again: the app, its Start menu entry and its entry in Installed apps are gone;
      the tester's own design files are still there.
- [ ] The tester page below still matches the build (what to try, known problems).
- [ ] Sent privately (a direct link or file to each tester), never posted publicly.

## 2. For testers (send this part)

**Thank you for trying StudCraft Beta!** It's a design app for Roblox game interfaces: shops,
menus and HUDs. It runs on Windows 11 (Windows 10 should work too, but hasn't been tried yet).

**Install**
1. Run `StudCraft Beta_0.1.0_x64-setup.exe`.
2. Windows may say "Windows protected your PC", because the beta isn't signed yet. Click
   **More info**, then **Run anyway**.
3. Click **Install**. No administrator password is needed; it installs for you only.
4. Open **StudCraft Beta** from the Start menu.

**Try these**
1. On Home, click **New file** and draw a frame (a screen) with a few buttons and some text in it.
2. Click the frame, then the **PC**, **Phone** and **Console** tabs above the canvas: StudCraft
   shows how the screen fits each device and marks what's too small. The Design panel's
   **Roblox** section lists each problem; click one to select that layer.
3. Change things: move, resize, recolour, type text, use the toolbar and the right-click menu.
4. **Send to Studio** (top right): save the file, click **Install** for the Studio plugin, then in
   Roblox Studio use **Plugins > StudCraft > Import GUI** and pick the saved file.
5. Look at **Gallery** and **Style** in the sidebar.
6. If you use Claude Code or Codex: open **Connections**, click **Set up** (or copy the command
   shown), start a new chat in your agent and ask it to build a screen in StudCraft. You see each
   change as it happens. Agents can open and save files only in `Documents\StudCraft\Agents`.

**Report a problem**
Send us: what you did (the steps), what you expected, what happened, and a screenshot. If it's
about a design, attach the `.figcraft` file too. Nothing is sent from the app by itself.

**Uninstall**
Windows Settings > Apps > Installed apps > **StudCraft Beta** > Uninstall. Your design files stay.

**Known problems in this beta**
- Zooming the canvas is not fully smooth yet.
- Images keep their look but need a Roblox asset id before they show in Roblox (the export lists
  which ones).
- Some Roblox phone checks are strict on purpose: they show what players would struggle with.
- The app icon is a placeholder.

## 3. Not in this beta
- Code signing (testers see the "unknown publisher" warning), automatic updates, a crash log.
- Mac and Linux.
- A live link to Roblox Studio (the saved file is how a screen gets there).
- Settings inside the app (the hidden features list is `studcraft.toml` in the install folder).
- Parts of prototype v4 that need a back end first: notes for Claude, the activity timeline,
  locked style profiles, review states, projects and onboarding.
- Before a public release: a code-signing certificate (paid) and a real app icon. (The licence
  notices of every bundled library and font ship in the `licenses` folder.)
