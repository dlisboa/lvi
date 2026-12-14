# <Space>/: live grep

`<Space>/`, `<Space>g`, |:grep|

Open the grep picker. Type the text to search for: lvi searches the
project root of the focused file (see |<Space>f|) for it at each key
and lists every match
with its file and line, and a preview of the file. The list is the result
of the search. It is not filtered again, so type more text to get fewer
matches.

`<CR>` opens the match, `<C-s>` and `<C-v>` open it in a split, `<Esc>`
closes the picker. `<Left>` and `<Right>` scroll the list sideways.

The search uses `rg` (smart-case, with the patterns of `rg`), or an
in-process regex scan if `rg` is not installed.

See also: |leader| |:grep| |:cd|
