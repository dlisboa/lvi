//! The surface: a grid of styled cells. The UI draws one frame into it.
//!
//! ```text
//!   x:   0    1    2    3
//!      ┌────┬────┬────┬────┐
//!   0  │ a  │ 日 │ "" │ b  │   "" = continuation of the wide char 日
//!      └────┴────┴────┴────┘
//! ```
//!
//! Each `Cell` holds one symbol (a char, or a char with combining marks)
//! and a `Style`. A wide char uses two cells: its own cell, and a
//! continuation cell with an empty symbol after it. `set_str` keeps this
//! rule: it never writes half of a wide char, and when it overwrites one
//! half of a wide char it clears the other half.
//!
//! `diff` compares two frames cell by cell. The backend writes only the
//! changed cells. See `docs/rendering.md`.

use unicode_width::UnicodeWidthChar;

pub use super::style::Modifiers;
use super::style::Style;
use crate::core::rect::Rect;

/// One screen cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// The text in the cell. Empty for the second cell of a wide char.
    pub symbol: String,
    /// The style of the cell.
    pub style: Style,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            symbol: " ".to_string(),
            style: Style::new(),
        }
    }
}

impl Cell {
    /// The number of screen cells that the symbol uses: 0, 1 or 2.
    pub fn width(&self) -> u16 {
        let w = self
            .symbol
            .chars()
            .next()
            .and_then(UnicodeWidthChar::width)
            .unwrap_or(0);
        u16::try_from(w).unwrap_or(1)
    }

    /// True for the second cell of a wide char.
    pub fn is_continuation(&self) -> bool {
        self.symbol.is_empty()
    }
}

/// A grid of cells that covers `area`. Coordinates are screen coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Surface {
    /// The screen area that the surface covers.
    pub area: Rect,
    cells: Vec<Cell>,
}

impl Surface {
    /// A surface of blank cells.
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            cells: vec![Cell::default(); area.area()],
        }
    }

    /// Change the area and clear all cells.
    pub fn resize(&mut self, area: Rect) {
        *self = Surface::new(area);
    }

    /// Set all cells to blank cells with no style.
    pub fn reset(&mut self) {
        self.cells.fill(Cell::default());
    }

    /// The cell at `(x, y)`, or `None` outside the area.
    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        self.index(x, y).map(|i| &self.cells[i])
    }

    fn index(&self, x: u16, y: u16) -> Option<usize> {
        let a = self.area;
        a.contains(x, y)
            .then(|| usize::from(y - a.y) * usize::from(a.w) + usize::from(x - a.x))
    }

    /// Write `s` from `(x, y)` with `style`. Stop before column `max_x` and
    /// at the edge of the surface. Return the column after the last cell
    /// written.
    ///
    /// The caller must expand tabs and control chars first. A zero-width
    /// char joins the cell before it.
    pub fn set_str(&mut self, x: u16, y: u16, s: &str, style: Style, max_x: u16) -> u16 {
        let max_x = max_x.min(self.area.right());
        if y < self.area.y || y >= self.area.bottom() {
            return 0;
        }
        let mut x = x;
        for c in s.chars() {
            let w = u16::try_from(c.width().unwrap_or(0)).unwrap_or(1);
            if w == 0 {
                self.append_to_previous(x, y, c);
                continue;
            }
            if x.saturating_add(w) > max_x {
                if x < max_x {
                    self.put(x, y, " ".to_string(), 1, style);
                    x += 1;
                }
                break;
            }
            self.put(x, y, c.to_string(), w, style);
            x += w;
        }
        x
    }

    /// Write one grapheme cluster `g` of display width `w` (1 or 2) at `(x, y)`.
    /// Return the next column, or `x` if it does not fit before `max_x`.
    pub fn set_grapheme(
        &mut self,
        x: u16,
        y: u16,
        g: &str,
        w: u16,
        style: Style,
        max_x: u16,
    ) -> u16 {
        let max_x = max_x.min(self.area.right());
        if y < self.area.y || y >= self.area.bottom() || w == 0 {
            return x;
        }
        if x.saturating_add(w) > max_x {
            if x < max_x {
                self.put(x, y, " ".to_string(), 1, style);
                return x + 1;
            }
            return x;
        }
        self.put(x, y, g.to_string(), w, style);
        x + w
    }

    /// Add a zero-width char (a combining mark) to the cell before `x`.
    fn append_to_previous(&mut self, x: u16, y: u16, c: char) {
        let mut px = x;
        while px > self.area.x {
            px -= 1;
            if let Some(i) = self.index(px, y)
                && !self.cells[i].is_continuation()
            {
                self.cells[i].symbol.push(c);
                return;
            }
        }
    }

    /// Write one symbol of width `w` (1 or 2) at `(x, y)`. Clear the other
    /// half of each wide char that the write breaks.
    fn put(&mut self, x: u16, y: u16, symbol: String, w: u16, style: Style) {
        self.break_wide_char_at(x, y);
        self.break_wide_char_at(x + w - 1, y);
        let Some(i) = self.index(x, y) else { return };
        self.cells[i] = Cell { symbol, style };
        if w == 2
            && let Some(j) = self.index(x + 1, y)
        {
            self.cells[j] = Cell {
                symbol: String::new(),
                style,
            };
        }
    }

    /// If `(x, y)` is one half of a wide char, replace both halves with
    /// blanks that keep the style.
    fn break_wide_char_at(&mut self, x: u16, y: u16) {
        let Some(i) = self.index(x, y) else { return };
        let (start, end) = if self.cells[i].is_continuation() {
            (x.saturating_sub(1), x)
        } else if self.cells[i].width() == 2 {
            (x, x + 1)
        } else {
            return;
        };
        for cx in start..=end {
            if let Some(j) = self.index(cx, y) {
                self.cells[j].symbol = " ".to_string();
            }
        }
    }

    /// Set each cell in `rect` to a blank with `style`.
    pub fn fill(&mut self, rect: Rect, style: Style) {
        self.for_each_in(rect, |cell| {
            *cell = Cell {
                symbol: " ".to_string(),
                style,
            }
        });
    }

    /// Patch `style` onto each cell in `rect`. The text stays.
    pub fn set_style(&mut self, rect: Rect, style: Style) {
        self.for_each_in(rect, |cell| cell.style = cell.style.patch(style));
    }

    fn for_each_in(&mut self, rect: Rect, mut f: impl FnMut(&mut Cell)) {
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                if let Some(i) = self.index(x, y) {
                    f(&mut self.cells[i]);
                }
            }
        }
    }

    /// The cells that differ from `prev`, as `(x, y, cell)`, in row order.
    /// If the areas differ, all cells. Continuation cells are skipped: the
    /// wide char before them covers them.
    pub fn diff<'a>(&'a self, prev: &Surface) -> Vec<(u16, u16, &'a Cell)> {
        let same_area = prev.area == self.area;
        self.cells
            .iter()
            .enumerate()
            .filter(|&(i, cell)| !cell.is_continuation() && (!same_area || prev.cells[i] != *cell))
            .map(|(i, cell)| {
                let w = usize::from(self.area.w);
                let x = self.area.x + u16::try_from(i % w).unwrap_or(0);
                let y = self.area.y + u16::try_from(i / w).unwrap_or(0);
                (x, y, cell)
            })
            .collect()
    }

    /// The text of the surface: one line per row, without trailing spaces.
    /// Trailing empty rows are removed. Snapshot tests compare this text.
    pub fn to_text(&self) -> String {
        let w = usize::from(self.area.w).max(1);
        let lines: Vec<String> = self
            .cells
            .chunks(w)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol.as_str())
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect();
        lines.join("\n").trim_end_matches('\n').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::style::{Color, Modifiers};

    fn surface(w: u16, h: u16) -> Surface {
        Surface::new(Rect::new(0, 0, w, h))
    }

    #[test]
    fn set_str_writes_and_returns_next_x() {
        let mut s = surface(10, 1);
        assert_eq!(s.set_str(1, 0, "ab", Style::new(), 10), 3);
        assert_eq!(s.to_text(), " ab");
    }

    #[test]
    fn set_str_clips_at_max_x() {
        let mut s = surface(10, 1);
        assert_eq!(s.set_str(0, 0, "abcdef", Style::new(), 3), 3);
        assert_eq!(s.to_text(), "abc");
    }

    #[test]
    fn set_str_outside_the_surface_does_nothing() {
        let mut s = surface(3, 1);
        assert_eq!(s.set_str(0, 5, "abc", Style::new(), 3), 0);
        assert_eq!(s.set_str(9, 0, "abc", Style::new(), 20), 9);
        assert_eq!(s.to_text(), "");
    }

    #[test]
    fn wide_char_uses_two_cells() {
        let mut s = surface(4, 1);
        assert_eq!(s.set_str(0, 0, "日x", Style::new(), 4), 3);
        assert_eq!(s.get(0, 0).map(|c| c.symbol.as_str()), Some("日"));
        assert_eq!(s.get(1, 0).map(|c| c.symbol.as_str()), Some(""));
        assert_eq!(s.to_text(), "日x");
    }

    #[test]
    fn wide_char_at_last_column_is_not_split() {
        let mut s = surface(3, 1);
        s.set_str(0, 0, "ab日", Style::new(), 3);
        assert_eq!(s.get(2, 0).map(|c| c.symbol.as_str()), Some(" "));
    }

    #[test]
    fn overwriting_half_of_a_wide_char_clears_the_other_half() {
        let mut s = surface(4, 1);
        s.set_str(0, 0, "日本", Style::new(), 4);
        s.set_str(1, 0, "x", Style::new(), 4);
        assert_eq!(s.to_text(), " x本");
        s.set_str(2, 0, "y", Style::new(), 4);
        assert_eq!(s.to_text(), " xy");
    }

    #[test]
    fn combining_mark_joins_previous_cell() {
        let mut s = surface(4, 1);
        assert_eq!(s.set_str(0, 0, "e\u{301}x", Style::new(), 4), 2);
        assert_eq!(s.get(0, 0).map(|c| c.symbol.as_str()), Some("e\u{301}"));
    }

    #[test]
    fn diff_reports_only_changed_cells() {
        let prev = surface(5, 2);
        let mut next = surface(5, 2);
        next.set_str(1, 1, "hi", Style::new().fg(Color::Indexed(2)), 5);
        let changed: Vec<(u16, u16)> = next
            .diff(&prev)
            .into_iter()
            .map(|(x, y, _)| (x, y))
            .collect();
        assert_eq!(changed, vec![(1, 1), (2, 1)]);
        assert_eq!(next.diff(&next.clone()).len(), 0);
    }

    #[test]
    fn diff_after_resize_reports_all_cells() {
        let prev = surface(2, 1);
        let next = surface(3, 1);
        assert_eq!(next.diff(&prev).len(), 3);
    }

    #[test]
    fn diff_skips_wide_char_continuation() {
        let prev = surface(3, 1);
        let mut next = surface(3, 1);
        next.set_str(0, 0, "日", Style::new(), 3);
        let changed: Vec<u16> = next.diff(&prev).into_iter().map(|(x, _, _)| x).collect();
        assert_eq!(changed, vec![0]);
    }

    #[test]
    fn to_text_trims_trailing_spaces() {
        let mut s = surface(6, 2);
        s.set_str(0, 1, "a  ", Style::new(), 6);
        assert_eq!(s.to_text(), "\na");
    }

    #[test]
    fn fill_and_set_style() {
        let mut s = surface(3, 2);
        s.set_str(0, 0, "abc", Style::new(), 3);
        s.set_style(Rect::new(1, 0, 1, 1), Style::new().bold());
        assert!(
            s.get(1, 0)
                .is_some_and(|c| c.style.mods.contains(Modifiers::BOLD))
        );
        s.fill(Rect::new(0, 0, 3, 1), Style::new().bg(Color::Indexed(4)));
        assert_eq!(s.to_text(), "");
        assert_eq!(
            s.get(2, 0).and_then(|c| c.style.bg),
            Some(Color::Indexed(4))
        );
    }
}
