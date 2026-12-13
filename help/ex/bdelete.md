# :bdelete: delete a buffer

`:bd`, `:bd {N}`, `:bd!`

Unload the current buffer, or buffer {N} (the number in |:ls|). The windows
that showed it show another buffer. If the buffer has unsaved changes,
`:bd` refuses; `:bd!` drops them.

Example: `:ls` shows `  3  h + "notes.md" line 1`; `:bd! 3` drops
that buffer and its changes.

See also: |:bwipeout| |:ls| |buffers|
