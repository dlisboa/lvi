---
tags: word WORD
---
# w, W: the next word

`[count]w`, `[count]W`

Move to the start of the [count]th next word. Exclusive.

- A **word** is a run of letters, digits and `_`, or a run of other
  non-blank chars. `foo.bar` is three words.
- A **WORD** (`W`) is a run of non-blank chars. `foo.bar` is one WORD.

An empty line is a word. `cw` acts as `ce`: it does not change the blanks
after the word.

See also: |b| |e| |iw| |motions|
