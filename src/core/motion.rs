//! Vi motions: pure functions from a cursor to a new position.
//!
//! A motion does two jobs. In normal mode it moves the cursor. After an
//! operator (`d`, `c`, `y`) it gives the end of the text that the operator
//! uses. For the second job, each result has a `MotionKind`:
//!
//! | Kind | Operator range | Motions |
//! |---|---|---|
//! | `Exclusive` | from the cursor up to `pos`, without `pos` | `h l w b W B 0 ^ F T` |
//! | `Inclusive` | from the cursor up to `pos`, with `pos` | `e E $ f t %` |
//! | `Linewise` | all the lines from the cursor line to the `pos` line | `j k G gg` |
//!
//! Motions return raw positions. `l` and `w` can return the position of a
//! line ending, because `dl` and `dw` need it. The normal-mode command
//! clamps the result with `position::clamp_normal`.
//!
//! A motion that cannot move returns `None`. Vi then does nothing, and an
//! operator is cancelled. With a count, a motion goes as far as it can.
//!
//! The code is in three submodules: `line` (`h j k l 0 ^ $ G gg`), `word`
//! (`w b e` and the big forms) and `find` (`f t F T ; , %`).
//! `docs/vi-grammar.md` has the full table.

mod find;
mod line;
mod word;

use ropey::Rope;

use crate::core::cursor::Cursor;
use crate::core::search;

/// How an operator uses the text between the cursor and a motion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionKind {
    /// Up to the result position, without it.
    Exclusive,
    /// Up to the result position, with it.
    Inclusive,
    /// Whole lines, from the cursor line to the result line.
    Linewise,
}

/// The result of a motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionResult {
    /// The new position, as a char index.
    pub pos: usize,
    /// How an operator uses the range.
    pub kind: MotionKind,
    /// The new `Cursor::want_col`. `None` means "use the new column".
    pub want_col: Option<usize>,
}

/// A character search on the current line: `f`, `t`, `F` or `T`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharSearch {
    /// The char to find.
    pub ch: char,
    /// True for `f` and `t`, false for `F` and `T`.
    pub forward: bool,
    /// True for `t` and `T`: stop one char before the match.
    pub till: bool,
}

/// A vi motion. The key for each variant is in its doc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// `h`
    Left,
    /// `l`
    Right,
    /// `k`
    Up,
    /// `j`
    Down,
    /// `w`, or `W` if `big`.
    WordStart {
        /// True for `W`.
        big: bool,
    },
    /// `e`, or `E` if `big`.
    WordEnd {
        /// True for `E`.
        big: bool,
    },
    /// `b`, or `B` if `big`.
    WordBack {
        /// True for `B`.
        big: bool,
    },
    /// `0`
    LineStart,
    /// `^`
    FirstNonBlank,
    /// `$`
    LineEnd,
    /// `gg`: the first line, or line N with a count.
    FileStart,
    /// `G`: the last line, or line N with a count.
    FileEnd,
    /// `f`, `t`, `F`, `T`.
    FindChar(CharSearch),
    /// `;` (same direction) or `,` (`reverse`).
    RepeatFind {
        /// True for `,`.
        reverse: bool,
    },
    /// `%`: the matching bracket, or N% of the file with a count.
    MatchPair,
    /// `n` (or `N` if `reverse`) after an operator: the next match of the
    /// last search. `d/foo<CR>` uses it too.
    SearchNext {
        /// True for `N`: the opposite direction of the search.
        reverse: bool,
    },
}

impl Motion {
    /// A one-line description, for which-key and the reference docs.
    pub fn doc(self) -> &'static str {
        match self {
            Motion::Left => "Left",
            Motion::Right => "Right",
            Motion::Up => "Up a line",
            Motion::Down => "Down a line",
            Motion::WordStart { big: false } => "Next word start",
            Motion::WordStart { big: true } => "Next WORD start",
            Motion::WordEnd { big: false } => "Next word end",
            Motion::WordEnd { big: true } => "Next WORD end",
            Motion::WordBack { big: false } => "Previous word start",
            Motion::WordBack { big: true } => "Previous WORD start",
            Motion::LineStart => "Start of line",
            Motion::FirstNonBlank => "First non-blank char of line",
            Motion::LineEnd => "End of line",
            Motion::FileStart => "First line (or line N)",
            Motion::FileEnd => "Last line (or line N)",
            Motion::FindChar(_) => "Find char",
            Motion::RepeatFind { reverse: false } => "Repeat f/t/F/T",
            Motion::RepeatFind { reverse: true } => "Repeat f/t/F/T backward",
            Motion::MatchPair => "Matching bracket (or N% of file)",
            Motion::SearchNext { reverse: false } => "Next search match",
            Motion::SearchNext { reverse: true } => "Previous search match",
        }
    }
}

/// The editor state that some motions need.
#[derive(Debug, Clone, Copy)]
pub struct MotionCtx<'a> {
    /// The tab width, for display columns.
    pub tab_width: usize,
    /// The last `f t F T` search, for `;` and `,`.
    pub last_find: Option<CharSearch>,
    /// The last `/` or `?` search: the needle, and true for forward.
    pub search: Option<(&'a str, bool)>,
}

impl Default for MotionCtx<'_> {
    fn default() -> Self {
        Self {
            tab_width: 4,
            last_find: None,
            search: None,
        }
    }
}

/// Apply the motion `motion` to `cursor`.
///
/// `count` is `None` if the user typed no count. Most motions use 1 then.
/// `G`, `gg` and `%` act differently with and without a count.
pub fn apply_motion(
    text: &Rope,
    cursor: &Cursor,
    motion: Motion,
    count: Option<usize>,
    ctx: &MotionCtx<'_>,
) -> Option<MotionResult> {
    let n = count.unwrap_or(1).max(1);
    let pos = cursor.pos.min(text.len_chars());
    let tab = ctx.tab_width;
    match motion {
        Motion::Left => line::left(text, pos, n).map(exclusive),
        Motion::Right => line::right(text, pos, n).map(exclusive),
        Motion::Up => line::vertical(text, cursor, n, false, tab),
        Motion::Down => line::vertical(text, cursor, n, true, tab),
        Motion::WordStart { big } => repeat(n, pos, |p| word::start(text, p, big)).map(exclusive),
        Motion::WordEnd { big } => repeat(n, pos, |p| word::end(text, p, big)).map(inclusive),
        Motion::WordBack { big } => repeat(n, pos, |p| word::back(text, p, big)).map(exclusive),
        Motion::LineStart => Some(exclusive(line::line_start(text, pos))),
        Motion::FirstNonBlank => Some(exclusive(line::first_non_blank_of(text, pos))),
        Motion::LineEnd => Some(line::line_end(text, pos, n)),
        Motion::FileStart => Some(line::goto_line(text, count.unwrap_or(1))),
        Motion::FileEnd => Some(line::goto_line(text, count.unwrap_or(usize::MAX))),
        Motion::FindChar(search) => find::find_char(text, pos, search, n, false),
        Motion::RepeatFind { reverse } => find::repeat_find(text, pos, ctx.last_find?, reverse, n),
        Motion::MatchPair => find::match_pair(text, pos, count),
        Motion::SearchNext { reverse } => {
            let (needle, forward) = ctx.search?;
            let step = |p| search::find(text, needle, p, forward != reverse, true).map(|m| m.start);
            repeat(n, pos, step).map(exclusive)
        }
    }
}

/// Run `step` `n` times from `pos`. Fail if the first step fails. Stop
/// early, with the last good position, if a later step fails.
fn repeat(n: usize, pos: usize, step: impl Fn(usize) -> Option<usize>) -> Option<usize> {
    let mut pos = step(pos)?;
    for _ in 1..n {
        match step(pos) {
            Some(next) => pos = next,
            None => break,
        }
    }
    Some(pos)
}

fn exclusive(pos: usize) -> MotionResult {
    MotionResult {
        pos,
        kind: MotionKind::Exclusive,
        want_col: None,
    }
}

fn inclusive(pos: usize) -> MotionResult {
    MotionResult {
        pos,
        kind: MotionKind::Inclusive,
        want_col: None,
    }
}
