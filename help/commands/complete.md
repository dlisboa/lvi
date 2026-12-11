---
tags: i_<C-x><C-o>
---
# <C-x><C-o>: complete with the language server

`<C-x><C-o>` in insert mode

Ask the language server for completions of the word before the cursor and
show them in a menu. The menu also opens by itself when a word reaches two
chars, or after a trigger char of the server (`.`, `::`).

In the menu: `<C-n>`, `<Tab>`, `<Down>` select the next item; `<C-p>`,
`<S-Tab>`, `<Up>` the previous one; `<CR>` accepts; `<Esc>` closes it and
leaves insert mode. Other keys type as usual, and the menu filters by the
typed word.

See also: |lsp|
