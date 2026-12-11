# .: repeat the last change

`[count].`

Repeat the last change at the cursor. A new [count] replaces the count of
the change: after `d3w`, `2.` deletes two words. A change that started
insert mode repeats the typed text too: after `ciwfoo<Esc>`, `.` changes
the next word to `foo`.

`.` works with several cursors and with surround (`ysiw)`). It does not
repeat a surround with a tag.

See also: |macros| |u|
