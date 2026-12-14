# 'mouse': use the mouse

`'mouse'`, on/off, default on

Click to put the cursor in a window and give it the focus. Drag to
select text (visual mode). Turn the wheel to scroll the window under
the pointer. A click in insert mode keeps insert mode.

The terminal sends the mouse to vibi, so its own text selection needs
Shift: hold Shift and drag. Turn the option off to give the mouse back
to the terminal.

Change it with `:set mouse` (|:set|) or in `user_config.rs` (|config|).

See also: |options| |visual|
