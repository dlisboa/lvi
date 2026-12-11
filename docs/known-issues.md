# Known issues

Limits of the current version that are known and accepted for now. Each item names the phase or
task that removes it.

| Issue | Planned fix |
|---|---|
| Operators, `x`, `p` and `J` act on the primary cursor only. Insert mode already types at each cursor. Visual operators use the primary selection. | Phase 2C (multiple cursors) |
| A blockwise yank is stored as charwise text, so `p` pastes it as lines of text, not as a block. | Task 2A.3 (registers) |
| `:e file` replaces the buffer in the view. There is no buffer list. | Task 2B.4 (buffers) |
| Search is literal and case-sensitive. A pattern cannot cross a line break. | Task 2A.4 (regex search) |
| A count on an insert command repeats only typed text. Arrow keys in the session are not repeated. | Task 2A.3 (dot repeat records the session) |
| `<Up>` and `<Down>` in insert mode cannot put the cursor after the last char of a longer line. | Task 2A.4 |
| A message stays on the last row until another message or `<Esc>` replaces it. | Phase 3 (message timeout) |
| No soft wrap: long lines scroll sideways. | Task 3.5 |
| `dw` on an empty line deletes nothing. Vim deletes the line break. | open |
| A text object in visual mode replaces the selection; it does not extend a selection that is already larger. | open |
| Alt keys need "Use Option as Meta key" in the terminal settings. | — (terminal setting) |
| The VT parser in the tests understands only CSI sequences and UTF-8 text, because lvi writes nothing else. | — (by design) |
