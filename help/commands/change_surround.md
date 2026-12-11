---
tags: cs
---
# cs: change delimiters

`cs{old}{new}`

Replace the innermost delimiters of {old} around the cursor with the
delimiters of {new}: `cs")` on `"hi"` gives `(hi)`. `cs"(` gives
`( hi )`. `cs"t` asks for a tag.

See also: |surround|
