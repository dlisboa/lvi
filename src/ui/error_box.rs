//! An error message in a box above the command line.
//!
//! ```text
//! ╭─ Error ────────────────────────────────────────────────╮
//! │ Language server: /Users/me/.local/share/mise/installs/ │
//! │ ruby/3.3.10/lib/ruby/gems/3.3.0/gems/ruby-lsp-0.26.11/ │
//! │ lib/ruby_lsp/document.rb:298:in `find_char_position'   │
//! ╰────────────────────────────────────────────────────────╯
//! ```
//!
//! The border and the title are red. The text has the color of a popup,
//! because red text on many lines is hard to read. Long lines wrap at the
//! width of the box. If the text has more rows than the screen allows, the
//! last row is `…`. The box has the same place as the completion grid.

use unicode_width::UnicodeWidthChar;

use super::popup::{Anchor, draw_box, place};
use super::surface::Surface;
use super::theme::Theme;

/// The title of the box.
const TITLE: &str = "Error";

/// The most rows of text. The screen can allow fewer.
const MAX_ROWS: usize = 12;

/// Draw `text` in a box above the command line.
pub fn draw(surface: &mut Surface, text: &str, theme: &Theme) {
    let screen = surface.area;
    // Border (2) and one cell of padding on each side (2).
    let max_text_w = usize::from(screen.w).saturating_sub(4);
    let max_rows = MAX_ROWS.min(usize::from(screen.h).saturating_sub(5)).max(1);
    if max_text_w == 0 {
        return;
    }
    let rows = wrap(text, max_text_w, max_rows);
    let text_w = rows
        .iter()
        .map(|r| width(r))
        .max()
        .unwrap_or(0)
        .max(TITLE.len());
    let w = u16::try_from(text_w + 4).unwrap_or(u16::MAX);
    let h = u16::try_from(rows.len() + 2).unwrap_or(u16::MAX);
    let rect = place(Anchor::AboveCmdline, w, h, screen);
    let border = theme.popup.patch(theme.message_error);
    let inner = draw_box(surface, rect, TITLE, border, theme.popup);
    for (i, row) in rows.iter().enumerate() {
        let y = inner.y.saturating_add(u16::try_from(i).unwrap_or(0));
        if y >= inner.bottom() {
            break;
        }
        surface.set_str(
            inner.x.saturating_add(1),
            y,
            row,
            theme.popup,
            inner.right(),
        );
    }
}

/// The cells that `s` uses.
fn width(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(0)).sum()
}

/// Split `text` into rows of at most `max_w` cells: each line of the text
/// wraps. With more than `max_rows` rows, keep the first `max_rows - 1`
/// and end with `…`.
pub fn wrap(text: &str, max_w: usize, max_rows: usize) -> Vec<String> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let mut row = String::new();
        let mut used = 0;
        for c in line.chars() {
            let cw = c.width().unwrap_or(0);
            if used + cw > max_w {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(c);
            used += cw;
        }
        rows.push(row);
    }
    if rows.len() > max_rows {
        rows.truncate(max_rows.saturating_sub(1));
        rows.push("…".to_string());
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_wrap() {
        assert_eq!(wrap("abcdef", 4, 9), ["abcd", "ef"]);
        assert_eq!(wrap("ab\ncd", 4, 9), ["ab", "cd"]);
        assert_eq!(wrap("", 4, 9), Vec::<String>::new());
    }

    #[test]
    fn too_many_rows_end_with_an_ellipsis() {
        assert_eq!(wrap("a\nb\nc\nd", 4, 3), ["a", "b", "…"]);
    }

    #[test]
    fn wide_chars_count_two_cells() {
        assert_eq!(wrap("日本語", 4, 9), ["日本", "語"]);
    }
}
