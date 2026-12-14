# Shell commands

|:!|        `:!cmd` runs a command; `:%!sort` filters lines through it
|:read|     `:r !cmd` inserts the output of a command
|!|         `!ip` opens `:.,.+N!` for the lines of a motion
|:sh|       `:sh cmd` shows the output of a command in a popup

Commands run with `$SHELL -c` (`/bin/zsh` if it is not set). In a command,
`%` is the path of the current file. A filter that fails does not change
the buffer.
