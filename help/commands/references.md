# gr: the references

`gr`

Ask the language server for the references of the symbol under the cursor.
One reference: jump there. Several: open a picker with the references and
a preview. Type to filter them, then <CR> to jump (<C-s> and <C-v> open a
split). The quickfix list has them too: use |]q| and |[q| to go through
them.

In Vim, `gr` is virtual replace; vibi uses it for references (ADR 0007).

See also: |lsp| |quickfix|
