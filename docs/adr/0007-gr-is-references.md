# ADR 0007: `gr` goes to the references

## Context

The LSP commands need short keys. The goto commands use the `g` group: `gd` (definition), `gD`
(declaration), `gy` (type definition). References need a key too. Helix, Neovim 0.11 (`grr`) and
most editors with vi keys use `gr` or a key under it.

In Vim, `gr{char}` is "virtual replace one char": it replaces the screen cell, not the char. It is
rarely used, and vibi has no virtual replace mode.

`gi` (implementation in Helix) is a different case. In Vim, `gi` is "insert at the last insert
position", and many users know it, so vibi keeps it.

## Decision

- `gr` lists the references (`textDocument/references`). This is the one deliberate change to a
  vi key in vibi.
- Implementation goes on `gI`, because `gi` stays vi's.
- `gR` (virtual replace mode) stays unbound.

## Consequences

- A Vim user who types `gra` to replace one char gets the references list, then `a` (append).
- The which-key popup for `g` lists `gr` as "List the references in the quickfix list (gr)".
