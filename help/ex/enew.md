# :enew: edit a new buffer

`:enew`, `:enew {name}`

Show a new empty buffer in the window. The old buffer stays loaded
(|buffers|).

Without {name} the buffer has no name; `:w {file}` gives it one. With
{name} the buffer has that name and `:w` creates the file. If the file
exists or is open already, the command fails: use |:edit|.

`<Tab>` completes file names.

See also: |:new| |:edit|
