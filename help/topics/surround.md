---
tags: ys yss o_s
---
# Surround

    ys{motion}{char}   add delimiters around a motion or text object
    yss{char}          add them around the line (without the indent)
    ds{char}           delete the delimiters around the cursor (|ds|)
    cs{old}{new}       change them (|cs|)
    S{char}            in visual mode, around the selection (|v_S|)

| {char} | Adds |
|---|---|
| `)` `b` | `(text)` |
| `(` | `( text )`: an opening bracket adds spaces |
| `]` `r`, `[` | `[text]`, `[ text ]` |
| `}` `B`, `{` | `{text}`, `{ text }` |
| `>` `a`, `<lt>` | `<lt>text>`, `<lt> text >` |
| `t` | a tag: lvi asks for it, `div class="x"` |
| other | the char on each side: `"text"` |

Examples: `ysiw)` on `foo` gives `(foo)`; `cs"'` on `"hi"` gives `'hi'`;
`ds(` on `( a )` gives `a`.

Each command is one undo step, works at each cursor, and |.| repeats it
(not with a tag).
