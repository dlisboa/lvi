# <C-n>: select the word, then the next match

`<C-n>`

In normal mode: select the word under the cursor, in charwise visual
mode. In visual mode: add a selection at the next match of that word (or of
the selected text), after the last selection, with wrap-around. The new
selection is the primary one. An operator then acts on all selections:
`<C-n><C-n>cfoo<Esc>` changes two matches.

See also: |v_<C-x>| |v_<C-p>| |<A-n>| |multicursor|
