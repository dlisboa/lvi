---
tags: !!
---
# !: filter through a shell command

`!{motion}`, `[count]!!`

Open the command line with the lines that {motion} touches as the range:
`!ip` gives `:.,.+4!`. Type a command and press `<CR>` to replace the lines
with its output.

Example: `!ipsort<CR>` sorts the paragraph.

See also: |:!| |shell|
