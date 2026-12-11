# Marks and the jump list

|m|        set a mark: `ma` (in this buffer), `mA` (an uppercase mark)
|'| |`|    go to the line or the exact position of a mark

| Mark | Position |
|---|---|
| `a` - `z` | set with `m` |
| `'` | before the last jump |
| `.` | the last change |
| `<` `>` | the start and end of the last visual selection |

A mark follows its text when lines change above it.

## The jump list

A jump is a motion that can go far: |G| |gg| |%| |/| |n| |'| |H| |gd| and
`:42`. Each jump saves the old position.

|<C-o>|    go back in the jump list
|<C-i>|    go forward (`<Tab>` is the same key)
