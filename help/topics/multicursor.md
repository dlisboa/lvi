# Multiple cursors

|<C-n>|     select the word under the cursor; again for the next match
|v_<C-x>|   skip a match              |v_<C-p>|  drop the newest selection
|<A-n>|     select every match (also `gC`)
|<A-j>| |<A-k>|   add a cursor below or above
|<A-,>|     remove the primary cursor
|<Esc>|     back to one cursor

Every motion, edit, operator, insert and paste acts at each cursor. The
edits of one command are one undo step. Cursors that meet merge. The
primary cursor decides the scroll; the others show as blocks. The status
line shows `3 cursors`.

Example: on `foo bar foo`, `<C-n><C-n>cbaz<Esc>` gives `baz bar baz`.
