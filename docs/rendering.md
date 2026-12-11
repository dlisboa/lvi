# Rendering

lvi draws the screen in two stages. The UI draws the full frame into a `Surface` in memory. Then a
`Backend` sends only the cells that changed since the last frame.

```mermaid
flowchart LR
  editor["Editor<br/>(read only)"] --> render["ui::render<br/>(Task 1.7)"]
  render --> next["Surface: next frame"]
  prev["Surface: previous frame"] --> diff
  next --> diff["Surface::diff"]
  diff --> backend["Backend::draw"]
  backend -->|"TerminalBackend"| bytes["one write:<br/>SYNC_BEGIN … SYNC_END"]
  backend -->|"TestBackend"| mem["frame kept in memory<br/>(harness, snapshots, SVG)"]
```

Code: `src/core/rect.rs`, `src/ui/cursor.rs`, `src/ui/style.rs`, `src/ui/surface.rs`, `src/term/backend.rs`,
`src/term/escape.rs` (`sgr`) and `src/testing/svg.rs`.

## The surface

A `Surface` is a grid of `Cell`s that covers a `Rect` of the screen. Coordinates are screen
coordinates, counted from the top-left corner. A `Cell` holds a symbol and a `Style`.

### Wide chars

A wide char (CJK, most emoji) uses two cells. Its own cell holds the char. The cell after it is a
**continuation cell**, with an empty symbol:

```
x:      0     1     2     3
      ┌─────┬─────┬─────┬─────┐
      │  a  │ 日  │ ""  │  b  │
      └─────┴─────┴─────┴─────┘
```

`Surface::set_str` keeps three rules:

1. It never writes half of a wide char. If a wide char does not fit before `max_x`, it writes a
   blank instead.
2. If a write covers one half of a wide char, the other half becomes a blank. Otherwise a stale
   continuation cell stays on the screen.
3. A zero-width char, for example a combining accent, joins the cell before it. Phase 3 replaces
   this with full grapheme clusters.

The caller expands tabs and shows control chars as `^X` before it calls `set_str`.

### Styles in layers

Each part of a `Style` is optional. `None` means "keep the value below". The UI draws in layers,
for example the text, then the cursor line background, then the selection. `Style::patch` puts one
layer on another. `Surface::set_style` patches a style onto a rect and keeps the text.

## The diff

`Surface::diff(&prev)` returns the cells that differ from the previous frame, in row order. If the
two surfaces have different areas (after a resize), it returns all cells. It skips continuation
cells, because the wide char before them covers them.

Example: the cursor moves from line 1 to line 2. Only the status line position changes:

```
prev:  │ NOR  main.rs        1:1 │        next:  │ NOR  main.rs        2:1 │
diff:  one cell, the "1" before ":1"
```

## The bytes for one frame

`TerminalBackend::draw` builds one `String` and writes it with one `write_all`:

1. `SYNC_BEGIN` (`ESC [?2026h`): the terminal holds the screen until `SYNC_END`. The user never
   sees half a frame.
2. `HIDE_CURSOR`.
3. After a resize: `RESET_STYLE` and `CLEAR_SCREEN`.
4. For each changed cell: a `move_to` only if the terminal cursor is not already there, an `sgr`
   only if the style is not already active, then the symbol. After a cell, the terminal cursor is
   at `x + width`, so a run of changed cells needs one `move_to`.
5. `RESET_STYLE`, if any style was set.
6. The cursor: `move_to`, the cursor shape, `SHOW_CURSOR`. With no cursor position, the cursor
   stays hidden.
7. `SYNC_END` (`ESC [?2026l`).

Example: the cells `ab` in red at column 2, row 1, and the cursor (bar) at column 3, row 1:

```
ESC[?2026h ESC[?25l ESC[2;3H ESC[0;38;5;1m ab ESC[0m ESC[2;4H ESC[6 q ESC[?25h ESC[?2026l
```

`escape::sgr` always starts with `0` (reset), then adds the attributes and colors. The output then
does not depend on the style that was active before.

## The test backend and pictures

`TestBackend` keeps the last frame and the cursor state in memory. The headless harness (Task
1.8) draws through it, so tests can read the screen as text (`Surface::to_text`) and compare it
with a snapshot.

`testing::svg::surface_to_svg` turns a surface into an SVG picture. Each cell is 8.4 × 18 pixels.
A run of cells with the same background becomes one `<rect>`. A run of text with the same style
becomes one `<text>`. A wide char gets its own `<text>`, because its glyph in the font is not always
exactly two cells wide. `cargo xtask shot` (Task 1.12) converts the SVG to PNG.
