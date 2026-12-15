//! The rows of the `:undo` picker: the undo tree as an ASCII graph.
//!
//! ```text
//!   * 3  12s ago        newest first. Each node is one row.
//!   | * 2  1m ago       A branch gets a lane (a column of `|`).
//!   |/                  Lanes join at their parent with `/`.
//!   @ 1  2m ago         `@` is the current revision.
//!   * 0  original
//! ```
//!
//! **Order.** Walk the tree depth first from the root, the older child
//! first, and reverse the list. Each node then comes after (below) all of
//! its descendants, and each subtree is a block of adjacent rows. The
//! newest branch is at the top.
//!
//! **Lanes.** Each lane waits for one node: the parent of the last node in
//! it. A node that no lane waits for (a leaf) gets a new lane at the
//! right. A subtree is a block of rows, so the lanes that wait for a node
//! are always the rightmost lanes: they join it without a crossing. One
//! join row moves each joining lane one column to the left.

use crate::core::history::History;

/// One row of the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRow {
    /// The graph part: lanes, `*` or `@` for the node, `/` for a join.
    pub graph: String,
    /// The revision on this row, or `None` for a join row.
    pub node: Option<usize>,
}

/// The rows of the tree of `history`, newest first. See the module doc.
pub fn layout(history: &History) -> Vec<GraphRow> {
    let mut lanes: Vec<usize> = Vec::new();
    let mut rows = Vec::new();
    for node in newest_first(history) {
        let col = lanes.iter().position(|&w| w == node).unwrap_or_else(|| {
            lanes.push(node);
            lanes.len() - 1
        });
        while lanes.len() > col + 1 {
            rows.push(GraphRow {
                graph: join_row(col, lanes.len()),
                node: None,
            });
            lanes.pop();
        }
        let symbol = if node == history.revision() { '@' } else { '*' };
        rows.push(GraphRow {
            graph: node_row(col, lanes.len(), symbol),
            node: Some(node),
        });
        if node == 0 {
            lanes.pop();
        } else {
            lanes[col] = history.parent_of(node);
        }
    }
    rows
}

/// The revisions in reversed depth-first order, older child first.
fn newest_first(history: &History) -> Vec<usize> {
    let mut order = Vec::with_capacity(history.len());
    let mut stack = vec![0];
    while let Some(node) = stack.pop() {
        order.push(node);
        stack.extend(history.children(node).iter().rev());
    }
    order.reverse();
    order
}

/// `| * | `: a `|` for each lane and `symbol` in lane `col`.
fn node_row(col: usize, lanes: usize, symbol: char) -> String {
    (0..lanes)
        .flat_map(|lane| [if lane == col { symbol } else { '|' }, ' '])
        .collect()
}

/// `|/ /`: the lanes right of `col` move one column to the left.
fn join_row(col: usize, lanes: usize) -> String {
    let mut chars = vec![' '; lanes * 2];
    chars
        .iter_mut()
        .step_by(2)
        .take(col + 1)
        .for_each(|c| *c = '|');
    for lane in col + 1..lanes {
        chars[lane * 2 - 1] = '/';
    }
    chars.into_iter().collect::<String>().trim_end().to_string()
}

/// A short age: `12s ago`, `5m ago`, `3h ago`, `2d ago`.
pub fn age(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs}s ago"),
        60..3600 => format!("{}m ago", secs / 60),
        3600..86_400 => format!("{}h ago", secs / 3600),
        _ => format!("{}d ago", secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::changeset::ChangeSet;
    use crate::core::cursor::Cursors;
    use ropey::Rope;

    fn append(history: &mut History, text: &mut Rope, s: &str) {
        let len = text.len_chars();
        let cs = ChangeSet::insert(len, len, s);
        history.begin_step(&Cursors::single(0));
        let inverse = cs.invert(text);
        cs.apply(text);
        history.record(cs, inverse);
        history.end_step(&Cursors::single(0));
    }

    fn drawn(history: &History) -> Vec<String> {
        layout(history)
            .into_iter()
            .map(|row| match row.node {
                Some(id) => format!("{}{id}", row.graph),
                None => row.graph,
            })
            .collect()
    }

    #[test]
    fn a_linear_history_is_one_lane() {
        let (mut history, mut text) = (History::default(), Rope::new());
        append(&mut history, &mut text, "a");
        append(&mut history, &mut text, "b");
        history.undo(&mut text);
        assert_eq!(drawn(&history), ["* 2", "@ 1", "* 0"]);
    }

    #[test]
    fn branches_join_their_parent() {
        let (mut history, mut text) = (History::default(), Rope::new());
        append(&mut history, &mut text, "a");
        append(&mut history, &mut text, "b");
        append(&mut history, &mut text, "c");
        history.undo(&mut text);
        history.undo(&mut text);
        append(&mut history, &mut text, "d");
        history.undo(&mut text);
        append(&mut history, &mut text, "e");
        assert_eq!(
            drawn(&history),
            [
                "@ 5", "| * 4", "| | * 3", "| | * 2", "|/ /", "|/", "* 1", "* 0"
            ]
        );
    }

    #[test]
    fn a_branch_at_the_root() {
        let (mut history, mut text) = (History::default(), Rope::new());
        append(&mut history, &mut text, "a");
        history.undo(&mut text);
        append(&mut history, &mut text, "b");
        append(&mut history, &mut text, "c");
        assert_eq!(drawn(&history), ["@ 3", "* 2", "| * 1", "|/", "* 0"]);
    }

    #[test]
    fn ages() {
        assert_eq!(age(0), "0s ago");
        assert_eq!(age(59), "59s ago");
        assert_eq!(age(300), "5m ago");
        assert_eq!(age(7200), "2h ago");
        assert_eq!(age(200_000), "2d ago");
    }
}
