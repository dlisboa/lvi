# ADR 0010: unicode-segmentation for extended grapheme clusters

## Status

Accepted

## Context

`core` stores cursor positions as Unicode scalar (`char`) indices. A
single visual character can span multiple scalar values:

- base character plus combining marks (`e` + U+0301);
- emoji ZWJ sequences (a family emoji is 7 scalar values);
- flag emoji (two regional indicator scalar values).

Moving by one scalar value leaves the cursor inside a cluster, splits
emoji on `x`, and miscomputes display columns.

## Decision

Add `unicode-segmentation` (approved in spec §4) and wrap it in
`src/core/grapheme.rs` (`next_grapheme`, `prev_grapheme`,
`grapheme_start`, `grapheme_width`).

`h`, `l`, `x`, `clamp_normal`, `core::width` and `ui::editor_view` step
and render by extended grapheme cluster.

## Consequences

- `unicode-segmentation` has zero transitive dependencies and adds ~30 KB
  to the release binary.
- Multi-codepoint emoji and combining accents move, delete and render as
  single units.
