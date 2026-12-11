# r: replace chars

`[count]r{char}`

Replace [count] chars from the cursor with {char}. The cursor goes to the
last replaced char. If the line has fewer than [count] chars after the
cursor, nothing changes. `<Esc>` cancels.

With several cursors, each cursor replaces its chars.

See also: |R| |v_r| |~|
