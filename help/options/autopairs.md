# 'autopairs': insert closing brackets and quotes

`'autopairs'` `'ap'`, on/off, default on

In insert mode, typing `(` `[` `{` `"` `'` or a backtick also inserts the
closing char. The cursor stays between the two: `foo()` with the cursor
before the `)`.

An opening char makes a pair only if the next char is the end of the
line, a blank or a closing bracket. `'` after a word (an apostrophe), or
after `<` or `&` (a Rust lifetime), is a single char.

Typing the closing char while the pair is open on the line moves the
cursor behind the closing char, over any text between. In `foo(a b)`
with the cursor after `a`, typing `)` puts the cursor after the `)`.
Inside a string, typing the quote moves behind the closing quote. A
char after a backslash is text, for every pair: `\"` does not close the
string, and `\)` does not close a `(`. Typing `\(` inserts one `(`. Each
cursor decides for itself.

|i_<BS>| between an empty pair deletes both chars.

Change it with `:set ap` (|:set|) or in `user_config.rs` (|config|).

See also: |options| |insert|
