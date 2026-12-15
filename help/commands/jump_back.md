# <C-o>: older position in the jump list

`[count]<C-o>`

Go back [count] positions in the jump list. A jump is a motion that can go
far: `G`, `gg`, `/`, `n`, `%`, `'a`, `gd`, `:42`. A change of buffer or
help page is a jump too: `:e`, `:b`, `:bn`, `<C-^>`, a picker, `:help` and
`<C-]>`. Then `<C-o>` shows the old buffer or help page again.

In insert mode, `<C-o>` runs one normal-mode command instead (|insert|).

See also: |<C-i>| |jumplist| |marks|
