# gr: the references

`gr`

Ask the language server for the references of the symbol under the cursor,
put them in the quickfix list, go to the first one and list them. Use
|]q| and |[q| to go through them.

In Vim, `gr` is virtual replace; lvi uses it for references (ADR 0007).

See also: |lsp| |quickfix|
