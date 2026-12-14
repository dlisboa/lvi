---
tags: ==
---
# =: reindent

`={motion}`, `[count]==`

Format the lines that {motion} touches with the language server (|lsp|),
as |gq| does. If the buffer has no server, or the server cannot format a
range, set the indent of each line to the indent of the line above the
range instead. That fallback has no language rules.

See also: |>| |gq|
