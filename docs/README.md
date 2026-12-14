# lvi documentation

These docs are for developers who work on lvi. They explain the parts of lvi that are specific to
this codebase. They do not explain Rust, terminals or vi in general.

## Reading order

1. [architecture.md](architecture.md): the layers and the dependency rule.
2. [rope.md](rope.md): the rope, char indices and changesets, in depth.
3. [text-model.md](text-model.md): positions, line endings and display width.
4. [keypress-lifecycle.md](keypress-lifecycle.md): one diagram from stdin to the screen.
5. Walkthroughs: real input, followed step by step through the real code.
   - [walkthroughs/movement-key.md](walkthroughs/movement-key.md): `w` in normal mode.
   - [walkthroughs/edit-key.md](walkthroughs/edit-key.md): `x` and `cw…<Esc>`.
   - [walkthroughs/save-to-disk.md](walkthroughs/save-to-disk.md): `:w<CR>`.
6. [vi-grammar.md](vi-grammar.md): motions, motion kinds, operators and the pending-key machine.
   [ex.md](ex.md): ex command lines: ranges, `:s`, `:g`, `:normal`, shell commands.
   [windows.md](windows.md): the layout tree, `<C-w>`, several views of one document.
   [multicursor.md](multicursor.md): the cursor keys, the merge rule, operators and registers at several cursors.
   [surround.md](surround.md): `ys`, `ds`, `cs`, visual `S`, and how `Pending` resolves them.
   [widen.md](widen.md): `<A-o>`/`<A-i>`, the text-object ladder, and the `<Space>` leader.
   [lsp.md](lsp.md): JSON, the transport, the client threads, document sync and the LSP commands.
   [agents.md](agents.md): `:ai`, background agent tasks, the task window and files that change on disk.
   [help.md](help.md): `:help`, the packed `help/` pages, tags and lookup, and how to write a page.
   [themes.md](themes.md): dark and light palettes, shades of the terminal background, scopes.
   [syntax.md](syntax.md): tree-sitter parsing, incremental updates and highlighting.
7. [rendering.md](rendering.md): the `Surface`, the frame diff and synchronized output.
8. [terminal.md](terminal.md): raw mode, input decoding and every escape sequence lvi writes or reads.
9. [testing.md](testing.md): the three test layers and the screenshots.
10. [configuration.md](configuration.md): how to edit `user_config.rs`.

A page marked with a task number does not exist yet. That task writes it.

## Other pages

- [glossary.md](glossary.md): the terms these docs use. Each term has one meaning.
- [style.md](style.md): the writing rules (STE) and the commit format.
- [adr/](adr/): architecture decision records, one file per decision.
- [reference/ex-commands.md](reference/ex-commands.md) and [reference/keys.md](reference/keys.md): generated from the code with `cargo xtask docs`. Do not edit by hand.
- [screenshots/](screenshots/README.md): pictures of the real editor, from `cargo xtask gallery`.
- [benchmarks.md](benchmarks.md): size, start-up time and memory.
- [known-issues.md](known-issues.md): known limits and the task that removes each one.
