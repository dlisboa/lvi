//! The default key bindings. `user_config.rs` can change them.
//!
//! The generated reference `docs/reference/keys.md` (Task 1.12) lists
//! them with their docs.

use super::keymap::{Action, CharTarget, Keymap, Keymaps};
use crate::commands::{Operator, edit, normal};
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
