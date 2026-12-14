//! A VT parser for exactly the escape sequences that vibi writes.
//!
//! The pty tests and `cargo xtask shot` feed vibi's output to `Screen`,
//! which rebuilds the frame as a `Surface`. Then tests can read the
//! screen as text, and `xtask` can export it as SVG and PNG.
//!
//! The parser accepts only the sequences in `docs/terminal.md`. Any other
//! sequence goes to `unsupported`, so a test can fail when vibi writes an
//! undocumented sequence.

use crate::core::rect::Rect;
use crate::ui::cursor::CursorShape;
use crate::ui::style::{Color, Modifiers, Style};
use crate::ui::surface::Surface;

/// The terminal state that vibi's output builds.
#[derive(Debug, Clone)]
pub struct Screen {
    /// The cells.
    pub surface: Surface,
    /// The cursor cell.
    pub cursor: (u16, u16),
    /// True if the cursor is visible.
    pub cursor_visible: bool,
    /// The cursor shape.
    pub shape: CursorShape,
    /// True while the alternate screen is on.
    pub alt_screen: bool,
    /// Each sequence that `docs/terminal.md` does not list.
    pub unsupported: Vec<String>,
    style: Style,
    pending: Vec<u8>,
}

impl Screen {
    /// A blank screen of `w` × `h` cells.
    pub fn new(w: u16, h: u16) -> Self {
        Self {
            surface: Surface::new(Rect::new(0, 0, w, h)),
            cursor: (0, 0),
            cursor_visible: true,
            shape: CursorShape::Block,
            alt_screen: false,
            unsupported: Vec::new(),
            style: Style::new(),
            pending: Vec::new(),
        }
    }

    /// The cursor cell if the cursor is visible.
    pub fn visible_cursor(&self) -> Option<(u16, u16)> {
        self.cursor_visible.then_some(self.cursor)
    }

    /// Process bytes. Bytes of an incomplete sequence wait for the next call.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
        let data = std::mem::take(&mut self.pending);
        let mut i = 0;
        while i < data.len() {
            let Some(n) = self.step(&data[i..]) else {
                self.pending = data[i..].to_vec();
                return;
            };
            i += n;
        }
    }

    /// Handle one sequence or char. Return the bytes used, or `None` if the
    /// data ends inside it.
    fn step(&mut self, data: &[u8]) -> Option<usize> {
        if data[0] == 0x1b {
            return self.escape(data);
        }
        let len = utf8_len(data[0]);
        if data.len() < len {
            return None;
        }
        let text = String::from_utf8_lossy(&data[..len]).into_owned();
        if text.chars().all(|c| !c.is_control()) {
            self.cursor.0 = self.surface.set_str(
                self.cursor.0,
                self.cursor.1,
                &text,
                self.style,
                self.surface.area.right(),
            );
        } else {
            self.unsupported.push(format!("control {text:?}"));
        }
        Some(len)
    }

    fn escape(&mut self, data: &[u8]) -> Option<usize> {
        if data.len() < 2 {
            return None;
        }
        if data[1] == b']' {
            return self.osc(data);
        }
        if data[1] != b'[' {
            self.unsupported
                .push(format!("ESC {:?}", char::from(data[1])));
            return Some(2);
        }
        let end = data
            .iter()
            .skip(2)
            .position(|b| (0x40..=0x7e).contains(b))?
            + 2;
        let params = String::from_utf8_lossy(&data[2..end]).into_owned();
        self.csi(&params, char::from(data[end]));
        Some(end + 1)
    }

    /// An OSC string, up to `ESC \\` or BEL. Only the background query
    /// (`OSC 11 ; ?`, `term::probe`) is known; the test terminal does not
    /// answer it, as a terminal without OSC 11 would not.
    fn osc(&mut self, data: &[u8]) -> Option<usize> {
        let body = &data[2..];
        let (len, end) = match body.iter().position(|&b| b == 0x07 || b == 0x1b) {
            Some(i) if body[i] == 0x07 => (i, i + 1),
            Some(i) if body.get(i + 1) == Some(&b'\\') => (i, i + 2),
            Some(i) if i + 1 < body.len() => (i, i + 1),
            _ => return None,
        };
        let text = String::from_utf8_lossy(&body[..len]).into_owned();
        if text != "11;?" {
            self.unsupported.push(format!("OSC {text}"));
        }
        Some(2 + end)
    }

    /// Apply one CSI sequence. See the table in `docs/terminal.md`.
    fn csi(&mut self, params: &str, fin: char) {
        match (params, fin) {
            ("?1049", 'h') => self.alt_screen = true,
            ("?1049", 'l') => self.alt_screen = false,
            ("?25", 'l') => self.cursor_visible = false,
            ("?25", 'h') => self.cursor_visible = true,
            ("?2026" | "?2004" | "?1004" | "?2031" | "?1002" | "?1006", 'h' | 'l')
            | ("", 'c')
            | (">1" | "<", 'u') => {}
            ("2", 'J') => self.surface.reset(),
            ("2 " | "0 ", 'q') => self.shape = CursorShape::Block,
            ("6 ", 'q') => self.shape = CursorShape::Bar,
            ("4 ", 'q') => self.shape = CursorShape::Underline,
            (p, 'H') => self.move_cursor(p),
            (p, 'm') => self.sgr(p),
            (p, f) => self.unsupported.push(format!("CSI {p}{f}")),
        }
    }

    fn move_cursor(&mut self, params: &str) {
        let mut parts = params
            .split(';')
            .map(|p| p.parse::<u16>().unwrap_or(1).max(1));
        let row = parts.next().unwrap_or(1);
        let col = parts.next().unwrap_or(1);
        self.cursor = (col - 1, row - 1);
    }

    /// Apply an SGR sequence: attributes and colors.
    fn sgr(&mut self, params: &str) {
        let mut parts = params.split(';').peekable();
        while let Some(part) = parts.next() {
            match part {
                "" | "0" => self.style = Style::new(),
                "1" => self.style = self.style.add(Modifiers::BOLD),
                "2" => self.style = self.style.add(Modifiers::DIM),
                "3" => self.style = self.style.add(Modifiers::ITALIC),
                "4" => self.style = self.style.add(Modifiers::UNDERLINE),
                "4:3" => self.style = self.style.add(Modifiers::UNDERCURL),
                "7" => self.style = self.style.add(Modifiers::REVERSE),
                "38" | "48" | "58" => {
                    let color = read_color(&mut parts);
                    match (part, color) {
                        ("38", Some(c)) => self.style.fg = Some(c),
                        ("48", Some(c)) => self.style.bg = Some(c),
                        ("58", Some(c)) => self.style.underline_color = Some(c),
                        _ => self.unsupported.push(format!("SGR {params}")),
                    }
                }
                other => self.unsupported.push(format!("SGR {other}")),
            }
        }
    }
}

/// Read `5;n` or `2;r;g;b` after 38, 48 or 58.
fn read_color<'a>(parts: &mut impl Iterator<Item = &'a str>) -> Option<Color> {
    let mut num = || parts.next().and_then(|p| p.parse::<u8>().ok());
    match num()? {
        5 => Some(Color::Indexed(num()?)),
        2 => Some(Color::Rgb(num()?, num()?, num()?)),
        _ => None,
    }
}

fn utf8_len(first: u8) -> usize {
    match first {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cup_and_text() {
        let mut s = Screen::new(10, 3);
        s.feed(b"\x1b[2;3Hab\x1b[1;1H\xe6\x97\xa5");
        assert_eq!(s.surface.to_text(), "日\n  ab");
        assert_eq!(s.cursor, (2, 0));
    }

    #[test]
    fn sgr_truecolor() {
        let mut s = Screen::new(4, 1);
        s.feed(b"\x1b[0;1;38;2;1;2;3;48;5;4mx\x1b[0m");
        let cell = s.surface.get(0, 0).expect("cell");
        assert_eq!(cell.style.fg, Some(Color::Rgb(1, 2, 3)));
        assert_eq!(cell.style.bg, Some(Color::Indexed(4)));
        assert!(cell.style.mods.contains(Modifiers::BOLD));
        assert_eq!(s.unsupported, Vec::<String>::new());
    }

    #[test]
    fn split_sequences_and_unknown_ones() {
        let mut s = Screen::new(4, 1);
        s.feed(b"\x1b[?10");
        s.feed(b"49h\x1b[6 q\x1b[5n");
        assert!(s.alt_screen);
        assert_eq!(s.shape, CursorShape::Bar);
        assert_eq!(s.unsupported, vec!["CSI 5n".to_string()]);
    }
}
