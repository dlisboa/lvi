# :read: insert a file or command output

`:[range]r {file}`, `:[range]r !{cmd}`

Insert the text of {file}, or the output of {cmd}, below the last line of
[range] (the cursor line by default).

Example: `:r !date` inserts the date below the cursor line.

See also: |:!|
