# Syntax highlighting

Code: `src/syntax/mod.rs` (`Syntax`), `src/syntax/languages.rs` (the grammars), `src/ui/editor_view.rs`
(`syntax_styles`, `draw_syntax`). Decision: ADR [0009](adr/0009-tree-sitter.md).

```text
Document::open ──▶ language_for(path, first line) ──▶ Syntax::parse(text, language id)
Document::apply(cs) ──▶ Syntax::update(cs, old text): InputEdits, then an incremental parse
undo, redo, reload ──▶ Syntax::reparse(text) from nothing
editor_view::render ──▶ Syntax::highlights(text, visible lines) ──▶ Theme::get(scope) ──▶ cells
```

## Parsing

- `languages::for_id` maps an LSP language id (`rust`, `typescriptreact`, `shellscript`) to a
  grammar. The same ids drive the language servers (`editor::language`).
- The parser reads the rope chunk by chunk (`parse_rope`); there is no `String` copy.
- A text over `MAX_BYTES` (5 MB) gets no tree, and the open message says "too large for syntax
  colors".
- Each query compiles on the first use of its language (`LanguageConfig::query`).

## Incremental updates

Positions in lvi are chars; tree-sitter uses bytes and (row, byte column) points. `input_edits`
turns a changeset into `InputEdit`s:

1. Walk the ops and collect the changed spans: `(start, old end, inserted text)`, in chars of the
   old text. Adjacent delete and insert ops join into one span.
2. Emit the spans from the end of the text to the start. The tree applies edits one after the other,
   so the text before each edit is still the old text. The new end is the start plus the inserted
   text: its bytes, and its rows and last-line columns.
3. `Tree::edit` with each edit, then parse with the old tree.

`tests/syntax.rs` runs 300 random edits (multibyte text, line breaks, a fixed xorshift seed) and
compares the incremental tree with a fresh parse after each one.

## Highlights

`Syntax::highlights(text, lines)` runs the query on the byte range of the visible lines and returns
spans in **paint order**: wider spans first, so that an inner node (an escape in a string) is painted
over its parent; for equal spans, the earlier pattern last, because the first pattern in a query
file wins.

`editor_view` maps each span's capture name to a style with `Theme::get` (with parent fallback,
`function.method` → `function`) and paints the foreground before the cursor line, selection and
search layers. A span that crosses lines is clipped to each line.

## Pictures

![Rust in the dark theme](screenshots/p3-theme-dark.png)

![Rust in the light theme](screenshots/p3-theme-light.png)

## Syntax objects and `<A-o>`

Code: `src/syntax/objects.rs`, `src/syntax/queries/*.scm`, `src/commands/objects.rs`.

- **`<A-o>`** uses `SyntaxLadder` when the buffer has a tree: the smallest named node that
  strictly contains the selection (`b` → `b * 2` → `a + b * 2` → the statement → the block → the
  function). Without a tree it uses the text-object ladder (`docs/widen.md`).
- **Text objects** `af if ac ic aa ia a/ i/` come from the text object query of the language
  (`queries/<lang>.scm`, written for lvi: Rust, Python, JavaScript/TypeScript/TSX, Go, C). The
  captures are `@function.outer`, `@function.inner`, `@class.outer`, `@class.inner`,
  `@parameter.inner` and `@comment.outer`. An inner `{ }` body loses its braces, and `aa` adds the
  comma after the parameter (or before the last one) in code, because a plain query cannot.
- `core::textobject::TextObject::Syntax` names these objects. `core` cannot read a tree, so
  `commands::objects::select_object` sends them to `syntax::objects` and the others to
  `core::textobject::select`.
- **Motions** `]f [f ]c [c` go to the start of the next or previous `@function.outer` or
  `@class.outer`.
