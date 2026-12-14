//! The text that an agent gets: the prompt of the user, then what lvi
//! knows about the place of the user.

use std::path::Path;

/// What lvi knows when the user starts a task.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    /// The file of the focused buffer, if it has one.
    pub file: Option<String>,
    /// The cursor line (from 1) and column (from 1).
    pub cursor: Option<(usize, usize)>,
    /// The project root.
    pub root: Option<String>,
    /// The lines of a range: the first line, the last line (from 1) and
    /// their text.
    pub selection: Option<(usize, usize, String)>,
    /// The diagnostics of the cursor line, or of the lines of the range.
    pub diagnostics: Vec<String>,
}

/// The longest selection that goes to the agent, in bytes.
pub const SELECTION_CAP: usize = 20_000;

/// The most diagnostics that go to the agent.
pub const DIAGNOSTICS_CAP: usize = 20;

impl Context {
    /// The context of a buffer: `path` is shown relative to `root` when it
    /// is inside it.
    pub fn new(path: Option<&Path>, root: Option<&Path>, cursor: (usize, usize)) -> Self {
        let shown = |p: &Path| p.display().to_string();
        let file = path.map(|p| match root.and_then(|r| p.strip_prefix(r).ok()) {
            Some(rel) => shown(rel),
            None => shown(p),
        });
        let cursor = file.is_some().then_some(cursor);
        Context {
            file,
            cursor,
            root: root.map(shown),
            selection: None,
            diagnostics: Vec::new(),
        }
    }
}

/// The text for the agent: `prompt`, a blank line, and the context.
pub fn build(prompt: &str, context: &Context) -> String {
    let mut facts = Vec::new();
    if let Some(file) = &context.file {
        match context.cursor {
            Some((line, col)) => facts.push(format!("- File: {file} (line {line}, column {col})")),
            None => facts.push(format!("- File: {file}")),
        }
    }
    if let Some(root) = &context.root {
        facts.push(format!("- Project root: {root}"));
    }
    if let Some((first, last, text)) = &context.selection {
        let lines = if first == last {
            format!("line {first}")
        } else {
            format!("lines {first}-{last}")
        };
        facts.push(format!(
            "- Selected {lines}:\n```\n{}\n```",
            text.trim_end()
        ));
    }
    if !context.diagnostics.is_empty() {
        facts.push("- Diagnostics:".to_string());
        facts.extend(context.diagnostics.iter().map(|d| format!("  - {d}")));
    }
    if facts.is_empty() {
        return prompt.to_string();
    }
    format!(
        "{prompt}\n\nContext from the editor lvi:\n{}\n",
        facts.join("\n")
    )
}

/// `text` cut to `SELECTION_CAP` bytes at a line end, with a note.
pub fn cap_selection(text: &str) -> String {
    if text.len() <= SELECTION_CAP {
        return text.to_string();
    }
    let mut end = SELECTION_CAP;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind('\n').unwrap_or(end);
    format!("{}\n[cut: the selection is longer]", &text[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_with_and_without_context() {
        assert_eq!(build("fix it", &Context::default()), "fix it");
        let cx = Context::new(
            Some(Path::new("/p/src/a.rs")),
            Some(Path::new("/p")),
            (42, 5),
        );
        assert_eq!(
            build("fix it", &cx),
            "fix it\n\nContext from the editor lvi:\n\
             - File: src/a.rs (line 42, column 5)\n- Project root: /p\n"
        );
    }

    #[test]
    fn selection_and_diagnostics() {
        let cx = Context {
            selection: Some((3, 4, "let a = 1;\nlet b = a +;\n".into())),
            diagnostics: vec!["line 4: error: expected expression (rustc)".into()],
            ..Context::default()
        };
        assert_eq!(
            build("fix", &cx),
            "fix\n\nContext from the editor lvi:\n\
             - Selected lines 3-4:\n```\nlet a = 1;\nlet b = a +;\n```\n\
             - Diagnostics:\n  - line 4: error: expected expression (rustc)\n"
        );
        let one = Context {
            selection: Some((7, 7, "x\n".into())),
            ..Context::default()
        };
        assert!(build("p", &one).contains("- Selected line 7:\n```\nx\n```"));
    }

    #[test]
    fn a_long_selection_is_cut_at_a_line_end() {
        let long = "abcdefghij\n".repeat(5000);
        let cut = cap_selection(&long);
        assert!(cut.len() < SELECTION_CAP + 50);
        assert!(cut.ends_with("\n[cut: the selection is longer]"));
        assert!(cut.starts_with("abcdefghij\nabcdefghij"));
        assert_eq!(cap_selection("short\n"), "short\n");
    }

    #[test]
    fn no_file_no_cursor() {
        let cx = Context::new(None, Some(Path::new("/p")), (1, 1));
        assert_eq!(cx.cursor, None);
        assert!(build("x", &cx).ends_with("- Project root: /p\n"));
    }
}
