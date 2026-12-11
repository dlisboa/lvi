# lvi

A terminal editor that **moves like vi** and **feels like Helix**. Written in Rust, for macOS.

- vi grammar: `[count][operator][count]motion`, modes, registers, `.`, macros, ex commands (`:w`, `:s`, `:vsp`, `:!`).
- Neovim window model: `:sp`, `:vsp`, `Ctrl-w`.
- Built in, as in Helix: LSP, surround, which-key, multiple cursors, `Alt-o`/`Alt-i` selection widening, and a good default UI.
- Configuration is Rust code: edit `src/config/user_config.rs` and rebuild.

Status: Phase 1 in progress. See `docs/superpowers/plans/2026-12-11-lvi.md`.

## Build and run

```sh
cargo build --release
./target/release/lvi FILE
```

## Develop

```sh
cargo xtask check   # format check, clippy, tests
```

Start with `docs/README.md`.
