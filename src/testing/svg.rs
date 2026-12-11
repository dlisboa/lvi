//! Export a surface as an SVG picture.
//!
//! Tests and `cargo xtask shot` use this to make pictures of a screen.
//! Each cell is `CELL_W` × `CELL_H` pixels. Runs of cells with the same
//! background become one `<rect>`. Runs of text with the same style
//! become one `<text>`. A wide char gets its own `<text>`, because its
//! glyph width in the font is not always exactly two cells.

use std::fmt::Write;

use crate::ui::style::{Color, Modifiers, Style};
use crate::ui::surface::{Cell, Surface};

/// The width of one cell, in pixels.
pub const CELL_W: f32 = 8.4;
/// The height of one cell, in pixels.
pub const CELL_H: f32 = 18.0;

/// The colors for `Color::Reset` and for unset colors.
#[derive(Debug, Clone, Copy)]
pub struct SvgColors {
    /// The default text color.
    pub fg: (u8, u8, u8),
    /// The default background color.
    pub bg: (u8, u8, u8),
}

impl Default for SvgColors {
    fn default() -> Self {
        Self {
            fg: (0xc0, 0xca, 0xf5),
            bg: (0x1a, 0x1b, 0x26),
        }
    }
}

/// The surface as an SVG document. `cursor` draws a block cursor.
pub fn surface_to_svg(s: &Surface, cursor: Option<(u16, u16)>, colors: SvgColors) -> String {
    let (w, h) = (f32::from(s.area.w) * CELL_W, f32::from(s.area.h) * CELL_H);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n\
         <style>text{{font:14px 'SF Mono',Menlo,monospace;white-space:pre}}</style>\n\
         <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
        hex(colors.bg)
    );
    for y in s.area.y..s.area.bottom() {
        push_backgrounds(&mut out, s, y, colors);
        push_texts(&mut out, s, y, colors);
    }
    if let Some((x, y)) = cursor {
        let (cx, cy) = (
            f32::from(x - s.area.x) * CELL_W,
            f32::from(y - s.area.y) * CELL_H,
        );
        let _ = writeln!(
            out,
            "<rect class=\"cursor\" x=\"{cx}\" y=\"{cy}\" width=\"{CELL_W}\" height=\"{CELL_H}\" fill=\"{}\" fill-opacity=\"0.6\"/>",
            hex(colors.fg)
        );
    }
    out.push_str("</svg>\n");
    out
}

/// The text and background colors of a cell, after `REVERSE`.
fn cell_colors(style: &Style, colors: SvgColors) -> ((u8, u8, u8), (u8, u8, u8)) {
    let fg = style.fg.and_then(Color::to_rgb).unwrap_or(colors.fg);
    let bg = style.bg.and_then(Color::to_rgb).unwrap_or(colors.bg);
    if style.mods.contains(Modifiers::REVERSE) {
        (bg, fg)
    } else {
        (fg, bg)
    }
}

/// One `<rect>` for each run of cells in row `y` with the same background,
/// except the default background.
fn push_backgrounds(out: &mut String, s: &Surface, y: u16, colors: SvgColors) {
    let mut x = s.area.x;
    while x < s.area.right() {
        let bg = cell_colors(&cell(s, x, y).style, colors).1;
        let start = x;
        while x < s.area.right() && cell_colors(&cell(s, x, y).style, colors).1 == bg {
            x += 1;
        }
        if bg != colors.bg {
            let (rx, ry) = (
                f32::from(start - s.area.x) * CELL_W,
                f32::from(y - s.area.y) * CELL_H,
            );
            let rw = f32::from(x - start) * CELL_W;
            let _ = writeln!(
                out,
                "<rect x=\"{rx}\" y=\"{ry}\" width=\"{rw}\" height=\"{CELL_H}\" fill=\"{}\"/>",
                hex(bg)
            );
        }
    }
}

/// One `<text>` for each run of narrow cells in row `y` with the same
/// style, and one for each wide char.
fn push_texts(out: &mut String, s: &Surface, y: u16, colors: SvgColors) {
    let mut x = s.area.x;
    while x < s.area.right() {
        let first = cell(s, x, y);
        if first.is_continuation() || first.symbol == " " {
            x += 1;
            continue;
        }
        let start = x;
        let mut text = String::new();
        loop {
            let c = cell(s, x, y);
            text.push_str(&c.symbol);
            x += c.width().max(1);
            let next = s.get(x, y);
            if first.width() == 2 || next.is_none_or(|n| n.style != first.style || n.width() != 1) {
                break;
            }
        }
        push_text(
            out,
            start - s.area.x,
            y - s.area.y,
            &text,
            &first.style,
            colors,
        );
    }
}

fn push_text(out: &mut String, x: u16, y: u16, text: &str, style: &Style, colors: SvgColors) {
    let (tx, ty) = (f32::from(x) * CELL_W, f32::from(y) * CELL_H + 13.5);
    let fg = cell_colors(style, colors).0;
    let mut attrs = String::new();
    if style.mods.contains(Modifiers::BOLD) {
        attrs.push_str(" font-weight=\"bold\"");
    }
    if style.mods.contains(Modifiers::ITALIC) {
        attrs.push_str(" font-style=\"italic\"");
    }
    if style.mods.contains(Modifiers::UNDERLINE) || style.mods.contains(Modifiers::UNDERCURL) {
        attrs.push_str(" text-decoration=\"underline\"");
    }
    let _ = writeln!(
        out,
        "<text x=\"{tx}\" y=\"{ty}\" fill=\"{}\" xml:space=\"preserve\"{attrs}>{}</text>",
        hex(fg),
        escape_xml(text)
    );
}

fn cell(s: &Surface, x: u16, y: u16) -> &Cell {
    s.get(x, y).expect("callers iterate inside the area")
}

fn hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::rect::Rect;
    use crate::ui::style::{Color, Style};

    #[test]
    fn svg_contains_text_colors_and_cursor() {
        let mut s = Surface::new(Rect::new(0, 0, 6, 2));
        s.set_str(0, 0, "a<b", Style::new().fg(Color::hex(0xff_00_00)), 6);
        s.set_str(0, 1, "日", Style::new().bg(Color::hex(0x00_00_ff)), 6);
        let svg = surface_to_svg(&s, Some((1, 0)), SvgColors::default());
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("a&lt;b"), "text is escaped");
        assert!(svg.contains("#ff0000") && svg.contains("#0000ff"));
        assert!(svg.contains(">日</text>"));
        assert!(svg.contains("class=\"cursor\""));
    }
}
