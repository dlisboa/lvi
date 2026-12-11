# :help: the help

`:h`, `:h {tag}`

Show the help for {tag} in the help window. Without {tag}, show the index
of the help. The help window is reused; close it with `:q`.

{tag} can be:

- an ex command: `:h :bd`, or `:h bd`
- a key in normal mode: `:h dd`, `:h <C-w>s`
- a key in another mode, with a prefix: `:h v_S` (visual), `:h i_<C-r>`
  (insert), `:h o_iw` (after an operator)
- an option: `:h 'tabstop'`, or `:h ts`
- a topic: `:h motions`, `:h lsp`
- a command-line flag: `:h --health`

A tag that does not match exactly finds the shortest tag that starts with
it. In the help window, |<C-]>| follows the link under the cursor.

See also: |help|
