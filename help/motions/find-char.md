# f, F, t, T: find a char in the line

`[count]f{char}`, `[count]F{char}`, `[count]t{char}`, `[count]T{char}`

- `f{char}`: to the [count]th {char} to the right. Inclusive.
- `F{char}`: to the [count]th {char} to the left. Exclusive.
- `t{char}`: to the char before the [count]th {char} to the right.
- `T{char}`: to the char after the [count]th {char} to the left.

The search stays in the line. |;| and |,| repeat it.

Example: `dt)` deletes up to the next `)`.
