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
}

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
    if facts.is_empty() {
        return prompt.to_string();
    }
    format!(
        "{prompt}\n\nContext from the editor lvi:\n{}\n",
        facts.join("\n")
    )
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
    fn no_file_no_cursor() {
        let cx = Context::new(None, Some(Path::new("/p")), (1, 1));
        assert_eq!(cx.cursor, None);
        assert!(build("x", &cx).ends_with("- Project root: /p\n"));
    }
}
