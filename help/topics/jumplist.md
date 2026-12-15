---
tags: jumps, jump-list, jumplist-rules
---
# The jump list

The jump list remembers where you were before a jump. Use it to go back
and forth between places, files and help pages.

    <C-o>      go back (|<C-o>|)
    <C-i>      go forward; `<Tab>` is the same key (|<C-i>|)
    <Space>j   pick an entry from the list (|<Space>j|)

`[count]<C-o>` and `[count]<C-i>` move [count] entries.

## What is a jump

| Kind | Examples |
|---|---|
| Far motion | |G| |gg| |%| |/| |n| |*| |H| `:42` |
| Mark | |'| |`| |]f| |]d| |gd| |goto_definition| |
| Buffer change | |:edit| |:buffer| |:bnext| |:bprevious| |<C-^>| |
| Picker | |<Space>f| |<Space>b| |<Space>o| |<Space>s| |
| Help | |:help| |<C-]>| |

A small motion (`j`, `w`, `f`) is not a jump. A jump that does not move
the cursor is not recorded: `:e` on the current file, or `gd` that lands
on the same line.

## What an entry holds

An entry holds a buffer and a position in it. For a help page it holds
the page path. `<C-o>` and `<C-i>` use the entry like this:

- The buffer is in a window already: go to that window.
- Else: show the buffer in the current window.
- A help page whose window is gone: show the page again.
- A deleted buffer: skip the entry.

## Rules

- A new jump goes at the end of the list. After `<C-o>`, the newer
  entries stay, as in vim.
- Two jumps in a row from the same line make one entry.
- An entry follows its text when you change lines above it.
- The list keeps 100 entries.
- There is one list for the editor, not one for each window. `<C-o>` in
  a help window can go back to the file window.

See also: |marks| |buffers| |leader| |help|
