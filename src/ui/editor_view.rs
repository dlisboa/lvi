//! Draw one view: the gutter, the text lines and the status line.
//!
//! Each text line is drawn from its first visible display column
//! (`View::left_col`). A tab becomes spaces up to the next tab stop, and a
//! control char becomes `^X`, so the screen matches `core::width`.

use ropey::Rope;

use super::statusline;
use super::style::Style;
use super::surface::Surface;
use crate::core::position::last_line;
use crate::core::rect::Rect;
use crate::core::search::matches_in_line;
use crate::core::width::{char_width, display_col};
use crate::editor::Editor;
use crate::editor::view::View;

/// Draw `view`. Return the screen position of its primary cursor, if the
/// cursor is visible.
pub fn render(
    editor: &Editor,
    view: &View,
    surface: &mut Surface,
    focused: bool,
) -> Option<(u16, u16)> {
    let doc = editor.docs.get(&view.doc)?;
    let opts = &editor.config.options;
    let text_area = view.text_area();
    let (gutter, body) = text_area.split_left(View::gutter_width(&doc.text, opts.number));
    let cursor_line = doc
        .text
        .char_to_line(view.cursors.primary().pos.min(doc.text.len_chars()));
    let ctx = ViewCtx {
        editor,
        view,
        text: &doc.text,
        text_area,
        gutter,
        body,
        cursor_line,
        focused,
    };
    for row in 0..text_area.h {
        draw_row(&ctx, surface, row);
    }
    statusline::render(editor, view, doc, surface, focused);
    cursor_cell(&doc.text, view, body, opts.tab_width)
}

/// The inputs that each row of a view needs.
struct ViewCtx<'a> {
    editor: &'a Editor,
    view: &'a View,
    text: &'a Rope,
    text_area: Rect,
    gutter: Rect,
    body: Rect,
    cursor_line: usize,
    focused: bool,
}

/// Draw one row: a `~` after the end of the file, else the line number,
/// the text, the cursor-line background and the search matches.
fn draw_row(ctx: &ViewCtx<'_>, surface: &mut Surface, row: u16) {
    let theme = &ctx.editor.config.theme;
    let opts = &ctx.editor.config.options;
    let (line, y) = (ctx.view.top_line + usize::from(row), ctx.text_area.y + row);
    let body_row = Rect::new(ctx.body.x, y, ctx.body.w, 1);
    if line > last_line(ctx.text) {
        surface.set_str(ctx.body.x, y, "~", theme.tilde, ctx.body.right());
        return;
    }
    let number_style = if line == ctx.cursor_line {
        theme.gutter_current
    } else {
        theme.gutter
    };
    draw_number(surface, ctx.gutter, y, line + 1, number_style);
    draw_line(
        surface,
        ctx.text,
        line,
        body_row,
        ctx.view.left_col,
        opts.tab_width,
    );
    if ctx.focused && opts.cursorline && line == ctx.cursor_line {
        surface.set_style(
            Rect::new(ctx.text_area.x, y, ctx.text_area.w, 1),
            theme.cursorline,
        );
    }
    if let Some(search) = &ctx.editor.search {
        for (start, end) in matches_in_line(ctx.text, line, &search.needle) {
            style_span(ctx, surface, body_row, (start, end), theme.search_match);
        }
    }
}

/// Give the chars `start..end` of the row's line the style `style`, if
/// they are visible.
fn style_span(
    ctx: &ViewCtx<'_>,
    surface: &mut Surface,
    row: Rect,
    (start, end): (usize, usize),
    style: Style,
) {
    let tab = ctx.editor.config.options.tab_width;
    let line = ctx.text.char_to_line(start);
    let line_start = ctx.text.line_to_char(line);
    let left = ctx.view.left_col;
    let from = display_col(ctx.text, line, start - line_start, tab).max(left) - left;
    let to = display_col(ctx.text, line, end - line_start, tab)
        .saturating_sub(left)
        .min(usize::from(row.w));
    if to > from {
        let (x, w) = (
            u16::try_from(from).unwrap_or(0),
            u16::try_from(to - from).unwrap_or(0),
        );
        surface.set_style(Rect::new(row.x + x, row.y, w, 1), style);
    }
}

/// Draw a line number right-aligned in the gutter, with one space after it.
fn draw_number(surface: &mut Surface, gutter: Rect, y: u16, number: usize, style: Style) {
    if gutter.w == 0 {
        return;
    }
    let width = usize::from(gutter.w) - 1;
    let label = format!("{number:>width$} ");
    surface.set_str(gutter.x, y, &label, style, gutter.right());
}

/// Draw the text of `line` into the one-row rect `row`, from display
/// column `left_col`.
fn draw_line(
    surface: &mut Surface,
    text: &Rope,
    line: usize,
    row: Rect,
    left_col: usize,
    tab: usize,
) {
    let mut col = 0;
    let mut x = row.x;
    for c in text.line(line).chars().take_while(|&c| c != '\n') {
        let w = char_width(c, tab, col);
        if col + w > left_col {
            let shown = if col < left_col {
                " ".repeat(col + w - left_col)
            } else {
                cell_text(c, w)
            };
            x = surface.set_str(x, row.y, &shown, Style::new(), row.right());
        }
        col += w;
        if x >= row.right() {
            break;
        }
    }
}

/// The text that shows `c` in `w` cells.
fn cell_text(c: char, w: usize) -> String {
    match c {
        '\t' => " ".repeat(w),
        '\u{7f}' => "^?".to_string(),
        c if u32::from(c) < 0x20 => {
            format!("^{}", char::from_u32(u32::from(c) + 0x40).unwrap_or('?'))
        }
        c if c.is_control() => "^?".to_string(),
        c => c.to_string(),
    }
}

/// The screen cell of the primary cursor, if it is inside `body`.
fn cursor_cell(text: &Rope, view: &View, body: Rect, tab: usize) -> Option<(u16, u16)> {
    let pos = view.cursors.primary().pos.min(text.len_chars());
    let line = text.char_to_line(pos);
    let col = display_col(text, line, pos - text.line_to_char(line), tab);
    let row = line.checked_sub(view.top_line)?;
    let x = col.checked_sub(view.left_col)?;
    if row >= usize::from(body.h) || x >= usize::from(body.w) {
        return None;
    }
    Some((
        body.x + u16::try_from(x).ok()?,
        body.y + u16::try_from(row).ok()?,
    ))
}
