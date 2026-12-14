# <Space>f: find files

`<Space>f`, |:find-file|

Open a fuzzy picker for the files of the project root. Type to filter,
`<C-n>`/`<C-p>`
to move, `<CR>` to open, `<C-s>` to split, `<C-v>` for a vertical split,
`<Esc>` to close.

`<Right>` and `<Left>` scroll the list sideways, to read a long entry.
The right pane shows the file with line numbers, and underlines the
line of the entry.

The list loads in the background, so the picker opens at once in a
large tree. The files show as they arrive, and you can type, move and
open a file while the list loads. A `+` after the count (`12/3400+`)
tells that the list still loads. `<C-c>` stops the listing: the files
that are loaded stay, and typing filters only them. `<Esc>` also stops
it.

The list comes from `rg --files` if `rg` is installed (it skips hidden
files and the files that `.gitignore` names), else from `git ls-files`
in a git repository, else from a walk that skips hidden directories.
All skip `node_modules`, `target`, `Library`, `.Trash` and `.cache`.
The listing stops at 100000 files. The filter sees all loaded files,
but the picker keeps and shows only the best 200 matches.

Each file has its own project root, and the picker lists the root of
the file in the focused window. The root is the nearest directory
above the file that holds `.git`, or whose parent is a `.config`
directory (`~/.config/nvim/after/ftplugin/c.vim` gives
`~/.config/nvim`). Without a match, it is the working directory at the
time the file opened. vibi finds the root once, when it opens the file.
|:cd| changes the working directory only, not the root of a file. A
buffer with no file uses the same walk from the working directory.
The list shows paths from the root.

See also: |leader| |:find-file| |<Space>b| |:cd|
