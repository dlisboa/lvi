# :normal: run normal-mode keys

`:[range]norm {keys}`, `:[range]norm! {keys}`

Run {keys} (in key notation: `<Esc>`, `<C-w>`) as normal-mode keys, once,
or on each line of [range] with the cursor at the start of the line. An
unfinished insert mode ends as `<Esc>` would: `:%norm A;` adds `;` to each
line.

vibi has no mappings, so `:normal` and `:normal!` are the same.

See also: |:global| |macros|
