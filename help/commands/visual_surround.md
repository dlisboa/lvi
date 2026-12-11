# S in visual mode: surround the selection

`S{char}`

Add the delimiters of {char} around the selection: `veS)` gives `(word)`.
A linewise selection gets them around its text, without the indent.
`S(` adds spaces inside: `( word )`. `St` asks for a tag.

See also: |surround|
