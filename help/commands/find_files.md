# <Space>f: find files

`<Space>f`, |:find-file|

Open a fuzzy picker for the files of the project root. Type to filter,
`<C-n>`/`<C-p>`
to move, `<CR>` to open, `<C-s>` to split, `<C-v>` for a vertical split,
`<Esc>` to close.

`<Right>` and `<Left>` scroll the list sideways, to read a long entry.
The right pane shows the file with line numbers, and underlines the
line of the entry.

Each file has its own project root, and the picker lists the root of
the file in the focused window. The root is the nearest directory
above the file that holds `.git`, or whose parent is a `.config`
directory (`~/.config/nvim/after/ftplugin/c.vim` gives
`~/.config/nvim`). Without a match, it is the working directory at the
time the file opened. lvi finds the root once, when it opens the file.
|:cd| changes the working directory only, not the root of a file. A
buffer with no file uses the same walk from the working directory.
The list shows paths from the root.

See also: |leader| |:find-file| |<Space>b| |:cd|
