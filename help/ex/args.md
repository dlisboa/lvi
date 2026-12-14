# :args: the argument list

`:args`, `:args {file ...}`

The argument list holds the files of the command line (`vibi a.rs b.rs`,
|cli|) or of the last `:args {file ...}`.

With files, make them the argument list. Open each file as a buffer
(|buffers|) and show the first one in the window. A file that does not
exist opens as a new buffer. If a file cannot be read, the error shows,
but the other files open. Separate the names with spaces; `~/` at the
start of a name is the home directory. There is no glob expansion.

Without files, show the list. The file of the current buffer is in
brackets:

    a.rs [b.rs] c.rs

`<Tab>` completes file names.

See also: |:edit| |:ls|
