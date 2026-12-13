# Known issues

Limits of the current version that are known and accepted for now. Each item names the phase or
task that removes it.

| Issue | Planned fix |
|---|---|
| A blockwise yank is stored as charwise text, so `p` pastes it as lines of text, not as a block. | open |
| A search pattern cannot cross a line break. | open |
| Jumplist positions are not mapped through edits; an old entry can point to a moved position. Marks are mapped. | open |
| `:g` follows each marked line by the position of its start. If an earlier command deletes a marked line that `:g` has not reached yet, `:g` runs on the line that took its place. | open |
| `=` copies the indent of the line above; it does not understand code. | Phase 2D (LSP formatting) |
| A count on an insert command (`3ihi<Esc>`) repeats only the typed text, not arrow keys in the session. `.` repeats the full session. | open |
| `.` does not repeat a visual-mode command or a `/` search after an operator. | open |
| In a buffer without a final line break, deleting all text of the last line removes that line (`a⏎b` → `x` on `b` → `a⏎`). | open |
| `.` does not repeat a surround with a tag (`ysiwt`, `cs"t`): the change happens after the prompt, not in the repeated command. | open |
| The gutter gets one column wider when the first diagnostic arrives, so the text moves right. | Phase 3 (fixed sign column) |
| A file that is not saved yet has no language server: `didOpen` needs a path. | open |
| `:copen` lists the quickfix items on the message line, not in a window. | Phase 3 |
| The help window shows `\|tag\|` links with their bars and with line numbers; it is a normal buffer that you can edit. | Phase 3 (help styling) |
| `<C-o>` does not go back after `<C-]>` in the help. | open |
| No syntax injections: code in a Markdown fence, JavaScript and CSS in HTML, and the shell text after `RUN` in a Dockerfile are not highlighted. Inline Markdown has its own layer (`docs/syntax.md`). | open |
| `:e` of a new file name picks no grammar until the file is opened again. | open |
| `<Up>` and `<Down>` in insert mode cannot put the cursor after the last char of a longer line. | open |
| A message stays on the last row until another message or `<Esc>` replaces it. | Phase 3 (message timeout) |
| `dw` on an empty line deletes nothing. Vim deletes the line break. | open |
| A text object in visual mode replaces the selection; it does not extend a selection that is already larger. | open |
| Alt keys need "Use Option as Meta key" in the terminal settings. | — (terminal setting) |
| The VT parser in the tests understands only CSI sequences and UTF-8 text, because lvi writes nothing else. | — (by design) |
| Agent tasks do not survive a restart: the list and the logs are in memory. A kept branch `lvi/task-*` is the only trace. | Phase 3 |
| Quit does not ask for a confirmation when agent tasks run. It stops them. | open |
| If lvi ends while a worktree is made (status `Preparing`), the worktree stays in `<git dir>/lvi/tasks`. `git worktree prune` and `git worktree remove` clean it. | open |
| A task window is a view: an edit in it is lost at the next update, and lvi does not block the edit. | open |
| The worktree of a task has the commit `HEAD`, not the uncommitted changes of the user. | by design |
