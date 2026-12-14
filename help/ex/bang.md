# :!: shell commands and filters

`:!{cmd}`, `:[range]!{cmd}`

Without a range: run {cmd} with `$SHELL -c`. In the terminal, vibi leaves
the screen while the command runs, then waits for `<CR>`.

With a range: filter. Send the lines of [range] to {cmd} on its stdin and
replace them with its stdout: `:%!sort`. If {cmd} fails, the lines do not
change and its stderr is the message. A filter is one undo step.

In {cmd}, `%`, `{filepath}`, `{filedir}` and `{filename}` stand for the
current file (quoted); `\%` and `\{` are literal. See |:sh|.

See also: |!| |:read| |:sh| |shell|
