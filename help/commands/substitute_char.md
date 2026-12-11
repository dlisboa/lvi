# s: substitute chars

`["x][count]s`

Delete [count] chars under and after the cursor, then start insert mode.
The same as `cl`.

In visual mode, `s` changes the selection (|v_c|). After `y`, `d` or `c`,
`s` starts a surround command (|surround|).

See also: |c| |x|
