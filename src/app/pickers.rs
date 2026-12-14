//! Build and open `Picker` layers for `Editor::picker_request`.

use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use regex::RegexBuilder;

use super::App;
use crate::commands::cmdline;
use crate::commands::ex::EX_COMMANDS;
use crate::core::cursor::Cursors;
use crate::core::position::clamp_normal;
use crate::editor::document::DocId;
use crate::editor::layout::Dir;
use crate::editor::lsp_state::Severity;
use crate::editor::tasks::TaskId;
use crate::editor::{Editor, PickerRequest};
use crate::term::backend::Backend;
use crate::ui::picker::{Open, Picker, PickerItem, PreviewTarget};

/// Action performed when a picker entry is accepted.
#[derive(Debug, Clone)]
enum EntryAction {
    OpenFile {
        path: PathBuf,
        line: usize,
        col: usize,
    },
    SwitchBuffer(DocId),
    JumpPos(usize),
    OpenTask(TaskId),
    ExCommand(String),
}

/// One item in any built-in picker.
#[derive(Debug, Clone)]
struct Entry {
    label: String,
    /// The severity of a diagnostic, for the color of the row.
    severity: Option<Severity>,
    preview: Option<PreviewTarget>,
    action: EntryAction,
}

impl PickerItem for Entry {
    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.label)
    }

    fn preview(&self) -> Option<PreviewTarget> {
        self.preview.clone()
    }

    fn severity(&self) -> Option<Severity> {
        self.severity
    }

    fn on_accept(&self, ed: &mut Editor, how: Open) {
        match how {
            Open::Current => {}
            Open::Split => {
                ed.split(Dir::Horizontal, None);
            }
            Open::VSplit => {
                ed.split(Dir::Vertical, None);
            }
        }
        match &self.action {
            EntryAction::OpenFile { path, line, col } => {
                if let Err(err) = ed.open_path(path) {
                    ed.set_error(err);
                    return;
                }
                jump_to_line_col(ed, *line, *col);
            }
            EntryAction::SwitchBuffer(doc_id) => {
                ed.show_doc(*doc_id);
            }
            EntryAction::JumpPos(pos) => {
                let (view, doc) = ed.current_mut();
                let target = clamp_normal(&doc.text, *pos);
                view.cursors = Cursors::single(target);
            }
            EntryAction::OpenTask(id) => {
                if let Err(err) = ed.open_task_window(*id, std::time::Instant::now()) {
                    ed.set_error(err);
                }
            }
            EntryAction::ExCommand(name) => {
                cmdline::open(ed, ':');
                ed.cmdline.text.clone_from(name);
                ed.cmdline.cursor = name.chars().count();
            }
        }
    }
}

fn jump_to_line_col(ed: &mut Editor, line: usize, col: usize) {
    let (view, doc) = ed.current_mut();
    let max_line = doc.text.len_lines().saturating_sub(1);
    let target_line = line.min(max_line);
    let pos = doc.text.line_to_char(target_line) + col;
    view.cursors = Cursors::single(clamp_normal(&doc.text, pos));
}

impl<B: Backend> App<B> {
    /// Open any picker requested by commands during the last event.
    pub(super) fn handle_picker_request(&mut self) {
        let Some(request) = self.editor.picker_request.take() else {
            return;
        };
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if let PickerRequest::Grep(pattern) = request {
            // Live grep: the picker searches again for each change of its query.
            let search = move |query: &str| grep_entries(&cwd, query);
            self.layers.remove("picker");
            self.layers
                .push(Box::new(Picker::live("grep", &pattern, search)));
            return;
        }
        let (title, items) = match request {
            PickerRequest::Files => ("files", file_entries(&cwd)),
            PickerRequest::Buffers => ("buffers", buffer_entries(&self.editor)),
            PickerRequest::Diagnostics => ("diagnostics", diagnostic_entries(&self.editor)),
            PickerRequest::ExCommands => ("commands", command_entries()),
            PickerRequest::Jumplist => ("jumplist", jumplist_entries(&self.editor)),
            PickerRequest::Tasks => ("tasks", task_entries(&self.editor, self.clock.now())),
            PickerRequest::DocumentSymbols => ("symbols", doc_symbol_entries(&self.editor)),
            PickerRequest::WorkspaceSymbols => {
                ("workspace symbols", workspace_symbol_entries(&cwd))
            }
            PickerRequest::Grep(_) => return,
        };
        if items.is_empty() {
            self.editor.set_info(format!("No {title} found"));
            return;
        }
        self.layers.remove("picker");
        self.layers.push(Box::new(Picker::new(title, items)));
    }
}

/// Workspace files via `git ls-files`, falling back to a directory walk.
fn file_entries(cwd: &Path) -> Vec<Entry> {
    let paths = git_ls_files(cwd).unwrap_or_else(|| walk_files(cwd, cwd));
    paths
        .into_iter()
        .map(|rel| {
            let full = cwd.join(&rel);
            Entry {
                severity: None,
                label: rel.display().to_string(),
                preview: Some(PreviewTarget::File {
                    path: full.clone(),
                    line: 0,
                }),
                action: EntryAction::OpenFile {
                    path: full,
                    line: 0,
                    col: 0,
                },
            }
        })
        .collect()
}

fn git_ls_files(cwd: &Path) -> Option<Vec<PathBuf>> {
    let out = Command::new("git")
        .args(["ls-files", "-co", "--exclude-standard"])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let list: Vec<PathBuf> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    (!list.is_empty()).then_some(list)
}

fn walk_files(root: &Path, dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if matches!(name.to_str(), Some(".git" | "target" | "node_modules")) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk_files(root, &path));
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_path_buf());
        }
    }
    out.sort();
    out
}

fn buffer_entries(editor: &Editor) -> Vec<Entry> {
    editor
        .docs
        .values()
        .map(|doc| {
            let name = doc
                .path
                .as_ref()
                .map_or_else(|| doc.display_name(), |p| p.display().to_string());
            let flag = if doc.is_modified() { " [+]" } else { "" };
            let preview = doc.path.as_ref().map_or_else(
                || Some(PreviewTarget::Text(doc.text.to_string())),
                |p| {
                    Some(PreviewTarget::File {
                        path: p.clone(),
                        line: 0,
                    })
                },
            );
            Entry {
                severity: None,
                label: format!("{name}{flag}"),
                preview,
                action: EntryAction::SwitchBuffer(doc.id),
            }
        })
        .collect()
}

fn diagnostic_entries(editor: &Editor) -> Vec<Entry> {
    let mut out = Vec::new();
    for doc in editor.docs.values() {
        let name = doc.display_name();
        for d in &doc.diagnostics {
            let pos = d.range.0.min(doc.text.len_chars());
            let line = doc.text.char_to_line(pos);
            let col = pos - doc.text.line_to_char(line);
            let sev = match d.severity {
                Severity::Error => "E",
                Severity::Warning => "W",
                Severity::Info => "I",
                Severity::Hint => "H",
            };
            let severity = Some(d.severity);
            let msg = d.message.lines().next().unwrap_or("");
            let preview = doc.path.as_ref().map_or_else(
                || Some(PreviewTarget::Text(d.message.clone())),
                |p| {
                    Some(PreviewTarget::File {
                        path: p.clone(),
                        line,
                    })
                },
            );
            let action =
                doc.path
                    .as_ref()
                    .map_or(EntryAction::JumpPos(pos), |p| EntryAction::OpenFile {
                        path: p.clone(),
                        line,
                        col,
                    });
            out.push(Entry {
                severity,
                label: format!("{name}:{}:{} [{sev}] {msg}", line + 1, col + 1),
                preview,
                action,
            });
        }
    }
    out
}

fn command_entries() -> Vec<Entry> {
    EX_COMMANDS
        .iter()
        .map(|c| Entry {
            severity: None,
            label: format!(":{}", c.name),
            preview: Some(PreviewTarget::Text(c.doc.to_string())),
            action: EntryAction::ExCommand(c.name.to_string()),
        })
        .collect()
}

/// ` [2 files]` for a worktree task that waits for the user to apply it.
fn review_note(task: &crate::editor::tasks::Task) -> String {
    use crate::editor::tasks::{Changes, Review};
    match (&task.review, &task.changes) {
        (Review::Pending, Some(Changes::Ready { files, .. })) if !files.is_empty() => {
            format!(" [{} files]", files.len())
        }
        (Review::Applied, _) => " [applied]".into(),
        (Review::Discarded, _) => " [discarded]".into(),
        _ => String::new(),
    }
}

/// The agent tasks, newest first.
fn task_entries(editor: &Editor, now: std::time::Instant) -> Vec<Entry> {
    editor
        .tasks
        .all()
        .iter()
        .rev()
        .map(|t| Entry {
            label: format!(
                "#{} {:<9} {} · {} {}s{}",
                t.id,
                t.status.word(),
                t.prompt.lines().next().unwrap_or(""),
                t.agent,
                t.elapsed_secs(now),
                review_note(t),
            ),
            preview: Some(PreviewTarget::Text(t.text(now))),
            action: EntryAction::OpenTask(t.id),
            severity: None,
        })
        .collect()
}

fn jumplist_entries(editor: &Editor) -> Vec<Entry> {
    let doc = editor.current().1;
    editor
        .jumps
        .iter()
        .rev()
        .filter(|j| j.doc == doc.id)
        .map(|j| {
            let p = j.pos.min(doc.text.len_chars());
            let line = doc.text.char_to_line(p);
            let text = doc.text.line(line).to_string();
            let preview = doc.path.as_ref().map(|path| PreviewTarget::File {
                path: path.clone(),
                line,
            });
            Entry {
                severity: None,
                label: format!("{}: {}", line + 1, text.trim()),
                preview,
                action: EntryAction::JumpPos(p),
            }
        })
        .collect()
}

/// Extract function and class definitions from the buffer's syntax tree.
fn doc_symbol_entries(editor: &Editor) -> Vec<Entry> {
    let doc = editor.current().1;
    let Some(syntax) = &doc.syntax else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for kind in [
        crate::core::textobject::SyntaxObject::Function,
        crate::core::textobject::SyntaxObject::Class,
    ] {
        for pos in crate::syntax::objects::all_starts(syntax, &doc.text, kind) {
            let line = doc.text.char_to_line(pos);
            let snippet = doc.text.line(line).to_string();
            let preview = doc.path.as_ref().map(|p| PreviewTarget::File {
                path: p.clone(),
                line,
            });
            out.push(Entry {
                severity: None,
                label: format!("{}: {}", line + 1, snippet.trim()),
                preview,
                action: EntryAction::JumpPos(pos),
            });
        }
    }
    out.sort_by_key(|e| match e.action {
        EntryAction::JumpPos(p) => p,
        _ => 0,
    });
    out.dedup_by(|a, b| a.label == b.label);
    out
}

/// Scan workspace files for top-level symbols using tree-sitter (fallback when
/// no workspace/symbol LSP query is active).
fn workspace_symbol_entries(cwd: &Path) -> Vec<Entry> {
    grep_entries(
        cwd,
        r"^\s*(pub\s+)?(fn|struct|enum|trait|class|def|func)\s+\w+",
    )
}

/// Grep workspace files via `rg --vimgrep`, falling back to an in-process regex scan.
fn grep_entries(cwd: &Path, pattern: &str) -> Vec<Entry> {
    if let Some(entries) = rg_grep(cwd, pattern) {
        return entries;
    }
    regex_grep(cwd, pattern)
}

fn rg_grep(cwd: &Path, pattern: &str) -> Option<Vec<Entry>> {
    let out = Command::new("rg")
        .args([
            "--vimgrep",
            "--smart-case",
            "--max-count=200",
            "--",
            pattern,
        ])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() && out.stdout.is_empty() {
        return Some(Vec::new());
    }
    let entries = String::from_utf8_lossy(&out.stdout)
        .lines()
        .take(500)
        .filter_map(|line| parse_vimgrep(cwd, line))
        .collect();
    Some(entries)
}

fn parse_vimgrep(cwd: &Path, line: &str) -> Option<Entry> {
    let mut parts = line.splitn(4, ':');
    let file = parts.next()?;
    let lnum: usize = parts.next()?.parse().ok()?;
    let col: usize = parts.next()?.parse().ok()?;
    let text = parts.next()?.trim();
    let line_idx = lnum.saturating_sub(1);
    let col_idx = col.saturating_sub(1);
    let full = cwd.join(file);
    Some(Entry {
        severity: None,
        label: format!("{file}:{lnum}:{col} {text}"),
        preview: Some(PreviewTarget::File {
            path: full.clone(),
            line: line_idx,
        }),
        action: EntryAction::OpenFile {
            path: full,
            line: line_idx,
            col: col_idx,
        },
    })
}

fn regex_grep(cwd: &Path, pattern: &str) -> Vec<Entry> {
    let smart_ci = !pattern.chars().any(char::is_uppercase);
    let Ok(re) = RegexBuilder::new(pattern)
        .case_insensitive(smart_ci)
        .build()
    else {
        return Vec::new();
    };
    let paths = git_ls_files(cwd).unwrap_or_else(|| walk_files(cwd, cwd));
    let mut out = Vec::new();
    for rel in paths {
        let full = cwd.join(&rel);
        let Ok(content) = fs::read_to_string(&full) else {
            continue;
        };
        for (i, line) in content.lines().enumerate() {
            if let Some(m) = re.find(line) {
                let col = line[..m.start()].chars().count();
                out.push(Entry {
                    severity: None,
                    label: format!("{}:{}:{} {}", rel.display(), i + 1, col + 1, line.trim()),
                    preview: Some(PreviewTarget::File {
                        path: full.clone(),
                        line: i,
                    }),
                    action: EntryAction::OpenFile {
                        path: full.clone(),
                        line: i,
                        col,
                    },
                });
                if out.len() >= 500 {
                    return out;
                }
            }
        }
    }
    out
}
