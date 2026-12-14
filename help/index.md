# lvi help

lvi is a terminal editor that moves like vi and feels like Helix. This is
its help. Move as in any buffer; `:q` closes it.

    :help {tag}      show the help for a tag (|:help|)
    <C-]>            follow the link under the cursor

Examples: `:help bd`, `:help dd`, `:help <C-w>s`, `:help v_S`,
`:help 'tabstop'`, `:help lsp`. Read |notation| first: it explains
`[count]`, `{motion}` and the mode prefixes.

## Moving and selecting

|motions|        move the cursor: words, lines, brackets, the file
|search|         `/`, `?`, `n`, `*` and the pattern syntax
|marks|          marks and the jump list
|scrolling|      scroll the view
|text-objects|   `iw`, `i(`, `it` and the others
|visual|         visual modes: `v`, `V`, `<C-v>`
|widen|          `<A-o>` and `<A-i>`: grow and shrink the selection

## Changing text

|operators|      `d`, `c`, `y`, `>` and the others, with a motion
|editing|        `x`, `r`, `J`, `~`, `u`, `.` and other one-key changes
|insert|         insert mode and its keys
|registers|      where yanked and deleted text goes
|macros|         record and play keys: `q`, `@`, `.`
|surround|       `ys`, `ds`, `cs`: add and change delimiters
|multicursor|    several cursors and selections

## Commands, files and windows

|ex|             the command line and the ex commands
|ranges|         line ranges for ex commands: `%`, `'<,'>`, `/pat/`
|buffers|        open files
|windows|        splits
|shell|          shell commands and filters
|options|        `:set` and the options

## Language servers

|lsp|            goto, hover, rename, completion, diagnostics
|agents|         background AI tasks: `:ai`
|quickfix|       the list of locations from `gr`

## lvi itself

|leader|         the `<Space>` keys
|modes|          the modes
|cli|            the command-line flags of `lvi`
|config|         change the defaults in `user_config.rs`
|which-key|      the popup of the next keys
|help|           how this help works, and how to write it
