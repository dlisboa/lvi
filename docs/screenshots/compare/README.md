# Side-by-side comparison: vibi vs Helix

Both captures open `tests/fixtures/sample.rs` at `76x18` with cursor on line 6 (`6G` / `6gg`) on a
`#1e1e2e` terminal background.

## vibi (`v0.3.0`)

![vibi](vibi.png)

## Helix (`hx`)

![hx](hx.png)

## Review notes

- **Terminal theme fit:** vibi keeps the terminal's `#1e1e2e` background and derives cursor-line and
  status-line shades from it. Default Helix paints its own purple background.
- **Syntax colors:** Both highlight keywords, types, functions, methods, strings, numbers and
  comments with tree-sitter.
- **Status line:** vibi shows a colored mode pill, file name, git branch, filetype, live LSP
  progress spinner, cursor position and scroll percentage without Nerd Fonts.
- **Open UI gaps (recorded for post-Phase 3):** syntax injections inside Markdown doc comments (such
  as `` `text` `` on line 5) are still open in `docs/known-issues.md`.
