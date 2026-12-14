# <Space>f: find files

`<Space>f`, |:find-file|

Open a fuzzy picker for the files of the project root. Type to filter,
`<C-n>`/`<C-p>`
to move, `<CR>` to open, `<C-s>` to split, `<C-v>` for a vertical split,
`<Esc>` to close.

`<Right>` and `<Left>` scroll the list sideways, to read a long entry.
The right pane shows the file with line numbers, and underlines the
line of the entry.

The project root is the nearest directory above the file that lvi
started with that holds `.git`, or whose parent is a `.config`
directory (`~/.config/nvim/lua/x.lua` gives `~/.config/nvim`). Without
a match, it is the working directory. Opening another file does not
change it. |:cd| sets it. The list shows paths from the root.

See also: |leader| |:find-file| |<Space>b| |:cd|
