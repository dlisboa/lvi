---
tags: s ss S
---
# s: surround

`s{motion}{char}`, `s{object}{char}`, `ss{char}`, `S{char}`

Add the delimiters of {char} around the text that {motion} or {object}
covers: `saw)` on `foo` gives `(foo)`. `ss` and `S` surround the whole
line, without the indent. A count takes more lines.

Normal `s` is not the vi substitute key. Use `cl` for that.
`ys` still works as an alias.

See also: |surround|
