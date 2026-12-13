//! A document: the text of one file (or of a new buffer) and its history.
//!
//! `Document::apply` is the only function that changes the text. It
//! applies a changeset, records it in the history and maps the cursors.
//!
//! `open` reads a file and `save` writes it. `docs/walkthroughs/save-to-disk.md`
//! follows a save step by step. A save is atomic: lvi writes a temporary
//! file next to the target, calls `fsync`, and renames it over the target.
//! A crash during a save never leaves a half-written file.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ropey::Rope;

use crate::core::changeset::{Assoc, ChangeSet};
use crate::core::cursor::Cursors;
use crate::core::history::History;
use crate::core::line_ending::{self, LineEnding};
use crate::editor::git::{self, DiffKind};
use crate::editor::language::language_for;
use crate::editor::lsp_state::{Diagnostic, DocLsp, LspChange};
use crate::editor::tasks::TaskId;
use crate::syntax::Syntax;

/// A unique id for a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocId(pub u32);

/// The text of one buffer, with its file and its undo history.
#[derive(Debug)]
pub struct Document {
    /// The id.
    pub id: DocId,
    /// The text, always with LF line endings.
    pub text: Rope,
    /// The file, or `None` for a new buffer.
    pub path: Option<PathBuf>,
    /// The undo history.
    pub history: History,
    /// The line ending of the file on disk.
    pub line_ending: LineEnding,
    /// True if the file ended with a line break when it was read. A new
    /// buffer counts as true, so a save adds the final line break.
    pub had_final_newline: bool,
    /// The modification time of the file at the last read or save.
    pub mtime: Option<SystemTime>,
    /// The marks of this document: `a`–`z`, `A`–`Z`, and the special marks
    /// `'` (before the last jump) and `.` (the last change). Every edit
    /// maps them, so they follow their text.
    pub marks: BTreeMap<char, usize>,
    /// Positions that commands follow through edits, for example the lines
    /// that `:g` marks. Every edit maps them, as it maps the marks.
    pub tracked: Vec<usize>,
    /// The changesets applied since the last `Editor::sync_views`. The
    /// editor maps the cursors of the other views of this document through
    /// them.
    pub change_log: Vec<ChangeSet>,
    /// The diagnostics of the language server. Every edit maps them.
    pub diagnostics: Vec<Diagnostic>,
    /// The sync state, while a language server has the document open.
    pub lsp: Option<DocLsp>,
    /// The syntax tree, for a language with a grammar (`crate::syntax`).
    pub syntax: Option<Syntax>,
    /// For a task window (`:task-open`): the task that it shows. Like a
    /// help document, it is never modified. `Editor::sync_task_docs`
    /// writes its text.
    pub task: Option<TaskId>,
    /// The time on disk that the user already got a warning for, so that
    /// the same change gives one warning (`Editor::reload_changed_files`).
    pub disk_notice: Option<SystemTime>,
    /// True if a task window shows the diff of the task, not its log.
    pub task_diff: bool,
    /// The `Task::rev` that the text shows.
    pub task_rev: u64,
    /// For a help document (`:help`): its title. A help document is never
    /// modified, so `:q` closes it without a warning.
    pub help: Option<String>,
    /// True if the file is read-only.
    pub read_only: bool,
    /// Cached git branch name read from `.git/HEAD`.
    pub git_branch: Option<String>,
    /// Cached git diff marks per 0-based line, refreshed on save.
    pub diff_marks: BTreeMap<usize, DiffKind>,
    saved_revision: usize,
}

impl Document {
    /// An empty document with no file.
    pub fn scratch(id: DocId) -> Self {
        Self::from_str(id, "")
    }

    /// A document with `text` and no file. CRLF line endings are converted
    /// to LF, and the document remembers them for a save.
    pub fn from_str(id: DocId, text: &str) -> Self {
        let line_ending = line_ending::detect(text);
        let text = line_ending::normalize_to_lf(text.to_string());
        Self {
            id,
            had_final_newline: text.is_empty() || text.ends_with('\n'),
            text: Rope::from_str(&text),
            path: None,
            history: History::default(),
            line_ending,
            mtime: None,
            marks: BTreeMap::new(),
            tracked: Vec::new(),
            change_log: Vec::new(),
            diagnostics: Vec::new(),
            lsp: None,
            help: None,
            task: None,
            task_rev: 0,
            task_diff: false,
            disk_notice: None,
            read_only: false,
            git_branch: None,
            diff_marks: BTreeMap::new(),
            syntax: None,
            saved_revision: 0,
        }
    }

    /// Apply `cs` to the text, record it in the history and map `cursors`
    /// through it. If no history step is open, the change is its own step.
    pub fn apply(&mut self, cs: ChangeSet, cursors: &mut Cursors) {
        let own_step = !self.history.is_open();
        if own_step {
            self.history.begin_step(cursors);
        }
        let inverse = cs.invert(&self.text);
        if let Some(lsp) = &mut self.lsp {
            lsp.changes
                .push(LspChange::Edit(cs.clone(), self.text.clone()));
        }
        let old = self.syntax.is_some().then(|| self.text.clone());
        cs.apply(&mut self.text);
        if let (Some(syntax), Some(old)) = (&mut self.syntax, old) {
            syntax.update(&cs, &old, &self.text);
        }
        cursors.map(&cs);
        self.map_positions(&cs);
        if let Some(first) = cs.first_change() {
            self.marks.insert('.', cs.map_pos(first, Assoc::Before));
        }
        self.history.record(cs, inverse);
        if own_step {
            self.history.end_step(cursors);
        }
    }

    /// Map the marks and tracked positions through `cs`, and log it for
    /// the other views.
    fn map_positions(&mut self, cs: &ChangeSet) {
        for pos in self.marks.values_mut().chain(self.tracked.iter_mut()) {
            *pos = cs.map_pos(*pos, Assoc::Before);
        }
        for diag in &mut self.diagnostics {
            let start = cs.map_pos(diag.range.0, Assoc::After);
            let end = cs.map_pos(diag.range.1, Assoc::Before).max(start);
            diag.range = (start, end);
        }
        self.change_log.push(cs.clone());
    }

    /// Tell the language server to take the whole text at the next sync.
    /// Undo and redo use this: their changesets have no old text.
    pub fn note_full_change(&mut self) {
        if let Some(lsp) = &mut self.lsp {
            lsp.changes.push(LspChange::Full);
        }
        if let Some(syntax) = &mut self.syntax {
            syntax.reparse(&self.text, false);
        }
    }

    /// Parse the text with the grammar of `language` (an LSP language id).
    /// Return false if the language has a grammar but the text is too
    /// large for it.
    pub fn set_language(&mut self, language: Option<&str>) -> bool {
        self.syntax = language.and_then(|l| Syntax::parse(&self.text, l));
        let has_grammar = language
            .and_then(crate::syntax::languages::for_id)
            .is_some();
        self.syntax.is_some() || !has_grammar
    }

    /// Replace the whole text without an undo step, and forget the history.
    /// A task window uses this to show the log again, and a reload uses it
    /// to read a file that changed on disk. The language server gets the
    /// whole text at the next sync.
    pub fn reset_text(&mut self, text: &str) {
        let text = line_ending::normalize_to_lf(text.to_string());
        self.had_final_newline = text.is_empty() || text.ends_with('\n');
        self.text = Rope::from_str(&text);
        self.history = History::default();
        self.saved_revision = self.history.revision();
        self.tracked.clear();
        self.change_log.clear();
        self.note_full_change();
    }

    /// Undo one step. Return the cursors from before it.
    pub fn undo(&mut self) -> Option<Cursors> {
        let (cursors, applied) = self.history.undo(&mut self.text)?;
        for cs in &applied {
            self.map_positions(cs);
        }
        self.note_full_change();
        Some(cursors)
    }

    /// Redo one step. Return the cursors from after it.
    pub fn redo(&mut self) -> Option<Cursors> {
        let (cursors, applied) = self.history.redo(&mut self.text)?;
        for cs in &applied {
            self.map_positions(cs);
        }
        self.note_full_change();
        Some(cursors)
    }

    /// True if the text differs from the last save (or from the load).
    pub fn is_modified(&self) -> bool {
        self.help.is_none() && self.task.is_none() && self.history.revision() != self.saved_revision
    }

    /// Mark the current text as saved.
    pub fn mark_saved(&mut self) {
        self.saved_revision = self.history.revision();
    }

    /// Read the file at `path`. Return the document and the message for the
    /// user. A missing file gives an empty document with that path.
    ///
    /// # Errors
    ///
    /// Returns a message if the path is a directory, cannot be read, or is
    /// not valid UTF-8.
    pub fn open(id: DocId, path: &Path) -> Result<(Document, String), String> {
        let shown = path.display();
        if path.is_dir() {
            return Err(format!("\"{shown}\" is a directory"));
        }
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut doc = Document::scratch(id);
                doc.path = Some(path.to_path_buf());
                let message = format!("\"{}\" [New]", doc.display_name());
                return Ok((doc, message));
            }
            Err(e) => return Err(format!("\"{shown}\" {e}")),
        };
        if crate::startup::is_on() {
            crate::startup::mark(&format!("file: read {shown}"));
        }
        let text =
            String::from_utf8(bytes).map_err(|_| format!("\"{shown}\" is not valid UTF-8"))?;
        let mut doc = Document::from_str(id, &text);
        doc.path = Some(path.to_path_buf());
        doc.mtime = modified_time(path);
        doc.read_only = fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
        doc.refresh_git_branch();
        crate::startup::mark("file: git branch read");
        let language = language_for(path, text.lines().next().unwrap_or(""));
        let note = if doc.set_language(language) {
            ""
        } else {
            " (too large for syntax colors)"
        };
        let message = format!("\"{}\" {}{note}", doc.display_name(), count_label(&text));
        Ok((doc, message))
    }

    /// Write the text to `path`, or to the document's own path. `force`
    /// skips the check for a change on disk. Return the message for the
    /// user. A buffer with no path takes `path` as its path.
    ///
    /// # Errors
    ///
    /// Returns a message if there is no path, the file changed on disk
    /// since the last read (without `force`), or the write fails. The
    /// buffer does not change on an error.
    pub fn save(&mut self, path: Option<&Path>, force: bool) -> Result<String, String> {
        let target = path
            .map(Path::to_path_buf)
            .or_else(|| self.path.clone())
            .ok_or("E32: No file name")?;
        let own_file = self.path.as_deref() == Some(target.as_path());
        if own_file && !force && self.changed_on_disk(&target) {
            return Err(
                "WARNING: The file has been changed since reading it!!! (add ! to override)"
                    .to_string(),
            );
        }
        let content = self.disk_text();
        write_atomic(&target, content.as_bytes()).map_err(|e| {
            format!(
                "\"{}\" E212: Can't open file for writing: {e}",
                target.display()
            )
        })?;
        if self.path.is_none() {
            self.path = Some(target.clone());
        }
        if self.path.as_deref() == Some(target.as_path()) {
            self.mark_saved();
            if let Some(lsp) = &mut self.lsp {
                lsp.saved = true;
            }
            self.mtime = modified_time(&target);
            self.refresh_git_branch();
            self.refresh_diff();
        }
        let name = target
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        Ok(format!("\"{name}\" {} written", count_label(&content)))
    }

    /// The time of the file on disk now, if it has a path and exists.
    pub fn disk_mtime(&self) -> Option<SystemTime> {
        self.path.as_deref().and_then(modified_time)
    }

    /// True if the file at `path` is newer than the last read or save.
    fn changed_on_disk(&self, path: &Path) -> bool {
        match (self.mtime, modified_time(path)) {
            (Some(known), Some(now)) => now > known,
            _ => false,
        }
    }

    /// The text as it goes to disk: with the final line break rule and the
    /// file's line ending.
    fn disk_text(&self) -> String {
        let mut text = String::with_capacity(self.text.len_bytes() + 1);
        for chunk in self.text.chunks() {
            text.push_str(chunk);
        }
        if self.had_final_newline && !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        line_ending::apply(self.line_ending, &text)
    }

    /// Refresh the cached git branch name from `.git/HEAD`.
    pub fn refresh_git_branch(&mut self) {
        self.git_branch = self.path.as_deref().and_then(git::read_branch);
    }

    /// Refresh the cached git diff marks by running `git diff`.
    pub fn refresh_diff(&mut self) {
        self.diff_marks = self
            .path
            .as_deref()
            .map_or_else(BTreeMap::new, git::diff_lines);
    }

    /// The file name for the status line, or `[No Name]`.
    pub fn display_name(&self) -> String {
        if let Some(title) = &self.help {
            return format!("[help] {title}");
        }
        if let Some(id) = self.task {
            return format!("[task {id}{}]", if self.task_diff { " diff" } else { "" });
        }
        self.path.as_ref().and_then(|p| p.file_name()).map_or_else(
            || "[No Name]".to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    }
}

/// `"3L, 42B"`: the number of lines and bytes of `text`, as vi shows them.
fn count_label(text: &str) -> String {
    let lines = text.matches('\n').count() + usize::from(!text.is_empty() && !text.ends_with('\n'));
    format!("{lines}L, {}B", text.len())
}

fn modified_time(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Write `bytes` to `path` atomically: write `path.lvi-tmp` in the same
/// directory, `fsync` it, copy the permissions of the old file, then
/// rename it over `path`. On an error, remove the temporary file.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp_name = path.as_os_str().to_owned();
    tmp_name.push(".lvi-tmp");
    let tmp = PathBuf::from(tmp_name);
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        if let Ok(meta) = fs::metadata(path) {
            fs::set_permissions(&tmp, meta.permissions())?;
        }
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_records_and_marks_modified() {
        let mut doc = Document::from_str(DocId(1), "ab\n");
        let mut cursors = Cursors::single(1);
        assert!(!doc.is_modified());
        doc.apply(ChangeSet::insert(3, 0, "x"), &mut cursors);
        assert_eq!(doc.text, "xab\n");
        assert_eq!(cursors.primary().pos, 2);
        assert!(doc.is_modified());
        doc.mark_saved();
        assert!(!doc.is_modified());
    }

    #[test]
    fn crlf_is_converted_and_remembered() {
        let doc = Document::from_str(DocId(1), "a\r\nb\r\n");
        assert_eq!(doc.text, "a\nb\n");
        assert_eq!(doc.line_ending, LineEnding::Crlf);
        assert!(doc.had_final_newline);
        assert!(!Document::from_str(DocId(1), "a").had_final_newline);
    }

    #[test]
    fn display_name() {
        let mut doc = Document::scratch(DocId(1));
        assert_eq!(doc.display_name(), "[No Name]");
        doc.path = Some(PathBuf::from("/tmp/x/main.rs"));
        assert_eq!(doc.display_name(), "main.rs");
    }
}
