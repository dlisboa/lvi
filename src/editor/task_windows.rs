//! The task window: a read-only view of the log of one task, or of its
//! diff (`open_task_diff`).
//!
//! `open_task_window` shows it. `sync_task_docs` writes the text again
//! after a task changed (`Task::rev`), once for each frame. A window whose
//! cursor is on the last line follows the output, as `tail -f` does.

use std::time::Instant;

use super::Editor;
use super::document::{DocId, Document};
use super::layout::Dir;
use super::tasks::TaskId;
use crate::core::cursor::Cursor;
use crate::core::position::last_line;

impl Editor {
    /// Show task `id` in a window: the window of a task document if one is
    /// open, else a new split above. The window follows the output.
    ///
    /// # Errors
    ///
    /// Returns `E905` for an id that no task has.
    pub fn open_task_window(&mut self, id: TaskId, now: Instant) -> Result<(), String> {
        self.open_task_view(id, now, false)
    }

    /// Show the diff of task `id` in a window, as `open_task_window` shows
    /// the log. The cursor starts at the top.
    ///
    /// # Errors
    ///
    /// Returns `E905` for an id that no task has.
    pub fn open_task_diff(&mut self, id: TaskId, now: Instant) -> Result<(), String> {
        self.open_task_view(id, now, true)
    }

    fn open_task_view(&mut self, id: TaskId, now: Instant, diff: bool) -> Result<(), String> {
        let task = self
            .tasks
            .get(id)
            .ok_or_else(|| format!("E905: no task {id}"))?;
        if let Some(view) = self.view_of_task(id, diff) {
            self.set_focus(view);
            return Ok(());
        }
        let text = if diff {
            task.diff_text()
        } else {
            task.text(now)
        };
        let doc = self.new_task_doc(id, &text, task.rev, diff);
        let old = self
            .views
            .iter()
            .find(|(_, v)| self.docs.get(&v.doc).is_some_and(|d| d.task.is_some()))
            .map(|(view, v)| (*view, v.doc));
        match old {
            Some((view, old)) => {
                self.set_focus(view);
                self.show_doc(doc);
                self.delete_doc(old);
            }
            None => {
                self.split(Dir::Horizontal, Some(doc));
            }
        }
        if !diff {
            self.follow_end(doc);
        }
        Ok(())
    }

    /// The view that shows task `id`.
    fn view_of_task(&self, id: TaskId, diff: bool) -> Option<super::view::ViewId> {
        self.views
            .iter()
            .find(|(_, v)| {
                let doc = self.docs.get(&v.doc);
                doc.is_some_and(|d| d.task == Some(id) && d.task_diff == diff)
            })
            .map(|(view, _)| *view)
    }

    /// A new task document. Task documents that no window shows go first.
    fn new_task_doc(&mut self, id: TaskId, text: &str, rev: u64, diff: bool) -> DocId {
        let shown: Vec<DocId> = self.views.values().map(|v| v.doc).collect();
        self.docs
            .retain(|doc, d| d.task.is_none() || shown.contains(doc));
        let doc_id = self.next_doc_id();
        let mut doc = Document::from_str(doc_id, text);
        doc.task = Some(id);
        doc.task_rev = rev;
        doc.task_diff = diff;
        doc.read_only = true;
        doc.set_language((!diff).then_some("markdown"));
        self.docs.insert(doc_id, doc);
        doc_id
    }

    /// Write the text of each task document whose task changed. A view at
    /// the last line stays there.
    pub fn sync_task_docs(&mut self, now: Instant) {
        let stale: Vec<(DocId, String, u64)> = self
            .docs
            .values()
            .filter_map(|d| {
                let task = self.tasks.get(d.task?)?;
                if task.rev == d.task_rev {
                    return None;
                }
                let text = if d.task_diff {
                    task.diff_text()
                } else {
                    task.text(now)
                };
                Some((d.id, text, task.rev))
            })
            .collect();
        for (doc_id, text, rev) in stale {
            let at_end = self.views_at_end(doc_id);
            let Some(doc) = self.docs.get_mut(&doc_id) else {
                continue;
            };
            doc.reset_text(&text);
            doc.task_rev = rev;
            let last = doc.text.len_chars().saturating_sub(1);
            for view in self.views.values_mut().filter(|v| v.doc == doc_id) {
                let pos = view.cursors.primary().pos.min(last);
                *view.cursors.primary_mut() = Cursor::at(pos);
            }
            for view in at_end {
                self.follow_view(view, doc_id);
            }
        }
    }

    /// The views of `doc` whose cursor is on the last line.
    fn views_at_end(&self, doc: DocId) -> Vec<super::view::ViewId> {
        let Some(d) = self.docs.get(&doc) else {
            return Vec::new();
        };
        let last = last_line(&d.text);
        self.views
            .values()
            .filter(|v| v.doc == doc)
            .filter(|v| {
                d.text
                    .char_to_line(v.cursors.primary().pos.min(d.text.len_chars()))
                    >= last
            })
            .map(|v| v.id)
            .collect()
    }

    /// Put the cursor of the focused view of `doc` on its last line.
    fn follow_end(&mut self, doc: DocId) {
        let focus = self.focus;
        self.follow_view(focus, doc);
    }

    fn follow_view(&mut self, view: super::view::ViewId, doc: DocId) {
        let Some(d) = self.docs.get(&doc) else {
            return;
        };
        let start = d.text.line_to_char(last_line(&d.text));
        let pos = start.min(d.text.len_chars().saturating_sub(1));
        if let Some(v) = self.views.get_mut(&view) {
            *v.cursors.primary_mut() = Cursor::at(pos);
        }
    }
}
