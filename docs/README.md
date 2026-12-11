# lvi documentation

These docs are for developers who work on lvi. They explain the parts of lvi that are specific to
this codebase. They do not explain Rust, terminals or vi in general.

## Reading order

1. [architecture.md](architecture.md): the layers and the dependency rule.
2. [rope.md](rope.md): the rope, char indices and changesets, in depth. *(Task 1.2)*
3. [text-model.md](text-model.md): positions, line endings and display width.
4. [keypress-lifecycle.md](keypress-lifecycle.md): one diagram from stdin to the screen. *(Task 1.8)*
5. Walkthroughs: real input, followed step by step through the real code.
   - [walkthroughs/movement-key.md](walkthroughs/movement-key.md): `w` in normal mode. *(Task 1.8)*
   - [walkthroughs/edit-key.md](walkthroughs/edit-key.md): `x` and `ciwfoo<Esc>`. *(Task 1.9)*
   - [walkthroughs/save-to-disk.md](walkthroughs/save-to-disk.md): `:w<CR>`. *(Task 1.11)*
6. [vi-grammar.md](vi-grammar.md): motions, motion kinds, operators and the pending-key machine.
7. [rendering.md](rendering.md): the `Surface`, the frame diff and synchronized output. *(Task 1.6)*
8. [terminal.md](terminal.md): raw mode and every escape sequence lvi writes or reads. *(Task 1.5)*
9. [testing.md](testing.md): the three test layers and the screenshots. *(Task 1.12)*
10. [configuration.md](configuration.md): how to edit `user_config.rs`. *(Task 1.7)*

A page marked with a task number does not exist yet. That task writes it.

## Other pages

- [glossary.md](glossary.md): the terms these docs use. Each term has one meaning.
- [style.md](style.md): the writing rules (STE) and the commit format.
- [adr/](adr/): architecture decision records, one file per decision.
- `reference/`: generated from the code with `cargo xtask docs`. Do not edit by hand. *(Task 1.12)*
