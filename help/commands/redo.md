# <C-r>: redo

`[count]<C-r>`

Redo [count] changes that `u` undid. On a branch point of the undo tree,
redo follows the branch of the last undo, or the newest branch.

In insert mode, `<C-r>{reg}` inserts a register instead (|i_<C-r>|).

See also: |u| |g-| |:undo|
