# Search

|/| |?|       search forward or backward
|n| |N|       the next or previous match
|*| |#|       search for the word under the cursor
|:nohlsearch| |<Space>/|   hide the highlight

The matches show while you type the pattern; `<Esc>` goes back to where
you were. A search wraps at the end of the file.

## Patterns

The pattern is a regular expression in the syntax of the Rust `regex`
crate (as Vim's "very magic"), one line at a time:

    .  *  +  ?  |  ( )  [abc]  ^  $  \d  \w  \s  \b  {2,4}

Write `\(` for a literal `(`. lvi adds from vi:

    \< \>    the start and end of a word
    \c       ignore case            \C   match case

Without `\c` or `\C`, a pattern with no uppercase letter ignores case
(smartcase): `/foo` finds `Foo`, `/Foo` does not find `foo`.

The same patterns work in |:substitute| and |:global|.
