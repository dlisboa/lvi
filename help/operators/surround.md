---
tags: s ss S
---
# s: surround

`s{motion}{char}`, `s{object}{char}`, `ss{char}`, `S{char}`

Add the delimiters of {char} around the text that {motion} or {object}
covers: `saw)` on `foo` gives `(foo)`. `ss` and `S` surround the whole
line, without the indent. A count takes more lines.

After `s`, the which-key popup shows only `a` (around) and `i` (inner).
Other motions work too (`sw"`, `s$'`), but the popup does not show them.

Normal `s` is not the vi substitute key. Use `cl` for that. In visual
mode, `s` surrounds the selection (|v_s|).

See also: |surround|
