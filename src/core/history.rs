//! Undo history: a stack of steps. One step is one `u`.
//!
//! An edit gives a `ChangeSet` and its inverse. `History` stores the pairs
//! in **steps**. One step is what one `u` undoes. For example, all typing
//! from `i` to `Esc` is one step, as in vi.
//!
//! ```text
//!   begin_step(cursors)          ┐
//!   record(forward, inverse)     │  one Step: [(fwd, inv), (fwd, inv), …]
//!   record(forward, inverse)     │  + cursors before and after
//!   end_step(cursors)            ┘
//!
//!   undo stack: [step 1, step 2, step 3]   ← u pops here, applies the
//!   redo stack: [step 5, step 4]              inverses in reverse order
//! ```
//!
//! A new step clears the redo stack: vibi has a linear history, not an undo
//! tree.
//!
//! Each step gets a unique id. `revision()` is the id of the newest step
//! on the undo stack. A document compares it with the revision at its
//! last save to compute "modified". The ids are unique, so a new branch
//! after an undo never looks like the saved state.

use ropey::Rope;

use crate::core::changeset::ChangeSet;
use crate::core::cursor::Cursors;

/// One undo unit: the changes, and the cursors before and after them.
#[derive(Debug, Clone)]
pub struct Step {
    id: usize,
    changes: Vec<(ChangeSet, ChangeSet)>,
    cursors_before: Cursors,
    cursors_after: Cursors,
}

/// The undo and redo stacks of one document. See the module doc.
#[derive(Debug, Default)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    open: Option<Step>,
    depth: usize,
    last_id: usize,
}

impl History {
    /// Start a step. If a step is already open, the new one is nested: it
    /// joins the outer step, and only the matching outermost `end_step`
    /// closes it.
    pub fn begin_step(&mut self, cursors: &Cursors) {
        self.depth += 1;
        if self.open.is_none() {
            self.open = Some(Step {
                id: 0,
                changes: Vec::new(),
                cursors_before: cursors.clone(),
                cursors_after: cursors.clone(),
            });
        }
    }

    /// True if a step is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Add one change to the open step. `inverse` must undo `forward`.
    ///
    /// # Panics
    ///
    /// Panics if no step is open. `Document::apply` opens one when needed.
    pub fn record(&mut self, forward: ChangeSet, inverse: ChangeSet) {
        let step = self
            .open
            .as_mut()
            .expect("record() needs begin_step() first");
        step.changes.push((forward, inverse));
    }

    /// Close one level of the open step. The outermost level closes the
    /// step. A step without changes is dropped.
    pub fn end_step(&mut self, cursors: &Cursors) {
        self.depth = self.depth.saturating_sub(1);
        if self.depth > 0 {
            return;
        }
        let Some(mut step) = self.open.take() else {
            return;
        };
        if step.changes.is_empty() {
            return;
        }
        self.last_id += 1;
        step.id = self.last_id;
        step.cursors_after = cursors.clone();
        self.undo.push(step);
        self.redo.clear();
    }

    /// Undo the newest step on `text`. Return the cursors from before the
    /// step and the changesets that were applied, in order, or `None` if
    /// there is nothing to undo. The caller maps other positions through
    /// the changesets.
    ///
    /// If a step is open, close it first, with its start cursors as its end
    /// cursors.
    pub fn undo(&mut self, text: &mut Rope) -> Option<(Cursors, Vec<ChangeSet>)> {
        self.close_open_step();
        let step = self.undo.pop()?;
        let applied: Vec<ChangeSet> = step
            .changes
            .iter()
            .rev()
            .map(|(_, inverse)| inverse.clone())
            .collect();
        for cs in &applied {
            cs.apply(text);
        }
        let cursors = step.cursors_before.clone();
        self.redo.push(step);
        Some((cursors, applied))
    }

    /// Redo the newest undone step on `text`. Return the cursors from after
    /// the step and the applied changesets, or `None` if there is nothing
    /// to redo.
    pub fn redo(&mut self, text: &mut Rope) -> Option<(Cursors, Vec<ChangeSet>)> {
        self.close_open_step();
        let step = self.redo.pop()?;
        let applied: Vec<ChangeSet> = step
            .changes
            .iter()
            .map(|(forward, _)| forward.clone())
            .collect();
        for cs in &applied {
            cs.apply(text);
        }
        let cursors = step.cursors_after.clone();
        self.undo.push(step);
        Some((cursors, applied))
    }

    /// The id of the newest step on the undo stack, or 0 if it is empty.
    pub fn revision(&self) -> usize {
        self.undo.last().map_or(0, |step| step.id)
    }

    fn close_open_step(&mut self) {
        if let Some(step) = &self.open {
            let cursors = step.cursors_before.clone();
            self.depth = 1;
            self.end_step(&cursors);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::changeset::ChangeSet;
    use ropey::Rope;

    /// Apply `cs` to `text` and record it in `history`.
    fn edit(history: &mut History, text: &mut Rope, cs: ChangeSet) {
        let inverse = cs.invert(text);
        cs.apply(text);
        history.record(cs, inverse);
    }

    fn one_step(history: &mut History, text: &mut Rope, cs: ChangeSet, after: usize) {
        history.begin_step(&Cursors::single(0));
        edit(history, text, cs);
        history.end_step(&Cursors::single(after));
    }

    #[test]
    fn undo_redo_single() {
        let mut text = Rope::from_str("abc");
        let mut history = History::default();
        one_step(&mut history, &mut text, ChangeSet::insert(3, 3, "d"), 3);
        assert_eq!(text, "abcd");
        assert_eq!(
            history.undo(&mut text).map(|(c, _)| c.primary().pos),
            Some(0)
        );
        assert_eq!(text, "abc");
        assert_eq!(
            history.redo(&mut text).map(|(c, _)| c.primary().pos),
            Some(3)
        );
        assert_eq!(text, "abcd");
    }

    #[test]
    fn undo_groups_whole_step() {
        let mut text = Rope::from_str("");
        let mut history = History::default();
        history.begin_step(&Cursors::single(0));
        for (i, ch) in ["a", "b", "c"].into_iter().enumerate() {
            edit(&mut history, &mut text, ChangeSet::insert(i, i, ch));
        }
        history.end_step(&Cursors::single(2));
        assert_eq!(text, "abc");
        history.undo(&mut text);
        assert_eq!(text, "");
    }

    #[test]
    fn redo_cleared_after_new_edit() {
        let mut text = Rope::from_str("x");
        let mut history = History::default();
        one_step(&mut history, &mut text, ChangeSet::insert(1, 1, "y"), 1);
        history.undo(&mut text);
        one_step(&mut history, &mut text, ChangeSet::insert(1, 0, "z"), 0);
        assert!(history.redo(&mut text).is_none());
        assert_eq!(text, "zx");
    }

    #[test]
    fn revision_returns_after_undo_and_is_unique() {
        let mut text = Rope::from_str("x");
        let mut history = History::default();
        let start = history.revision();
        one_step(&mut history, &mut text, ChangeSet::insert(1, 1, "y"), 1);
        let first = history.revision();
        assert_ne!(first, start);
        history.undo(&mut text);
        assert_eq!(history.revision(), start);
        one_step(&mut history, &mut text, ChangeSet::insert(1, 1, "z"), 1);
        assert_ne!(
            history.revision(),
            first,
            "a new branch must not reuse a revision"
        );
    }

    #[test]
    fn nested_steps_close_at_the_outermost_end() {
        let mut text = Rope::from_str("");
        let mut history = History::default();
        history.begin_step(&Cursors::single(0));
        history.begin_step(&Cursors::single(0));
        edit(&mut history, &mut text, ChangeSet::insert(0, 0, "a"));
        history.end_step(&Cursors::single(1));
        assert!(history.is_open());
        edit(&mut history, &mut text, ChangeSet::insert(1, 1, "b"));
        history.end_step(&Cursors::single(2));
        assert!(!history.is_open());
        history.undo(&mut text);
        assert_eq!(text, "");
    }

    #[test]
    fn empty_step_is_discarded() {
        let mut history = History::default();
        history.begin_step(&Cursors::single(0));
        history.end_step(&Cursors::single(0));
        assert_eq!(history.revision(), 0);
        assert!(history.undo(&mut Rope::new()).is_none());
    }

    #[test]
    fn undo_on_empty_history_is_none() {
        let mut history = History::default();
        assert!(history.undo(&mut Rope::new()).is_none());
        assert!(history.redo(&mut Rope::new()).is_none());
    }

    #[test]
    fn undo_closes_an_open_step() {
        let mut text = Rope::from_str("a");
        let mut history = History::default();
        history.begin_step(&Cursors::single(0));
        edit(&mut history, &mut text, ChangeSet::insert(1, 1, "b"));
        assert_eq!(
            history.undo(&mut text).map(|(c, _)| c.primary().pos),
            Some(0)
        );
        assert_eq!(text, "a");
    }
}
