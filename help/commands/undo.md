# u: undo

`[count]u`

Undo the last [count] changes. One change is what one command did: an
insert session from `i` to `<Esc>`, one `:s`, one `:g`, one code action.
The cursors go back to where they were before the change.

The history is linear: a change after an undo drops the changes that you
can redo.

See also: |<C-r>| |.|
