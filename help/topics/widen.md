# Widen and narrow

|<A-o>|     select the next larger text object
|v_<A-i>|   go back one step

In a file with a grammar, each step is the next larger node of the
syntax tree: `b`, then `b * 2`, then `a + b * 2`, the statement, the block,
the function. Without a grammar, the steps are text objects: word, word
with blanks, quoted text, the quotes, each bracket pair from the
innermost out, the paragraph, the whole file. A step that gives the same
text as the one before is skipped.
Each cursor has its own steps.

Example: in `f("abc d")` with the cursor on `b`, `<A-o>` four times
selects `"abc d"`, and `d` deletes it.
