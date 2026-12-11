# <C-w>q: close the window

`<C-w>q`, `<C-w>c`

Close the window. The buffer stays loaded. Closing the last window quits,
as |:quit| does, and refuses if the buffer has unsaved changes.

All window keys also work after `<Space>w` (|leader|), and with Ctrl on the
second key where Vim allows it (`<C-w><C-j>`).

See also: |:close| |:quit| |windows|
