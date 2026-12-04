# Step 7: text editing on the canvas

Goal: typing in text layers on the canvas exactly as in FigCraft: start typing (Text tool click or
drag, double-click, Enter), caret and selection drawn as FigCraft draws them, every editing key and
the shortcuts live while typing, copy and paste with formatting, IME composition, and the Design
panel's Typography acting on the selected characters.

## How it is built
The engine already edits text (`crates/engine/src/canvas/textedit.rs`, the `text.edit.*`
commands, the pointer tools' clicks, double-clicks and drags in text). What FigCraft's interface
adds on top is ported to the bridge, never to TypeScript:
- `crates/ui-egui/src/shortcuts.rs`: `text_keys`, `text_key_event`, `text_key_name`,
  `insert_text`, `paste_text`, `copy_or_cut`, `ime_event`, `triple_click_line`, `enter_text`.
- `crates/ui-egui/src/canvas/overlays.rs` and `outline.rs`: `text_edit_overlay`, `caret_fill`,
  `caret_fallback`, `TextOnScreen`; `canvas.rs`: the composition shown in the picture.
- `crates/ui-egui/src/panels/typography*.rs`: `target_styles`, `commit_text`,
  `text_style_params` with the selected range.
The interface only carries keys and typed text to the bridge and draws what it returns. A hidden
text box at the caret takes the keyboard while typing (so the system's IME and dead keys work and
the IME window opens at the caret).

## Tasks, each with its done check
1. **Typing keys** (bridge `text_edit.rs`): while text is edited every key goes to the editor:
   FigCraft's shortcuts live while typing (Bold, lists, alignment, size and spacing steps, Save),
   Ctrl+Z ends typing and undoes, Ctrl+Enter ends, arrows, Home/End, word and line moves,
   Backspace/Delete, Tab, Enter, Escape, Select all. Shifted digit keys match by the key's place
   (Ctrl+Shift+8 is a bulleted list, as in FigCraft). *Done:* tests for typing, Backspace, Ctrl+B
   on the selected characters only, Ctrl+Z, Escape, a bulleted list from Ctrl+Shift+8.
2. **Clipboard while typing**: Ctrl+C/X/V (and Ctrl+Insert, Shift+Delete, Shift+Insert) copy, cut
   and paste characters; pasting what was copied keeps its formatting; Ctrl+Shift+V and
   Ctrl+Alt+V paste in the caret's style. Copying whole text layers remembers their formatting
   too. *Done:* tests for a bold copy pasting bold and Ctrl+Shift+V pasting plain.
3. **IME**: a composition shows inline at the caret, underlined, and goes into the document on
   commit. *Done:* test that the composition is drawn but not in the document until committed.
4. **Starting and ending**: Text and Text on path tools enabled; Enter on a text layer starts
   typing; double-click selects a word, triple-click the line. *Done:* tests for Enter and the
   triple-click.
5. **Overlay** (bridge `overlay.rs`): the text's outline, the selected characters at 30% accent,
   the caret in the colour of the character before it (else black or white against what is
   behind), the composition's underline. *Done:* test that the caret moves right as text is typed
   and a selection gives highlight boxes.
6. **Typography on a range**: the section shows the selected characters' values and sends
   character changes (font, style, size, line height, letter spacing, decoration, case, position,
   variable axes) to the range; previews too. *Done:* test that a size typed with a range set
   changes only those characters.
7. **Interface** (`features/text-edit`): the hidden text box, the overlay drawing (caret blinking
   every 500 ms, solid with a selection), focus back to the canvas when typing ends. *Done:* side
   by side with FigCraft: a new text by click and by drag, typing, a word double-clicked, a line
   triple-clicked, Shift+arrows, Ctrl+B, a list, paste from Notepad, font size on a range, Escape.

## Not in this step
- Hiding the selection while a field is scrubbed or the colour picker is used (not ported for any
  layer yet; the caret stays either way).
- Other people's carets in a shared file (StudCraft has no live sessions).
- Links in text (Ctrl+K asks for the link in a dialog StudCraft doesn't have): said, not done.

## Result (2026-12-04)
- Built in the bridge (`text_edit/` with `overlay.rs`; Typography's range in `design/typography*`
  and `design/field.rs`; Enter on a selection in `keys.rs`) and the interface
  (`features/text-edit`: the typing box and the marks). 11 new bridge tests.
- Checked side by side with FigCraft (same scene, same steps): a word selected with Shift+End
  (outline, highlight, the panel showing the selected characters' Bold 48), Ctrl+B on them only,
  typing after them (the new character takes their style), Ctrl+Shift+8 with the real key code (a
  bullet on the caret's paragraph, same size), a double-click on a text (typing with all of it
  selected, as FigCraft's engine does), Tab (to the next text layer, FigCraft's engine rule).
- In StudCraft by hand: a new text by click (auto size) and by drag (fixed box), typing with real
  key presses, Escape (the text stays selected), a double-click on a word and a triple-click on a
  line while typing, Shift+arrows, text pasted from another app's clipboard (the user's clipboard
  saved and put back), copy and paste inside the text, a font size typed in the panel for the
  selected line only (typing goes on), Ctrl+K (said, not done), Enter on a selected text.
- An IME composition was tried with the webview's own composition events (no IME is installed on
  this PC): shown at the caret, underlined, in the text only once committed.
- Bugs found and fixed: a field in the panel that let go of the keyboard (Enter, Escape) left it
  with nothing, so typing (and the canvas keys) stopped until a click; the canvas now takes it back.
  A character key that reached the canvas just as typing started was dropped; it is typed now.
