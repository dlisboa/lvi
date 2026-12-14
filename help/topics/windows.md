# Windows

A window shows a buffer. Several windows can show the same buffer; each
has its own cursor and scroll.

|<C-w>s| |:split|     split, the new window below
|<C-w>v| |:vsplit|    split, the new window on the right
|<C-w>n| |:new|       a new window with an empty buffer
|<C-w>q| |:close|     close the window
|<C-w>o| |:only|      close the others
|<C-w>w| |<C-w>W| |<C-w>p|       the next, previous, last window
|<C-w>x|              exchange with the last window
|<C-w>h| |<C-w>j| |<C-w>k| |<C-w>l|   the window on that side
|<C-w>H| |<C-w>J| |<C-w>K| |<C-w>L|   move the window to that edge
|<C-w>=| |<C-w>+| |<C-w>-| |<C-w>>| |<C-w><lt>|   sizes
|<C-w>_| |<C-w><bar>|   the largest size
|-O| |-o|             at start, one window per file (|cli|)

Each `<C-w>` key also works with Ctrl on the second key, and after
`<Space>w` (|leader|).
