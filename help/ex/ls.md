# :ls: list the buffers

`:ls`

List the buffers, one per line: the number, the flags, the name and the
cursor line.

- `%`: the buffer of the current window
- `#`: the alternate buffer
- `a`: shown in a window; `h`: hidden (loaded, in no window)
- `+`: unsaved changes

Example: `  2 #h + "notes.md" line 4`

Press any key to close the list.

See also: |:buffer| |buffers|
