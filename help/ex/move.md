# :move: move lines

`:[range]m {address}`

Move the lines of [range] below the line {address}. `0` moves them to the
top.

Example: `:m0` moves the cursor line to the top; `:'<,'>m$` moves the
selected lines to the end.

See also: |ranges| |:copy|
