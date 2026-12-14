//! Mouse events, as the terminal reports them (SGR mode, `docs/terminal.md`).

/// What the mouse did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseKind {
    /// The left button went down.
    Down,
    /// The mouse moved with the left button down.
    Drag,
    /// The left button went up.
    Up,
    /// The wheel turned away from the user: the text moves down.
    ScrollUp,
    /// The wheel turned toward the user: the text moves up.
    ScrollDown,
}

/// One mouse event, with the cell under the pointer counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseEvent {
    /// What happened.
    pub kind: MouseKind,
    /// The column of the cell.
    pub x: u16,
    /// The row of the cell.
    pub y: u16,
}

impl MouseEvent {
    /// The event for SGR report `CSI < code ; x ; y final`. `x` and `y` count
    /// from 1. `final_byte` is `M` (press, motion, wheel) or `m` (release).
    /// Only the left button and the wheel give an event: the other buttons
    /// give `None`.
    pub fn from_sgr(code: u16, x: u16, y: u16, final_byte: u8) -> Option<Self> {
        const WHEEL: u16 = 64;
        const MOTION: u16 = 32;
        // Bits 2 to 4 are Shift, Alt and Ctrl: an event with a modifier
        // is not for vibi. The low two bits are the button.
        if code & 0b1_1100 != 0 {
            return None;
        }
        let kind = match (code & WHEEL != 0, code & 0b11, code & MOTION != 0) {
            (true, 0, _) => MouseKind::ScrollUp,
            (true, 1, _) => MouseKind::ScrollDown,
            (false, 0, true) => MouseKind::Drag,
            (false, 0, false) if final_byte == b'M' => MouseKind::Down,
            (false, 0 | 3, false) if final_byte == b'm' => MouseKind::Up,
            _ => return None,
        };
        Some(Self {
            kind,
            x: x.saturating_sub(1),
            y: y.saturating_sub(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(code: u16, fin: u8) -> Option<MouseKind> {
        MouseEvent::from_sgr(code, 5, 3, fin).map(|e| e.kind)
    }

    #[test]
    fn left_button() {
        assert_eq!(kind(0, b'M'), Some(MouseKind::Down));
        assert_eq!(kind(32, b'M'), Some(MouseKind::Drag));
        assert_eq!(kind(0, b'm'), Some(MouseKind::Up));
    }

    #[test]
    fn wheel_and_other_buttons() {
        assert_eq!(kind(64, b'M'), Some(MouseKind::ScrollUp));
        assert_eq!(kind(65, b'M'), Some(MouseKind::ScrollDown));
        assert_eq!(kind(1, b'M'), None);
        assert_eq!(kind(2, b'M'), None);
        assert_eq!(kind(35, b'M'), None);
    }

    #[test]
    fn cells_count_from_zero() {
        let e = MouseEvent::from_sgr(0, 5, 3, b'M').expect("a press");
        assert_eq!((e.x, e.y), (4, 2));
    }
}
