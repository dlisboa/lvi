//! The `lvi` binary. It parses the command line and starts the editor.
//!
//! For now it only prints the version. Task 1.12 adds the real start-up.

fn main() {
    println!("lvi {}", lvi::VERSION);
}
