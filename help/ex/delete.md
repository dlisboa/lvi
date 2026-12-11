# :delete: delete lines

`:[range]d [x]`

Delete the lines of [range] (the cursor line by default) into register
{x}, or the unnamed register.

Example: `:1,3d a` deletes lines 1 to 3 into register `a`.

See also: |ranges| |dd| |:yank|
