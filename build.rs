//! Pack the help files of `help/` into one compressed archive.
//!
//! The archive is the concatenation, in path order, of
//! `u32 LE path length, path, u32 LE text length, text` for each `.md`
//! file, compressed with `src/help/lz.rs`. `src/help/mod.rs` includes it
//! with `include_bytes!`. See `docs/help.md`.

use std::fs;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
#[path = "src/help/lz.rs"]
mod lz;

fn main() {
    println!("cargo:rerun-if-changed=help");
    println!("cargo:rerun-if-changed=src/help/lz.rs");
    let root = Path::new("help");
    let mut files = Vec::new();
    collect(root, &mut files);
    files.sort();
    let mut archive = Vec::new();
    for path in files {
        let name = path
            .strip_prefix(root)
            .expect("under help/")
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read(&path).expect("read a help file");
        push(&mut archive, name.as_bytes());
        push(&mut archive, &text);
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(out.join("help.lz"), lz::compress(&archive)).expect("write the help archive");
}

/// Add `bytes` with a u32 length in front.
fn push(archive: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).expect("a help file under 4 GiB");
    archive.extend_from_slice(&len.to_le_bytes());
    archive.extend_from_slice(bytes);
}

/// All `.md` files under `dir`.
fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
}
