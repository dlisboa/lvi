# :undo: undo tree picker

`:undo`, `:undotree`

Open a picker that shows the undo tree of the buffer. Each change is a
text state with a number, in the order that you made the changes. A change
after |u| starts a new branch; the old branch stays in the tree.

    @ 3  1m ago          the left pane: the tree, newest first
    | * 2  3m ago  saved   `@` the current state, `*` other states
    |/                     `|` and `/` the branches
    * 1  4m ago            `saved` the state of the last write
    * 0  original          the text when the file was read

The right pane shows the text of the selected state. A `▎` marks the
lines that its change changed.

    j  k  <Down>  <Up>     select a state (also `<C-n>`, `<C-p>`)
    g  G  <Home>  <End>    select the newest or the oldest row
    <CR>                   go to the selected state
    <Esc>  q               close; the text does not change

`<CR>` goes to the state as `u` and |<C-r>| would: up the tree to the
common state, then down. After that, |<C-r>| follows the same branch.

Vi's `:u` (undo once) is not a vibi command: use |u|. Type `:undo` in
full to open the picker.

See also: |u| |<C-r>| |g-| |g+|
