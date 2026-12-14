# :bwipeout: wipe out a buffer

`:bw`, `:bw {N}`, `:bw!`

The same as |:bdelete|: vibi has no unlisted buffers, so deleting a buffer
and wiping it out are one action. Unload the current buffer, or buffer {N}
(the number in |:ls|). If the buffer has unsaved changes, `:bw` refuses;
`:bw!` drops them.

See also: |:bdelete| |:ls| |buffers|
