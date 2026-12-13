# Surround

Code: `src/core/surround.rs` (delimiters), `src/commands/surround.rs` (commands),
`src/input/pending.rs` (`Pending::surround`).

| Keys | Action |
|---|---|
| `s{motion}{c}`, `s{object}{c}` | Add the delimiters of `c` around the range: `saw)`. |
| `ss{c}`, `S{c}` | Add them around the line, without the indent. A count takes more lines. |
| `ys{motion}{c}`, `yss{c}` | The same as `s` and `ss`. |
| `ds{c}` | Delete the innermost delimiters of `c` around the cursor. |
| `cs{old}{new}` | Change the delimiters of `old` to the delimiters of `new`. |
| `S{c}` (visual) | Add the delimiters around the selection. |

## The chars

| Char | Adds | Finds |
|---|---|---|
| `)` `b` | `(foo)` | the innermost `( )` |
| `(` | `( foo )` | the innermost `( )` and the blanks inside it |
| `]` `r`, `[` | as `)`, `(` | `[ ]` |
| `}` `B`, `{` | as `)`, `(` | `{ }` |
| `>` `a`, `<` | as `)`, `(` | `< >` |
| `t` | a tag from the prompt: `div class="x"` gives `<div class="x">` and `</div>` | the innermost tag pair |
| `"` `'` `` ` `` | the quote on each side | the quotes around the cursor, on its line |
| other | the char on each side | nothing: `ds` fails |

A charwise range drops its trailing white space first, so `ysw*` on `foo bar` gives `*foo* bar`.

## How the keys resolve

`s` is the operator `Operator::Surround` in normal mode (it replaces the vi substitute key), and
`S` is `Action::Surround` with no operator, which runs the line form. `y`, `d` and `c` are also
operators. In the operator-pending map, `s` is `Action::Surround`, and
`Pending::surround` decides by the pending operator:

```
y  s           operator := Surround, wait for a motion
y  s  iw       Resolution::OperatorObject(Surround, word)  → held: wait for one char
y  s  iw  )    Run, char_arg = ')'
y  s  s  "     Run OperatorLine(Surround), char_arg = '"'
d  s  )        Run Command(delete_surround), char_arg = ')'
c  s  "  )     Run Command(change_surround), char_arg = '"', char_arg2 = ')'
```

`commands::execute` copies `char_arg` to `Editor::op_char`, where the surround operator reads it.
Because the char is in the `Resolved` command, `.` repeats the surround with the same char.

## Edits

Each command builds one changeset for all cursors (`multi_ops::apply`), so it is one undo step.
`ds` and `cs` look up the delimiters at each cursor, sort them and drop duplicates. If one cursor
has no delimiters, nothing changes. The cursors go to the start of each open delimiter.

## The tag prompt

With `t`, the command stores its ranges in `Editor::surround_request` and opens the command line
with the prefix `<`. `<CR>` calls `surround::submit_tag`; `<Esc>` drops the request. The prompt has
no history. `.` does not repeat a tag surround (see [known-issues.md](known-issues.md)).
