# Modes

| Mode | Status line | Enter | Leave |
|---|---|---|---|
| normal | `NOR` | `<Esc>` | |
| insert | `INS` | `i` `a` `o` `c` ... | `<Esc>` |
| visual | `VIS` `V-L` `V-B` | `v` `V` `<C-v>` | `<Esc>` |
| replace | `REP` | `R` | `<Esc>` |
| command line | `CMD` | `:` `/` `?` | `<Esc>` or `<CR>` |

In normal mode, keys are commands, motions and operators. They take a
count and a register before them: `"a3yy`.

See also: |i| |v| |R| |:| |insert| |visual|
