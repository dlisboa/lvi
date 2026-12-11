//! The help database: the files of `help/`, packed into the binary.
//!
//! ```text
//! help/**/*.md ──build.rs──▶ OUT_DIR/help.lz ──include_bytes!──▶ ARCHIVE
//!                                                   │ first use: lz::decompress, parse
//!                                                   ▼
//!                                         files(): Vec<HelpFile>
//! ```
//!
//! Each file is Markdown with an optional front matter block for extra
//! tags:
//!
//! ```text
//! ---
//! tags: dd D
//! ---
//! # d: delete
//! ...
//! ```
//!
//! The file path (`ex/bdelete.md`) names the thing that the file explains;
//! `commands::help` maps commands, keys and options to paths. This module
//! knows nothing about them. See `docs/help.md` for the format.

pub mod lz;

use std::sync::LazyLock;

/// The compressed archive that `build.rs` made.
static ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/help.lz"));

/// One help file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpFile {
    /// The path under `help/`, for example `ex/bdelete.md`.
    pub path: String,
    /// The tags of the front matter.
    pub tags: Vec<String>,
    /// The text of the first `# ` heading, without the `# `.
    pub title: String,
    /// The text after the front matter.
    pub body: String,
}

static FILES: LazyLock<Vec<HelpFile>> = LazyLock::new(|| {
    let archive = lz::decompress(ARCHIVE).expect("build.rs wrote a valid archive");
    unpack(&archive)
});

/// All help files, in path order.
pub fn files() -> &'static [HelpFile] {
    &FILES
}

/// The help file at `path`.
pub fn file(path: &str) -> Option<&'static HelpFile> {
    files().iter().find(|f| f.path == path)
}

/// Split the decompressed archive into files. See `build.rs` for the
/// layout.
fn unpack(mut archive: &[u8]) -> Vec<HelpFile> {
    let mut files = Vec::new();
    while let (Some(path), Some(text)) = (take(&mut archive), take(&mut archive)) {
        let path = String::from_utf8_lossy(path).into_owned();
        files.push(parse(path, &String::from_utf8_lossy(text)));
    }
    files
}

/// Take one length-prefixed item off the front of `archive`.
fn take<'a>(archive: &mut &'a [u8]) -> Option<&'a [u8]> {
    let len = u32::from_le_bytes(archive.get(..4)?.try_into().ok()?);
    let len = usize::try_from(len).ok()?;
    let item = archive.get(4..4 + len)?;
    *archive = &archive[4 + len..];
    Some(item)
}

/// Parse a help file: the front matter, the title and the body.
pub fn parse(path: String, text: &str) -> HelpFile {
    let (tags, body) = split_front_matter(text);
    let title = body
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or(&path)
        .trim()
        .to_string();
    HelpFile {
        path,
        tags,
        title,
        body: body.to_string(),
    }
}

/// The tags of a leading `---` block, and the text after it.
fn split_front_matter(text: &str) -> (Vec<String>, &str) {
    let Some(rest) = text.strip_prefix("---\n") else {
        return (Vec::new(), text);
    };
    let Some(end) = rest.find("\n---\n") else {
        return (Vec::new(), text);
    };
    let tags = rest[..end]
        .lines()
        .filter_map(|l| l.strip_prefix("tags:"))
        .flat_map(str::split_whitespace)
        .map(str::to_string)
        .collect();
    (tags, rest[end + 5..].trim_start_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_and_title() {
        let f = parse(
            "operators/delete.md".into(),
            "---\ntags: dd D\n---\n\n# d: delete\n\nText.\n",
        );
        assert_eq!(f.tags, ["dd", "D"]);
        assert_eq!(f.title, "d: delete");
        assert_eq!(f.body, "# d: delete\n\nText.\n");
        let plain = parse("x.md".into(), "# Title\n");
        assert_eq!(plain.tags.len(), 0);
    }

    #[test]
    fn archive_has_the_index() {
        assert!(file("index.md").is_some(), "help/index.md is packed");
    }
}
