---
tags: i( a( i) a) ib ab i[ a[ i] a] i{ a{ i} a} iB aB i< a< i> a>
---
# i(, a( and the other bracket objects

`i(` `a(` (also `i)` `ib`), `i[` `a[` (also `i]`), `i{` `a{` (also `i}`
`iB`), `i<lt>` `a<lt>` (also `i>`)

- `i(`: the text between the innermost `(` `)` around the cursor.
- `a(`: the same with the brackets.

If the cursor is not inside a pair, the next pair on the line is used:
`ci(` on `foo(bar)` changes `bar`. A [count] takes an outer pair: `d2i(`.
In a block of lines, `i{` is the lines between the brackets.

See also: |%| |text-objects|
