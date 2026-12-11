//! Draw one view: the gutter, the text lines and the status line.
//!
//! Each text line is drawn from its first visible display column
//! (`View::left_col`). A tab becomes spaces up to the next tab stop, and a
//! control char becomes `^X`, so the screen matches `core::width`.

use ropey::Rope;

use super::statusline;
use super::style::Style;
use super::surface::Surface;
use crate::core::position::{last_line, line_end_char};
use crate::core::rect::Rect;
use crate::core::search::matches_in_line;
use crate::core::selection::{Span, selection_spans};
use crate::core::width::{char_width, display_col};
use crate::editor::Editor;
use crate::editor::lsp_state::Severity;
use crate::editor::mode::Mode;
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
    let (gutter, body) = text_area.split_left(View::gutter_width(doc, opts.number));
    let cursor_line = doc
        .text
        .char_to_line(view.cursors.primary().pos.min(doc.text.len_chars()));
    let rows = view.top_line..view.top_line + usize::from(text_area.h);
    let highlights = syntax_styles(editor, doc, rows);
    let ctx = ViewCtx {
        editor,
        view,
        highlights,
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
    /// The syntax spans on the screen, in paint order, with their styles.
    highlights: Vec<(usize, usize, Style)>,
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
    draw_sign(ctx, surface, y, line);
    draw_line(
        surface,
        ctx.text,
        line,
        body_row,
        ctx.view.left_col,
        opts.tab_width,
    );
    draw_syntax(ctx, surface, body_row, line);
    if ctx.focused && opts.cursorline && line == ctx.cursor_line {
        surface.set_style(
            Rect::new(ctx.text_area.x, y, ctx.text_area.w, 1),
            theme.cursorline,
        );
    }
    if ctx.focused {
        draw_selections(ctx, surface, body_row, line);
        draw_secondary_cursors(ctx, surface, body_row, line);
    }
    draw_search_matches(ctx, surface, body_row, line);
}

/// In a visual mode: the selection of each cursor on `line`.
fn draw_selections(ctx: &ViewCtx<'_>, surface: &mut Surface, row: Rect, line: usize) {
    let Mode::Visual(kind) = ctx.editor.mode else {
        return;
    };
    let tab = ctx.editor.config.options.tab_width;
    for cursor in ctx.view.cursors.iter() {
        for span in selection_spans(ctx.text, cursor, kind, tab) {
            style_line_part(
                ctx,
                surface,
                row,
                line,
                span,
                ctx.editor.config.theme.selection,
            );
        }
    }
}

/// The matches of the search preview, or of the last search while
/// `hlsearch` is on.
fn draw_search_matches(ctx: &ViewCtx<'_>, surface: &mut Surface, row: Rect, line: usize) {
    let editor = ctx.editor;
    let last = editor
        .search
        .as_ref()
        .filter(|_| editor.hlsearch)
        .map(|s| &s.pattern);
    if let Some(pattern) = editor.search_preview.as_ref().or(last) {
        for (start, end) in matches_in_line(ctx.text, line, pattern) {
            style_span(
                ctx,
                surface,
                row,
                (start, end),
                editor.config.theme.search_match,
            );
        }
    }
}

/// Draw the cursors other than the primary one that are on `line`.
fn draw_secondary_cursors(ctx: &ViewCtx<'_>, surface: &mut Surface, row: Rect, line: usize) {
    let primary = ctx.view.cursors.primary_index();
    for (i, cursor) in ctx.view.cursors.iter().enumerate() {
        let pos = cursor.pos.min(ctx.text.len_chars());
        if i != primary && ctx.text.char_to_line(pos) == line {
            style_span(
                ctx,
                surface,
                row,
                (pos, pos + 1),
                ctx.editor.config.theme.secondary_cursor,
            );
        }
    }
}

/// Style the part of `span` that is on `line`. An empty line inside the
/// span gets one styled cell, so a linewise selection shows on it.
fn style_line_part(
    ctx: &ViewCtx<'_>,
    surface: &mut Surface,
    row: Rect,
    line: usize,
    span: Span,
    style: Style,
) {
    let line_start = ctx.text.line_to_char(line);
    let line_end = line_end_char(ctx.text, line);
    let (start, end) = (span.start.max(line_start), span.end.min(line_end));
    if start < end {
        style_span(ctx, surface, row, (start, end), style);
    } else if span.start <= line_start && span.end > line_end && ctx.view.left_col == 0 {
        surface.set_style(Rect::new(row.x, row.y, 1.min(row.w), 1), style);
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

/// The syntax highlights of `lines`, with the theme style of each scope.
fn syntax_styles(
    editor: &Editor,
    doc: &crate::editor::document::Document,
    lines: std::ops::Range<usize>,
) -> Vec<(usize, usize, Style)> {
    let Some(syntax) = &doc.syntax else {
        return Vec::new();
    };
    let theme = &editor.config.theme;
    let style = |h: crate::syntax::Highlight| (h.start, h.end, theme.get(syntax.scope(h.capture)));
    syntax
        .highlights(&doc.text, lines)
        .into_iter()
        .map(style)
        .collect()
}

/// Paint the syntax spans that touch `line`, each clipped to the line.
fn draw_syntax(ctx: &ViewCtx<'_>, surface: &mut Surface, row: Rect, line: usize) {
    let (start, end) = (ctx.text.line_to_char(line), line_end_char(ctx.text, line));
    for &(s, e, style) in &ctx.highlights {
        if s < end && e > start && style != Style::new() {
            style_span(ctx, surface, row, (s.max(start), e.min(end)), style);
        }
    }
}

/// Draw `●` in the first gutter column if a diagnostic starts on `line`,
/// in the color of the most severe one.
fn draw_sign(ctx: &ViewCtx<'_>, surface: &mut Surface, y: u16, line: usize) {
    let doc = ctx.editor.docs.get(&ctx.view.doc);
    let on_line = doc.into_iter().flat_map(|d| &d.diagnostics);
    let worst = on_line
        .filter(|d| ctx.text.char_to_line(d.range.0.min(ctx.text.len_chars())) == line)
        .map(|d| d.severity)
        .min();
    if let Some(severity) = worst
        && ctx.gutter.w > 0
    {
        let style = severity_style(&ctx.editor.config.theme, severity);
        surface.set_str(ctx.gutter.x, y, "●", style, ctx.gutter.right());
    }
}

/// The theme style for a diagnostic severity.
pub fn severity_style(theme: &crate::ui::theme::Theme, severity: Severity) -> Style {
    match severity {
        Severity::Error => theme.diagnostic_error,
        Severity::Warning => theme.diagnostic_warning,
        Severity::Info | Severity::Hint => theme.diagnostic_info,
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
