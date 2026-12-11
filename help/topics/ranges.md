# Ranges

A range before an ex command gives the lines: `:3,5d`.

| Address | Line |
|---|---|
| `N` | line N |
| `.` | the cursor line |
| `$` | the last line |
| `'x` | the line of mark x; `'<` `'>` are the last visual selection |
| `/pat/` | the next line that matches |
| `?pat?` | the previous line that matches |
| `+N`, `-N` | N lines after or before (the cursor line, or the address) |

`%` is all lines. `a,b` is from a to b. `a;b` moves to a first, so
`:/fn/;+2d` deletes a matching line and the two after it.

Examples: `:%s/a/b/g`, `:.,$d`, `:'<,'>sort` is `:'<,'>!sort`.

`:` in visual mode starts the line with `'<,'>`. A count before `:` gives
`.,.+N`.
