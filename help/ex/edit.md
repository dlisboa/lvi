# :edit: open a file

`:e {file}`, `:e`, `:e!`, `:e#`

Show {file} in the window. An open buffer for that file is reused; a file
that does not exist opens as a new buffer, `[New]`. The old buffer stays
loaded (|buffers|).

`:e` without a file reads the current file again; `:e!` drops unsaved
changes to do it. `:e#` shows the alternate buffer (|<C-^>|).

`<Tab>` completes file names. `~` is the home directory.

See also: |:split| |:buffer|
