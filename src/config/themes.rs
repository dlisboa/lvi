//! Built-in themes. Phase 3 adds a light theme and a palette system.

use crate::ui::style::{Color, Style};
use crate::ui::theme::Theme;

const BG: Color = Color::hex(0x1a_1b_26);
const BG_DARK: Color = Color::hex(0x16_16_1e);
const BG_STATUS: Color = Color::hex(0x1f_23_35);
const BG_HIGHLIGHT: Color = Color::hex(0x29_2e_42);
const FG: Color = Color::hex(0xc0_ca_f5);
const FG_STATUS: Color = Color::hex(0xa9_b1_d6);
const FG_GUTTER: Color = Color::hex(0x3b_42_61);
const FG_DIM: Color = Color::hex(0x73_7a_a2);
const FG_INACTIVE: Color = Color::hex(0x54_5c_7e);
const BLUE: Color = Color::hex(0x7a_a2_f7);
const GREEN: Color = Color::hex(0x9e_ce_6a);
const YELLOW: Color = Color::hex(0xe0_af_68);
const RED: Color = Color::hex(0xf7_76_8e);
const PURPLE: Color = Color::hex(0xbb_9a_f7);
const CYAN: Color = Color::hex(0x7d_cf_ff);
const SEARCH: Color = Color::hex(0x3d_59_a1);
const SELECTION: Color = Color::hex(0x28_34_57);

/// The default dark theme: a calm night palette.
pub fn default_dark() -> Theme {
    let pill = |bg: Color| Style::new().fg(BG).bg(bg).bold();
    Theme {
        text: Style::new().fg(FG).bg(BG),
        gutter: Style::new().fg(FG_GUTTER),
        gutter_current: Style::new().fg(FG_DIM),
        cursorline: Style::new().bg(BG_HIGHLIGHT),
        status_normal: pill(BLUE),
        status_insert: pill(GREEN),
        status_command: pill(YELLOW),
        status_visual: pill(PURPLE),
        status_replace: pill(RED),
        status_text: Style::new().fg(FG_STATUS).bg(BG_STATUS),
        status_inactive: Style::new().fg(FG_INACTIVE).bg(BG_DARK),
        message_info: Style::new().fg(CYAN),
        message_error: Style::new().fg(RED).bold(),
        search_match: Style::new().bg(SEARCH),
        selection: Style::new().bg(SELECTION),
        tilde: Style::new().fg(FG_GUTTER),
        popup: Style::new().fg(FG).bg(BG_STATUS),
        popup_border: Style::new().fg(BLUE).bg(BG_STATUS),
        popup_selected: Style::new().fg(FG).bg(SELECTION).bold(),
        which_key_key: Style::new().fg(YELLOW).bg(BG_STATUS).bold(),
        secondary_cursor: Style::new().fg(BG).bg(FG_DIM),
        diagnostic_error: Style::new().fg(RED),
        diagnostic_warning: Style::new().fg(YELLOW),
        diagnostic_info: Style::new().fg(BLUE),
    }
}
