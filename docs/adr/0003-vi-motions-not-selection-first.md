# ADR 0003: Use vi motions, not "selection first"

Status: accepted · 2026-12-11

## Context

In Helix, a motion selects text, and the command comes after the selection (`wd`). In vi, the
operator comes first and the motion gives its range (`dw`). The user has vi muscle memory and
prefers the vi model.

## Decision

The cursor is a point. A motion moves the point and selects nothing. An operator waits for a
motion or a text object. A selection exists only in the visual modes (`v`, `V`, `Ctrl-v`) and
after `Alt-o`. If vi and Helix use the same key for different things, vi wins.

The cursor type is `Cursor { pos, anchor: Option<usize>, want_col }`. `anchor` is `Some` only in
the visual modes.

## Consequences

- Helix features need keys that vi does not use, or keys from well-known Neovim plugins
  (vim-surround, vim-visual-multi).
- Multiple cursors still work: each cursor is a point, and each command runs at each cursor.
