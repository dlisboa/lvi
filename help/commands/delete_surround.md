---
tags: ds
---
# ds: delete delimiters

`ds{char}`

Delete the innermost delimiters of {char} around the cursor: `ds"` on
`say "hi"` gives `say hi`. With an opening bracket, `ds(` also deletes
the blanks inside. `dst` deletes a tag pair. If there are no delimiters,
nothing changes.

See also: |surround|
