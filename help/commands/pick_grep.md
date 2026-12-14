# <Space>/: live grep

`<Space>/`, `<Space>g`, |:grep|

Open the grep picker. Type the text to search for: vibi searches the
project root of the focused file (see |<Space>f|) for it and lists the
matches with their file and line, and a preview of the file. The list
is the result of the search. It is not filtered again, so type more
text to get fewer
matches.

The search starts 150 ms after the last key, not at each key. A change
of the query stops the search that runs. The query of `:grep text`
searches at once. The search runs in the background and the matches
show as they arrive: a `+` after the count tells that it still runs.
It stops at 200 matches.

`<C-c>` stops the search: the matches that are shown stay, and the next
change of the query searches again. `<CR>` opens the match, `<C-s>` and
`<C-v>` open it in a split, `<Esc>` stops the search and closes the
picker. `<Left>` and `<Right>` scroll the list sideways.

The search uses `rg` (smart-case, with the patterns of `rg`), or an
in-process regex scan if `rg` is not installed.

See also: |leader| |:grep| |:cd|
