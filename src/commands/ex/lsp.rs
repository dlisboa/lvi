//! Ex commands for the language server of the current buffer. The app
//! does the work (`ExRequest::Lsp`), because only it holds the servers.

use super::{ExArgs, ExCommand};
use crate::editor::{Editor, ExRequest, LspAction};

/// The commands of this module, in match order.
pub static COMMANDS: [ExCommand; 3] = [
    ExCommand {
        name: "lsp-log",
        abbrev: "lsp-log",
        aliases: &[],
        doc: "Open the log (stderr) of the language server of this buffer",
        bang: false,
        takes_args: false,
        run: |editor, args| request(editor, args, LspAction::Log),
    },
    ExCommand {
        name: "lsp-restart",
        abbrev: "lsp-restart",
        aliases: &[],
        doc: "Restart the language server of this buffer",
        bang: false,
        takes_args: false,
        run: |editor, args| request(editor, args, LspAction::Restart),
    },
    ExCommand {
        name: "lsp-stop",
        abbrev: "lsp-stop",
        aliases: &[],
        doc: "Stop the language server of this buffer",
        bang: false,
        takes_args: false,
        run: |editor, args| request(editor, args, LspAction::Stop),
    },
];

#[expect(
    clippy::unnecessary_wraps,
    reason = "every ex command has the ExFn signature"
)]
fn request(editor: &mut Editor, _args: &ExArgs, action: LspAction) -> Result<(), String> {
    editor.ex_requests.push(ExRequest::Lsp(action));
    Ok(())
}
