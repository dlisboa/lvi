# gd: go to the definition

`gd`

Ask the language server for the definition of the symbol under the cursor.
One result: jump there (the old position goes to the jump list). The view
scrolls so that the new line is in the middle, as with |zz|. Several
results: open a picker with a preview. Type to filter, then <CR> to jump
(<C-s> and <C-v> open a split). The quickfix list has them too: use |]q|
and |[q|.

See also: |lsp| |quickfix| |<C-o>|
