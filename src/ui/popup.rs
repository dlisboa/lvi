//! Popups: a bordered box, placed on the screen.
//!
//! `place` finds a rect for a box of a wanted size near an anchor and
//! clamps it into the screen (above the command line). `draw_box` draws
//! the border, the title and the background. Phase 3 polishes the look.

use super::style::Style;
use super::surface::Surface;
use crate::core::rect::Rect;

/// Where a popup goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// At the bottom right of the screen, above the command line.
    BottomRight,
    /// Below the cell, or above it if there is no room below.
    Cursor(u16, u16),
    /// In the middle of the screen.
    Center,
}

/// The rect for a box of `w` × `h` cells at `anchor`, inside `screen`
/// without its last row (the command line).
pub fn place(anchor: Anchor, w: u16, h: u16, screen: Rect) -> Rect {
    let usable = screen.split_bottom(1).0;
    let (w, h) = (w.min(usable.w), h.min(usable.h));
    let (x, y) = match anchor {
        Anchor::BottomRight => (usable.right() - w, usable.bottom() - h),
        Anchor::Center => (usable.x + (usable.w - w) / 2, usable.y + (usable.h - h) / 2),
        Anchor::Cursor(cx, cy) => {
            let below = cy.saturating_add(1);
            let y = if below.saturating_add(h) <= usable.bottom() {
                below
            } else {
                cy.saturating_sub(h)
            };
            (cx.min(usable.right() - w), y.max(usable.y))
        }
    };
    Rect::new(x, y, w, h)
}

/// Draw a box: background, border with box chars, and a title in the top
/// border. Return the inner rect.
pub fn draw_box(
    surface: &mut Surface,
    rect: Rect,
    title: &str,
    border: Style,
    body: Style,
) -> Rect {
    if rect.w < 2 || rect.h < 2 {
        return Rect::default();
    }
    surface.fill(rect, body);
    let (right, bottom) = (rect.right() - 1, rect.bottom() - 1);
    for x in rect.x + 1..right {
        surface.set_str(x, rect.y, "─", border, rect.right());
        surface.set_str(x, bottom, "─", border, rect.right());
    }
    for y in rect.y + 1..bottom {
        surface.set_str(rect.x, y, "│", border, rect.right());
        surface.set_str(right, y, "│", border, rect.right());
    }
    for (x, y, c) in [
        (rect.x, rect.y, "╭"),
        (right, rect.y, "╮"),
        (rect.x, bottom, "╰"),
        (right, bottom, "╯"),
    ] {
        surface.set_str(x, y, c, border, rect.right());
    }
    if !title.is_empty() && rect.w > 4 {
        surface.set_str(rect.x + 2, rect.y, &format!(" {title} "), border, right);
    }
    rect.inner(1)
}
