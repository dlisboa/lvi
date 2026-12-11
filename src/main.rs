//! The `lvi` binary. It parses the command line and starts the editor.
//!
//! Task 1.12 adds the editor start-up. For now:
//!
//! - `lvi --version` prints the version.
//! - `lvi --keytest` prints each decoded key (see `term::keytest`).

use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--keytest") {
        return match lvi::term::keytest::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("lvi: {e}");
                ExitCode::FAILURE
            }
        };
    }
    println!("lvi {}", lvi::VERSION);
    ExitCode::SUCCESS
}
