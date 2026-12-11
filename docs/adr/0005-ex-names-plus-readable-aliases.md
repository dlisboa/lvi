# ADR 0005: Ex commands have vi names and readable aliases

Status: accepted · 2026-12-11

## Context

The user has vi muscle memory for `:w`, `:vsp` and `:s`. Helix uses long names, for example
`:write-quit` and `:buffer-close`, which are easier to read and to find.

## Decision

Each ex command has a vi name, a minimum abbreviation and a list of readable aliases:

```rust
ExCommand { name: "vsplit", abbrev: "vs", aliases: &["vertical-split"], .. }
```

An input matches a command if:

1. the input is equal to an alias, or
2. `abbrev` is a prefix of the input, and the input is a prefix of `name`.

So `:vs`, `:vsp`, `:vsplit` and `:vertical-split` all match. `:v` does not match `vsplit`.

## Consequences

- Both styles work, and the completion popup can show the readable name with its doc.
- The rule is simple and testable. It does not try to copy each vi special case.
- `docs/reference/ex-commands.md` is generated from the table.
