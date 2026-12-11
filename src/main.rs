//! The `lvi` binary: parse the command line and start the editor.
//!
//! ```text
//! lvi [FILE]        edit FILE (a missing file opens as a new buffer)
//! lvi --version     print the version
//! lvi --keytest     print each decoded key (see term::keytest)
//! ```
//!
//! Task 1.12 adds `--headless` and `--health`.

use std::path::Path;
use std::process::ExitCode;

use lvi::config::Config;
use lvi::editor::Editor;

const USAGE: &str = "usage: lvi [FILE] | --version | --keytest";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--version"] => {
            println!("lvi {}", lvi::VERSION);
            Ok(())
        }
        ["--keytest"] => lvi::term::keytest::run().map_err(|e| e.to_string()),
        [flag, ..] if flag.starts_with("--") => Err(USAGE.to_string()),
        [] => edit(None),
        [file] => edit(Some(Path::new(file))),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("lvi: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Start the editor in the terminal, with `file` open if given.
fn edit(file: Option<&Path>) -> Result<(), String> {
    let mut editor = Editor::new(Config::load());
    if let Some(path) = file {
        match editor.open_path(path) {
            Ok(message) => editor.set_info(message),
            Err(message) => editor.set_error(message),
        }
    }
    lvi::app::run_in_terminal(editor).map_err(|e| e.to_string())
}
