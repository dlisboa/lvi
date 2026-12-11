# The vi grammar

A vi command has this form:

```
["register] [count] operator [count] motion      d3w   "a2yy
            [count] motion                       3w    G
            [count] command                      x     p
```

This page describes the parts in lvi:

1. [Motions](#1-motions): where the cursor goes.
2. [Pending keys](#2-pending-keys): how keys become a command.
3. [Operators](#3-operators): how an operator uses a motion.

## 1. Motions

Code: `src/core/motion.rs` and its submodules `line.rs`, `word.rs` and `find.rs`.

A motion is a pure function:

```rust
pub fn apply_motion(text: &Rope, cursor: &Cursor, motion: Motion, count: Option<usize>, ctx: &MotionCtx)
    -> Option<MotionResult>
```

- `count` is `None` if the user typed no count. Most motions then use 1. `G`, `gg` and `%` act
  differently with and without a count, so the count is an `Option`.
- `MotionCtx` holds the editor state that some motions need: `tab_width` (for `j` and `k`) and
  `last_find` (for `;` and `,`).
- The result is `None` if the motion cannot move at all. Vi then does nothing, and a pending operator is cancelled. With a
  count, a motion goes as far as it can: `100j` near the end of the file goes to the last line.

### Motion kinds

A motion does two jobs. Alone, it moves the cursor. After an operator, it gives the other end of
the text that the operator uses. `MotionResult::kind` tells the operator how to use that end:

| Kind | The operator uses | Example: cursor on `b` of `abc def` |
|---|---|---|
| `Exclusive` | the chars from the cursor up to the result, without the result | `dw` deletes `bc ` |
| `Inclusive` | the chars from the cursor up to the result, with the result | `de` deletes `bc` |
| `Linewise` | all lines from the cursor line to the result line | `dj` deletes two whole lines |

Task 1.9 adds the vi special cases for operators, for example `cw` that acts as `ce`.

### Raw positions and `clamp_normal`

In normal mode the cursor is always on a char, never on a line ending. But `dl` on the last char
must delete it, and `dw` on the last word must delete to the end. Thus `l` and `w` can return
the position of a line ending or of the end of the text. The normal-mode command clamps the
result with `core::position::clamp_normal`. `j`, `k` and `$` clamp their result themselves.

### The table

| Key | `Motion` | Kind | Notes |
|---|---|---|---|
| `h` | `Left` | Exclusive | Stops at column 0. Fails at column 0. |
| `l` | `Right` | Exclusive | Can return the line-ending position. Fails at the end of the line. |
| `j` | `Down` | Linewise | Keeps the display column (`want_col`). Fails on the last line. |
| `k` | `Up` | Linewise | As `j`. Fails on the first line. |
| `w` | `WordStart { big: false }` | Exclusive | Stops at empty lines. On the last word, goes to the end of the text. |
| `W` | `WordStart { big: true }` | Exclusive | A big word is a run of non-blank chars. |
| `e` | `WordEnd { big: false }` | Inclusive | Moves at least one char. Skips empty lines. |
| `E` | `WordEnd { big: true }` | Inclusive | |
| `b` | `WordBack { big: false }` | Exclusive | Stops at empty lines. Fails at the start of the text. |
| `B` | `WordBack { big: true }` | Exclusive | |
| `0` | `LineStart` | Exclusive | |
| `^` | `FirstNonBlank` | Exclusive | On a line of blanks: the last char. |
| `$` | `LineEnd` | Inclusive | With count N: N − 1 lines down. Sets `want_col` to `usize::MAX`. |
| `gg` | `FileStart` | Linewise | Line 1, or line N with a count. Goes to the first non-blank char. |
| `G` | `FileEnd` | Linewise | The last line, or line N with a count. Goes to the first non-blank char. |
| `f{c}` | `FindChar(CharSearch { forward: true, till: false })` | Inclusive | Current line only. |
| `t{c}` | `FindChar(… forward: true, till: true)` | Inclusive | One char before the match. |
| `F{c}` | `FindChar(… forward: false, till: false)` | Exclusive | Backward searches are exclusive, as in vi. |
| `T{c}` | `FindChar(… forward: false, till: true)` | Exclusive | One char after the match. |
| `;` | `RepeatFind { reverse: false }` | as the search | After `t`/`T`, skips an adjacent match. |
| `,` | `RepeatFind { reverse: true }` | as the search | The opposite direction. |
| `%` | `MatchPair` | Inclusive | The first `( ) [ ] { }` at or after the cursor on the line, then its match. |
| `N%` | `MatchPair` with a count | Linewise | The line at N percent of the file. |

### Words

`core::chars::char_class` puts each char in one class: `Space`, `Eol`, `Word` or `Punct`. A small
word is a run of `Word` chars or a run of `Punct` chars. For a big word, `Punct` is in the `Word`
class. Examples with the cursor at `|`:

| Before | Key | After |
|---|---|---|
| `\|foo.bar` | `w` | `foo\|.bar` |
| `\|foo.bar baz` | `W` | `foo.bar \|baz` |
| `fo\|o⏎⏎bar` | `w` | `foo⏎\|⏎bar`: the empty line is a word |
| `fo\|o⏎⏎bar` | `e` | `foo⏎⏎ba\|r`: `e` skips the empty line |
| `foo b\|ar` | `w` | `foo bar\|`: the end of the text |

### Vertical motions and `want_col`

`j` and `k` keep a **display column**, not a char column. The first `j` or `k` stores the display
column of the cursor in `Cursor::want_col`. The next `j` or `k` uses the stored value. Thus a
short line between two long lines does not move the cursor to the left:

```
abc|d          want_col = 3
x|             line too short: the cursor goes to the last char, want_col stays 3
abc|d          back in column 3
```

A tab and a wide char use more than one cell. `char_col_at_display` rounds down to the start of a
char, so on `日本語` a display column of 3 puts the cursor on `本`. Each horizontal motion clears
`want_col`. `$` sets it to `usize::MAX`, so `j` after `$` goes to the end of each line.

### The test table

`tests/motions.rs` holds one table test for each motion. A case is the text with a `|` cursor,
the motion, the count, and the expected text:

```rust
case("fo|o\n\nbar", W, None, "foo\n|\nbar");
fails("|foo", B);
```

`empty_and_eof_edge_cases` runs each motion on `""`, `"\n"` and `"\n\n"`, with and without a count,
and checks that nothing panics.

## 2. Pending keys

Code: `src/input/pending.rs`, `src/input/keymap.rs`, `src/input/default_keys.rs`.

A vi command can take several keys: `"a2d3w`. `Pending` receives one key at a time and returns a
`Step`:

| `Step` | Meaning |
|---|---|
| `Wait` | The keys so far are a prefix. Wait for the next key. |
| `Run(Resolved)` | The keys form a complete command. |
| `Cancel` | The keys form no command. They are dropped. |

After `Run` or `Cancel`, `Pending` goes back to idle.

### Keymaps

Each mode has a `Keymap`: a trie of key sequences. A leaf holds an `Action`. A group holds the
keys that can follow a prefix, and a label for which-key (Phase 2).

```
normal map
├─ w ─── Motion(WordStart)        ├─ d ─── Operator(Delete)
├─ 0 ─── Motion(LineStart)        ├─ f ─── AwaitChar(Find { forward: true, till: false })
├─ <Esc> Command(collapse_cursors) └─ g    group "goto"
                                           └─ g ─── Motion(FileStart)
```

| `Action` | Example | What `Pending` does |
|---|---|---|
| `Motion(m)` | `w` | Run it. After an operator, run the operator with it. |
| `Operator(op)` | `d` | Store it and wait for a motion. Use the `operator_pending` map from now. |
| `AwaitChar(target)` | `f` | Wait for one more key, a plain char. |
| `Command(c)` | `<Esc>` | Run it. After an operator, cancel: vi has no `d` + `x`. |

Normal mode and operator-pending mode share the motion bindings (`bind_motions`). Text objects
(Phase 2) are bound only in the operator-pending and visual maps.

### The state machine

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Count: digit 1-9
  Count --> Count: digit 0-9
  Idle --> Register: "
  Register --> Idle: char (stored)
  Idle --> OperatorPending: operator
  Count --> OperatorPending: operator
  OperatorPending --> OpCount: digit 1-9
  OpCount --> OpCount: digit 0-9
  Idle --> AwaitChar: f t F T
  OperatorPending --> AwaitChar: f t F T
  AwaitChar --> Run: plain char
  Idle --> Run: motion or command
  Count --> Run: motion or command
  OperatorPending --> Run: motion, or the same operator again (dd)
  OpCount --> Run: motion
  Run --> [*]
```

`Esc` cancels from every state but `Idle`. An unknown key cancels from every state.

### Rules

- **`0` is a digit or a motion.** At the start of a count, `0` is the motion `LineStart`. After a
  digit, it is a digit: `10j`.
- **Counts multiply.** The count before the operator and the count after it multiply: `2d3w` is
  the same as `d6w`. With no count at all, `Resolved::count` is `None`, which `G` needs.
- **Counts saturate** at `MAX_COUNT` (999 999). A larger typed count becomes 999 999. Then a
  command that repeats its work cannot use too much memory.
- **The same operator twice is linewise.** `dd`, `yy` and `cc` give `Resolution::OperatorLine`.
  `Pending` checks this when the operator-pending map has no match: if the keys are the keys of the
  pending operator, the result is linewise. This also works for two-key operators such as `gU`
  (Phase 2).
- **A register comes first.** `"a` is accepted only before a count and before an operator, as in vi.

### Trace: `2d3w`

| Key | State after the key | `Step` |
|---|---|---|
| `2` | `count = 2` | `Wait` |
| `d` | `operator = Delete`, `op_keys = [d]` | `Wait` |
| `3` | `op_count = 3` | `Wait` |
| `w` | lookup in `operator_pending`: `Motion(WordStart)` | `Run(Resolved { count: Some(6), what: OperatorMotion(Delete, WordStart) })` |

### Trace: `dd`

| Key | State after the key | `Step` |
|---|---|---|
| `d` | `operator = Delete`, `op_keys = [d]` | `Wait` |
| `d` | `operator_pending` has no `d`. The normal map gives `Operator(Delete)`, and `[d] == op_keys`. | `Run(… OperatorLine(Delete))` |

`commands::execute` then runs the result: a motion moves the cursors
(`commands::motions::move_cursors`), and an operator changes the text (§3). The walkthrough
[movement-key.md](walkthroughs/movement-key.md) follows one key through all of it.

## 3. Operators

Code: `src/commands/operators.rs`, `src/commands/edit.rs`, `src/editor/register.rs`.

An operator runs in two steps:

1. **Range.** `motion_range` turns the cursor position and a `MotionResult` into an `OpRange {
   start, end, linewise }`. The vi special cases are all in this step.
2. **Action.** `run_operator` stores the text in the register, then yanks, deletes or changes the
   range.

| Operator | Action | Cursor after |
|---|---|---|
| `y` | Store the text. | The start of the range. For lines that start on the cursor line, the cursor stays. |
| `d` | Store and delete. A linewise delete of the last line also deletes the line break before it. | Charwise: the start, clamped to a char. Linewise: the first non-blank char. |
| `c` | Store, delete and enter insert mode, in **one undo step** with the typed text. A linewise change keeps the indent of the first line. | The start of the range, in insert mode. |

### Ranges for each motion kind

The examples use `abc def` with the cursor on `b`:

| Kind | Range | Example |
|---|---|---|
| Exclusive | `[min, max)` | `dw`: `b` to before `d`. Deletes `bc `. |
| Inclusive | `[min, max + 1)` | `de`: `b` to `c` with `c`. Deletes `bc`. |
| Linewise | from the start of the first line to after the line break of the last line | `dj`: two whole lines. |

### Special cases

| Case | Rule | Example (cursor at `\|`) |
|---|---|---|
| `cw` is `ce` | On a non-blank char, `cw` changes to the end of the word, not to the next word. On the last char of a word, it changes only that char. | `foo \|bar baz` + `cw` → `foo \| baz` |
| `dw` at the end of a line | If `w` goes to the first word of a later line (after its indent), the range stops at the end of the line before it. | `foo \|bar⏎baz` + `dw` → `foo\| ⏎baz` |
| Exclusive end at column 0 | For other exclusive motions, an end at column 0 of a later line moves to the end of the line before it. If the start is at or before the first non-blank char, the range becomes linewise (`:h exclusive-linewise`). | |
| Last line, linewise | `dd` on the last line also deletes the line break before it, so no empty line stays. | `a⏎\|b` + `dd` → `\|a` |
| A failed motion | The operator is cancelled. Nothing changes. | `dfz` without a `z` |

### Short forms

`src/commands/edit.rs` defines the vi short forms with the same functions:

| Key | Same as | Key | Same as |
|---|---|---|---|
| `x` | `dl` | `X` | `dh` |
| `D` | `d$` | `C` | `c$` |
| `s` | `cl` | `Y` | `yy` |

Other edit commands: `r{c}` (replace count chars, fails if the line is too short), `p` and `P`
(paste after or before; whole lines go below or above the line), `J` (join with one space; no
space before `)`, after a space, or for an empty line), `u` and `<C-r>` (undo and redo, with a
count).

### Registers

Phase 1 has only the unnamed register. A yank, a delete and a change all store their text there.
A linewise yank always ends with `\n`, so `p` knows to paste below the line. Phase 2 adds the
named, numbered, black-hole and clipboard registers.

[walkthroughs/edit-key.md](walkthroughs/edit-key.md) follows `x` and `cw` through the code.
