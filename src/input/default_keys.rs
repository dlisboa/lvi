//! The default key bindings. `user_config.rs` can change them.
//!
//! The generated reference `docs/reference/keys.md` (Task 1.12) lists
//! them with their docs.

use super::keymap::{Action, CharTarget, Keymap, Keymaps};
use crate::commands::{Operator, cmdline, edit, insert, normal, scroll, search};
use crate::core::motion::Motion;

/// All default keymaps.
pub fn default_keymaps() -> Keymaps {
    let mut maps = Keymaps::default();
    bind_motions(&mut maps.normal);
    bind_motions(&mut maps.operator_pending);
    bind_operators(&mut maps.normal);
    maps.normal
        .bind("<Esc>", Action::Command(&normal::collapse_cursors));
    bind_edits(&mut maps.normal);
    bind_insert_entries(&mut maps.normal);
    bind_scroll_and_search(&mut maps.normal);
    bind_search_motions(&mut maps.operator_pending);
    bind_insert_mode(&mut maps.insert);
    maps
}

/// The motions. Normal mode and operator-pending mode share them.
fn bind_motions(map: &mut Keymap) {
    let motions = [
        ("h", Motion::Left),
        ("<Left>", Motion::Left),
        ("<BS>", Motion::Left),
        ("l", Motion::Right),
        ("<Right>", Motion::Right),
        ("<Space>", Motion::Right),
        ("j", Motion::Down),
        ("<Down>", Motion::Down),
        ("k", Motion::Up),
        ("<Up>", Motion::Up),
        ("w", Motion::WordStart { big: false }),
        ("W", Motion::WordStart { big: true }),
        ("e", Motion::WordEnd { big: false }),
        ("E", Motion::WordEnd { big: true }),
        ("b", Motion::WordBack { big: false }),
        ("B", Motion::WordBack { big: true }),
        ("0", Motion::LineStart),
        ("<Home>", Motion::LineStart),
        ("^", Motion::FirstNonBlank),
        ("$", Motion::LineEnd),
        ("<End>", Motion::LineEnd),
        ("G", Motion::FileEnd),
        ("gg", Motion::FileStart),
        (";", Motion::RepeatFind { reverse: false }),
        (",", Motion::RepeatFind { reverse: true }),
        ("%", Motion::MatchPair),
    ];
    for (keys, motion) in motions {
        map.bind(keys, Action::Motion(motion));
    }
    for (keys, forward, till) in [
        ("f", true, false),
        ("t", true, true),
        ("F", false, false),
        ("T", false, true),
    ] {
        map.bind(keys, Action::AwaitChar(CharTarget::Find { forward, till }));
    }
    map.label("g", "goto");
}

/// The operators. They wait for a motion.
fn bind_operators(map: &mut Keymap) {
    map.bind("d", Action::Operator(Operator::Delete));
    map.bind("c", Action::Operator(Operator::Change));
    map.bind("y", Action::Operator(Operator::Yank));
}

/// The simple edit commands.
fn bind_edits(map: &mut Keymap) {
    let commands = [
        ("x", &edit::delete_char),
        ("<Del>", &edit::delete_char),
        ("X", &edit::delete_char_before),
        ("D", &edit::delete_to_eol),
        ("C", &edit::change_to_eol),
        ("Y", &edit::yank_line),
        ("s", &edit::substitute_char),
        ("p", &edit::paste_after),
        ("P", &edit::paste_before),
        ("J", &edit::join_lines),
        ("u", &edit::undo),
        ("<C-r>", &edit::redo),
    ];
    for (keys, command) in commands {
        map.bind(keys, Action::Command(command));
    }
    map.bind(
        "r",
        Action::AwaitChar(CharTarget::Command(&edit::replace_char)),
    );
}

/// The commands that enter insert mode.
fn bind_insert_entries(map: &mut Keymap) {
    let commands = [
        ("i", &insert::insert_before),
        ("<Insert>", &insert::insert_before),
        ("a", &insert::insert_after),
        ("I", &insert::insert_line_start),
        ("A", &insert::insert_line_end),
        ("o", &insert::open_below),
        ("O", &insert::open_above),
    ];
    for (keys, command) in commands {
        map.bind(keys, Action::Command(command));
    }
}

/// Scrolling, search and the command line.
fn bind_scroll_and_search(map: &mut Keymap) {
    let commands = [
        ("<C-d>", &scroll::scroll_half_down),
        ("<C-u>", &scroll::scroll_half_up),
        ("<C-f>", &scroll::scroll_page_down),
        ("<PageDown>", &scroll::scroll_page_down),
        ("<C-b>", &scroll::scroll_page_up),
        ("<PageUp>", &scroll::scroll_page_up),
        ("<C-e>", &scroll::scroll_line_down),
        ("<C-y>", &scroll::scroll_line_up),
        ("zz", &scroll::scroll_cursor_center),
        ("zt", &scroll::scroll_cursor_top),
        ("zb", &scroll::scroll_cursor_bottom),
        ("n", &search::search_next),
        ("N", &search::search_prev),
        (":", &cmdline::open_ex),
    ];
    for (keys, command) in commands {
        map.bind(keys, Action::Command(command));
    }
    map.label("z", "view");
    map.bind("/", Action::Search { forward: true });
    map.bind("?", Action::Search { forward: false });
}

/// Search motions after an operator: `dn`, `d/foo<CR>`.
fn bind_search_motions(map: &mut Keymap) {
    map.bind("n", Action::Motion(Motion::SearchNext { reverse: false }));
    map.bind("N", Action::Motion(Motion::SearchNext { reverse: true }));
    map.bind("/", Action::Search { forward: true });
    map.bind("?", Action::Search { forward: false });
}

/// The special keys of insert mode. Other plain keys insert themselves.
fn bind_insert_mode(map: &mut Keymap) {
    let commands = [
        ("<CR>", &insert::insert_newline),
        ("<BS>", &insert::delete_backward),
        ("<C-h>", &insert::delete_backward),
        ("<Del>", &insert::delete_forward),
        ("<Tab>", &insert::insert_tab),
        ("<C-w>", &insert::delete_word_backward),
        ("<C-u>", &insert::delete_to_line_start),
        ("<Left>", &insert::move_left),
        ("<Right>", &insert::move_right),
        ("<Up>", &insert::move_up),
        ("<Down>", &insert::move_down),
        ("<Home>", &insert::move_line_start),
        ("<End>", &insert::move_line_end),
    ];
    for (keys, command) in commands {
        map.bind(keys, Action::Command(command));
    }
}
