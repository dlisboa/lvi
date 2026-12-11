# x: delete chars

`["x][count]x`

Delete [count] chars from the cursor to the right, into register `x` or the
unnamed register. It stops at the end of the line. The same as `dl`.

With several cursors, each cursor deletes its chars (|multicursor|).

See also: |X| |d| |s| |registers|
