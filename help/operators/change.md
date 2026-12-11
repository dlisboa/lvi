---
tags: cc
---
# c: change

`["x]c{motion}`, `["x][count]cc`

Delete the text that {motion} moves over, then start insert mode. `cc`
changes [count] whole lines and keeps the indent. `cw` acts as `ce`.

Example: `ci"` changes the text in quotes.

See also: |C| |s| |operators|
