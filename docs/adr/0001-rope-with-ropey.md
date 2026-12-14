# ADR 0001: Hold text in a rope, with the `ropey` crate

Status: accepted · 2026-12-11

## Context

An editor needs fast inserts and deletes at any position, fast lookups from a line number to a
position, and low memory use for large files. A `String` makes an insert O(n). A gap buffer is
fast near one point, but it is slow when there are several cursors far apart. Helix uses a rope
and has no such problems.

## Decision

Use `ropey` 1.6 (`ropey::Rope`). Do not write our own rope. Version 2 is still a beta, so do not
use it.

All positions are char indices, because `ropey` 1.x indexes by char, and a char index is equal to
an LSP position in the `utf-32` encoding.

Disable the default `unicode_lines` and `cr_lines` features. With them, ropey counts `\r`,
U+0085, U+2028 and other chars as line breaks. In vibi, as in vi, only `\n` ends a line. Keep the
`simd` feature.

## Consequences

- Insert, delete and line lookup are O(log n).
- The rope stores the counts of bytes, chars, UTF-16 units and line breaks in each node, so the
  conversions for LSP and tree-sitter are also O(log n).
- One external crate is in the core text model. All other code uses it only through `core`.
