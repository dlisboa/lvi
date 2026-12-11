//! Developer tasks for lvi. Run them with `cargo xtask <task>`.
//!
//! The `xtask` pattern keeps build scripts in Rust, so the project needs no
//! Makefile and no shell scripts. Each task is one function.
//!
//! Tasks:
//! - `check`: run `cargo fmt --check`, `cargo clippy` and `cargo test`.

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    let result = match task.as_deref() {
        Some("check") => check(),
        _ => {
            eprintln!("usage: cargo xtask <check>");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Run the formatter check, the linter and all tests. Stop at the first failure.
fn check() -> Result<(), String> {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    cargo(&["test", "--workspace", "--quiet"])
}

/// Run one `cargo` command and turn a non-zero exit status into an error.
fn cargo(args: &[&str]) -> Result<(), String> {
    let status = Command::new(env!("CARGO"))
        .args(args)
        .status()
        .map_err(|e| format!("cannot start cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo {}` failed", args.join(" ")))
    }
}
