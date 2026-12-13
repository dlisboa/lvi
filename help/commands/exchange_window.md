# <C-w>x: exchange windows

`<C-w>x`

Exchange this window with the window that had the focus before (the one
`<C-w>p` goes to). Each place keeps its size. The cursor stays at the same
place on the screen, so it is now in the other window. `<C-w>x` again
puts them back.

Nothing happens if there is no window from before.

All window keys also work after `<Space>w` (|leader|), and with Ctrl on the
second key where Vim allows it (`<C-w><C-j>`).

See also: |<C-w>p| |windows|
