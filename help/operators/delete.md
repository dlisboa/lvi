---
tags: dd
---
# d: delete

`["x]d{motion}`, `["x][count]dd`

Delete the text that {motion} moves over, or the text object, into
register `x` (or the unnamed register and `"1`/`"-`). `dd` deletes
[count] whole lines.

Examples: `dw` a word, `d$` to the end of the line, `diw` the word under
the cursor, `d/foo<CR>` up to `foo`, `3dd` three lines.

See also: |D| |x| |operators| |registers|
