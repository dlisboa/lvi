# %: the matching bracket

`%`, `[count]%`

Without a count: find the next bracket `( ) [ ] { }` at or after the
cursor in the line, and move to its pair. Inclusive. A jump.

With a count: move to [count] percent of the file: `50%` is the middle.
Linewise.
