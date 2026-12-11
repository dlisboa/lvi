//! Rectangles of screen cells, for layout.
//!
//! `Rect` is plain geometry with no dependencies, so it is in `core`. The
//! editor uses it for view areas, and the UI uses it to draw.
//!
//! Coordinates are screen cells, counted from the top-left corner (0, 0).
//! The split functions never produce a rect that is larger than the
//! input. On a small screen, a part can have a width or height of 0.

/// A rectangle of screen cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// The left column.
    pub x: u16,
    /// The top row.
    pub y: u16,
    /// The width in cells.
    pub w: u16,
    /// The height in cells.
    pub h: u16,
}

impl Rect {
    /// A rect at `(x, y)` with size `w` × `h`.
    pub const fn new(x: u16, y: u16, w: u16, h: u16) -> Self {
        Self { x, y, w, h }
    }

    /// True if the rect has no cells.
    pub fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    /// The column after the right edge.
    pub fn right(&self) -> u16 {
        self.x.saturating_add(self.w)
    }

    /// The row after the bottom edge.
    pub fn bottom(&self) -> u16 {
        self.y.saturating_add(self.h)
    }

    /// The number of cells.
    pub fn area(&self) -> usize {
        usize::from(self.w) * usize::from(self.h)
    }

    /// True if the cell `(x, y)` is in the rect.
    pub fn contains(&self, x: u16, y: u16) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// Split off the bottom `h` rows. Return `(top, bottom)`.
    pub fn split_bottom(&self, h: u16) -> (Rect, Rect) {
        let h = h.min(self.h);
        let top = Rect::new(self.x, self.y, self.w, self.h - h);
        (top, Rect::new(self.x, self.y + top.h, self.w, h))
    }

    /// Split off the left `w` columns. Return `(left, right)`.
    pub fn split_left(&self, w: u16) -> (Rect, Rect) {
        let w = w.min(self.w);
        (
            Rect::new(self.x, self.y, w, self.h),
            Rect::new(self.x + w, self.y, self.w - w, self.h),
        )
    }

    /// The rect with `margin` cells removed on each side.
    #[must_use]
    pub fn inner(&self, margin: u16) -> Rect {
        let w = self.w.saturating_sub(margin.saturating_mul(2));
        let h = self.h.saturating_sub(margin.saturating_mul(2));
        Rect::new(
            self.x.saturating_add(margin),
            self.y.saturating_add(margin),
            w,
            h,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_bottom_and_left() {
        let r = Rect::new(0, 0, 80, 24);
        assert_eq!(
            r.split_bottom(2),
            (Rect::new(0, 0, 80, 22), Rect::new(0, 22, 80, 2))
        );
        assert_eq!(
            r.split_left(5),
            (Rect::new(0, 0, 5, 24), Rect::new(5, 0, 75, 24))
        );
    }

    #[test]
    fn splits_clamp_on_small_rects() {
        let r = Rect::new(0, 0, 3, 1);
        assert_eq!(
            r.split_bottom(2),
            (Rect::new(0, 0, 3, 0), Rect::new(0, 0, 3, 1))
        );
        assert_eq!(
            r.split_left(9),
            (Rect::new(0, 0, 3, 1), Rect::new(3, 0, 0, 1))
        );
    }

    #[test]
    fn inner_and_contains() {
        let r = Rect::new(2, 2, 10, 4);
        assert_eq!(r.inner(1), Rect::new(3, 3, 8, 2));
        assert!(Rect::new(0, 0, 1, 1).inner(1).is_empty());
        assert!(r.contains(2, 2) && r.contains(11, 5) && !r.contains(12, 5));
    }
}
