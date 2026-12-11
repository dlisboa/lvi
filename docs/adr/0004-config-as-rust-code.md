# ADR 0004: Configuration is Rust code

Status: accepted · 2026-12-11

## Context

Neovim uses Lua for configuration, and Helix uses TOML. Both need a parser, a schema and error
messages at runtime. The user wants to edit one Rust file and recompile.

## Decision

`Config::default()` holds the defaults. `src/config/user_config.rs` has one function,
`user_config(&mut Config)`, that changes them. Key bindings refer to command values, for example
`cfg.keys.normal("<C-s>", &cmd::write)`.

## Consequences

- A wrong command name or a wrong option type is a compile error.
- There is no config parser, no config file path and no reload at runtime.
- To change the config, rebuild: `cargo install --path .`.
- Key notation strings (`"<C-s>"`) are checked at start-up, and a test checks each default binding.
