//! Files that changed on disk while they were open.
//!
//! An agent task with `Isolation::InPlace` writes the files of the
//! project. `reload_changed_files` runs when a task ends and when the
//! terminal gets the focus:
//!
//! | Buffer | File on disk | Result |
//! |---|---|---|
//! | no unsaved edits | newer than the last read | reload it (`Editor::reload`) |
//! | unsaved edits | newer than the last read | keep the text; warn once for this change |
//! | any | the same, or gone | nothing |
//!
//! A reload keeps the cursor position, cut to the new length. A task never
//! changes the text of a buffer in memory: only a reload does.

use super::Editor;
use super::document::DocId;
use super::message::{Level, Message};

impl Editor {
    /// Reload the buffers whose file changed on disk, and warn for the
    /// buffers with unsaved edits. `cause` says why, for the message
    /// (`task 3`). Return the message, or `None` if no file changed. The
    /// caller shows it.
    pub fn reload_changed_files(&mut self, cause: &str) -> Option<Message> {
        let changed: Vec<DocId> = self
            .docs
            .values()
            .filter(|d| d.help.is_none() && d.task.is_none() && d.path.is_some())
            .filter(
                |d| matches!((d.mtime, d.disk_mtime()), (Some(known), Some(now)) if now > known),
            )
            .map(|d| d.id)
            .collect();
        let (mut reloaded, mut kept) = (Vec::new(), Vec::new());
        for id in changed {
            let Some(doc) = self.docs.get(&id) else {
                continue;
            };
            let name = doc.display_name();
            if !doc.is_modified() {
                if self.reload(id).is_ok() {
                    reloaded.push(name);
                }
            } else if doc.disk_notice != doc.disk_mtime() {
                let now = doc.disk_mtime();
                if let Some(doc) = self.docs.get_mut(&id) {
                    doc.disk_notice = now;
                }
                kept.push(name);
            }
        }
        if !kept.is_empty() {
            let text = format!(
                "{} changed on disk ({cause}); your unsaved edits stay. :e! loads the file",
                kept.join(", ")
            );
            return Some(Message {
                text,
                level: Level::Warn,
            });
        }
        (!reloaded.is_empty()).then(|| Message {
            text: format!("reloaded {} ({cause})", reloaded.join(", ")),
            level: Level::Info,
        })
    }
}
