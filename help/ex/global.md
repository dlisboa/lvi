# :global: run a command on matching lines

`:[range]g/{pattern}/{command}`, `:g!/{pattern}/{command}`

Mark each line of [range] (all lines by default) that matches {pattern},
then run the ex {command} on each marked line, with the cursor on it.
`:g!` takes the lines that do not match, as |:vglobal|.

The lines follow edits: `:g/^$/d` deletes all empty lines. The whole `:g`
is one undo step.

Examples:

- `:g/TODO/d`: delete each line with `TODO`.
- `:g/^fn /normal A;`: run normal-mode keys on each match (|:normal|).
- `:g/x/m0`: reverse the order of the matching lines.

See also: |:vglobal| |search|
