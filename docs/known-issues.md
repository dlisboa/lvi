# Known issues

Limits of the current version that are known and accepted for now. Each item names the phase or
task that removes it.

| Issue | Planned fix |
|---|---|
| Operators, `x`, `p` and `J` act on the primary cursor only. Insert mode already types at each cursor. Visual operators use the primary selection. | Phase 2C (multiple cursors) |
| A blockwise yank is stored as charwise text, so `p` pastes it as lines of text, not as a block. | open |
| `:e file` replaces the buffer in the view. There is no buffer list. | Task 2B.4 (buffers) |
| A search pattern cannot cross a line break. | open |
| Jumplist positions are not mapped through edits; an old entry can point to a moved position. Marks are mapped. | open |
| `:g` follows each marked line by the position of its start. If an earlier command deletes a marked line that `:g` has not reached yet, `:g` runs on the line that took its place. | open |
| `=` copies the indent of the line above; it does not understand code. | Phase 2D (LSP formatting) |
| A count on an insert command (`3ihi<Esc>`) repeats only the typed text, not arrow keys in the session. `.` repeats the full session. | open |
| `.` does not repeat a visual-mode command or a `/` search after an operator. | open |
| In a buffer without a final line break, deleting all text of the last line removes that line (`a⏎b` → `x` on `b` → `a⏎`). | open |
| `<Up>` and `<Down>` in insert mode cannot put the cursor after the last char of a longer line. | open |
| A message stays on the last row until another message or `<Esc>` replaces it. | Phase 3 (message timeout) |
| No soft wrap: long lines scroll sideways. | Task 3.5 |
| `dw` on an empty line deletes nothing. Vim deletes the line break. | open |
| A text object in visual mode replaces the selection; it does not extend a selection that is already larger. | open |
| Alt keys need "Use Option as Meta key" in the terminal settings. | — (terminal setting) |
| The VT parser in the tests understands only CSI sequences and UTF-8 text, because lvi writes nothing else. | — (by design) |
