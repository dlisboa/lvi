# <C-s>: write the buffer

`<C-s>`

Write the buffer to its file. The same as |:write|. It works in normal
and in insert mode; in insert mode you stay in insert mode. A buffer
without a name fails with E32, as `:w` does.

Your terminal must pass Ctrl-S to vibi. vibi turns off the flow control
that uses it.

See also: |:write|
