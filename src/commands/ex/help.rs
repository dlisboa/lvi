//! `:help [tag]`. The lookup and the window are in `commands::help`.

use super::{ExArgs, ExCommand};
use crate::editor::Editor;

/// The commands of this module.
pub static COMMANDS: [ExCommand; 1] = [ExCommand {
    name: "help",
    abbrev: "h",
    aliases: &[],
    doc: "Show the help for a tag, or the help index",
    bang: false,
    takes_args: true,
    run: help,
}];

#[expect(
    clippy::unnecessary_wraps,
    reason = "every ex command has the ExFn signature"
)]
fn help(editor: &mut Editor, args: &ExArgs) -> Result<(), String> {
    crate::commands::help::open(editor, &args.args);
    Ok(())
}
