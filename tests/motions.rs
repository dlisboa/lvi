//! Table tests for `core::motion`. Each case: text with a `|` cursor, a
//! motion, a count, and the expected text with the `|` at the new place.

use ropey::Rope;
use vibi::core::cursor::Cursor;
use vibi::core::motion::{CharSearch, Motion, MotionCtx, MotionKind, MotionResult, apply_motion};
use vibi::testing::markup;

fn run(
    before: &str,
    motion: Motion,
    count: Option<usize>,
    ctx: &MotionCtx,
) -> (String, Option<MotionResult>) {
    let (text, cursors) = markup::parse(before);
    let rope = Rope::from_str(&text);
    let result = apply_motion(&rope, &Cursor::at(cursors[0]), motion, count, ctx);
    (text, result)
}

#[track_caller]
fn case_with(before: &str, motion: Motion, count: Option<usize>, ctx: &MotionCtx, after: &str) {
    let (text, result) = run(before, motion, count, ctx);
    let result = result.unwrap_or_else(|| panic!("{motion:?} on {before:?} failed"));
    assert_eq!(
        markup::render(&text, &[result.pos]),
        after,
        "{motion:?} count {count:?} on {before:?}"
    );
}

#[track_caller]
fn case(before: &str, motion: Motion, count: Option<usize>, after: &str) {
    case_with(before, motion, count, &MotionCtx::default(), after);
}

#[track_caller]
fn fails(before: &str, motion: Motion) {
    let (_, result) = run(before, motion, None, &MotionCtx::default());
    assert!(
        result.is_none(),
        "{motion:?} on {before:?} must fail, got {result:?}"
    );
}

fn find(ch: char, forward: bool, till: bool) -> Motion {
    Motion::FindChar(CharSearch { ch, forward, till })
}

const W: Motion = Motion::WordStart { big: false };
const E: Motion = Motion::WordEnd { big: false };
const B: Motion = Motion::WordBack { big: false };

#[test]
fn h_and_l() {
    case("ab|c", Motion::Left, None, "a|bc");
    case("abc|d", Motion::Left, Some(9), "|abcd");
    fails("|abc", Motion::Left);
    case("|abc", Motion::Right, None, "a|bc");
    case("a|bc", Motion::Right, Some(9), "abc|");
    case("ab|c\nd", Motion::Right, None, "abc|\nd");
    fails("|", Motion::Right);
    fails("abc|\nd", Motion::Right);
}

#[test]
fn j_and_k() {
    case("a|bc\nde", Motion::Down, None, "abc\nd|e");
    case("abc|d\nxy", Motion::Down, None, "abcd\nx|y");
    case("ab\nc|d", Motion::Up, None, "a|b\ncd");
    case("|a\nb\nc", Motion::Down, Some(9), "a\nb\n|c");
    fails("ab\n|c", Motion::Down);
    fails("a|b\nc", Motion::Up);
    fails("a|b\n", Motion::Down);
}

/// Apply `motion` twice, and carry `want_col` from the first result.
fn twice(before: &str, motion: Motion) -> String {
    let (text, cursors) = markup::parse(before);
    let rope = Rope::from_str(&text);
    let ctx = MotionCtx::default();
    let first = apply_motion(&rope, &Cursor::at(cursors[0]), motion, None, &ctx).expect("first");
    let cursor = Cursor {
        pos: first.pos,
        anchor: None,
        want_col: first.want_col,
    };
    let second = apply_motion(&rope, &cursor, motion, None, &ctx).expect("second");
    markup::render(&text, &[second.pos])
}

#[test]
fn j_keeps_display_col_through_short_line() {
    assert_eq!(twice("abc|d\nx\nabcd", Motion::Down), "abcd\nx\nabc|d");
}

#[test]
fn j_with_tabs_and_wide() {
    assert_eq!(
        twice("ab|cd\n\tx\n日本語x", Motion::Down),
        "abcd\n\tx\n日|本語x"
    );
}

#[test]
fn w_word_starts() {
    case("|foo bar", W, None, "foo |bar");
    case("fo|o\n  bar", W, None, "foo\n  |bar");
    case("|a b c d", W, Some(3), "a b c |d");
}

#[test]
fn w_punct_vs_word() {
    case("|foo.bar", W, None, "foo|.bar");
    case("foo|.bar", W, None, "foo.|bar");
}

#[test]
fn big_w_skips_punct() {
    case(
        "|foo.bar baz",
        Motion::WordStart { big: true },
        None,
        "foo.bar |baz",
    );
}

#[test]
fn w_and_empty_lines() {
    case("fo|o\n\nbar", W, None, "foo\n|\nbar");
    case("foo\n|\nbar", W, None, "foo\n\n|bar");
}

#[test]
fn w_on_last_word_goes_to_end() {
    case("foo b|ar", W, None, "foo bar|");
    case("foo b|ar\n", W, None, "foo bar|\n");
    fails("foo bar|", W);
}

#[test]
fn e_word_ends() {
    case("|foo bar", E, None, "fo|o bar");
    case("fo|o bar", E, None, "foo ba|r");
    case("fo|o\n  bar", E, None, "foo\n  ba|r");
    case("fo|o\n\nbar", E, None, "foo\n\nba|r");
    case("|a.b c", Motion::WordEnd { big: true }, None, "a.|b c");
    fails("fo|o", E);
    fails("fo|o\n", E);
}

#[test]
fn b_word_back() {
    case("foo b|ar", B, None, "foo |bar");
    case("foo |bar", B, None, "|foo bar");
    case("foo\n\n|bar", B, None, "foo\n|\nbar");
    case("foo\n|\nbar", B, None, "|foo\n\nbar");
    case("a.b |c", Motion::WordBack { big: true }, None, "|a.b c");
    fails("|foo", B);
}

#[test]
fn line_start_first_non_blank_and_end() {
    case("  ab|c", Motion::LineStart, None, "|  abc");
    case("  ab|c", Motion::FirstNonBlank, None, "  |abc");
    case("|  abc", Motion::FirstNonBlank, None, "  |abc");
    case("|   \nx", Motion::FirstNonBlank, None, "  | \nx");
    case("|abc\ndef", Motion::LineEnd, None, "ab|c\ndef");
    case("|abc\ndef", Motion::LineEnd, Some(2), "abc\nde|f");
    case("|\nx", Motion::LineEnd, None, "|\nx");
}

#[test]
fn dollar_sets_want_col_to_max() {
    let (_, result) = run("|abc\nd", Motion::LineEnd, None, &MotionCtx::default());
    assert_eq!(result.expect("ok").want_col, Some(usize::MAX));
}

#[test]
fn g_and_gg() {
    case("|a\nb\n  c\n", Motion::FileEnd, None, "a\nb\n  |c\n");
    case("a\nb\n|c", Motion::FileEnd, Some(1), "|a\nb\nc");
    case("|a\nb", Motion::FileEnd, Some(99), "a\n|b");
    case("a\n|b", Motion::FileStart, None, "|a\nb");
    case("|a\n  b\nc", Motion::FileStart, Some(2), "a\n  |b\nc");
}

#[test]
fn f_t_and_backward_forms() {
    case("|abcabc", find('c', true, false), None, "ab|cabc");
    case("|abcabc", find('c', true, false), Some(2), "abcab|c");
    case("|abc", find('c', true, true), None, "a|bc");
    case("abca|bc", find('a', false, false), None, "abc|abc");
    case("abc|abc", find('a', false, true), None, "a|bcabc");
}

#[test]
fn f_fails_returns_none() {
    fails("|abc", find('z', true, false));
    fails("|ab\nc", find('c', true, false));
    fails("a|bc", find('z', false, false));
}

#[test]
fn t_adjacent_char_with_count_1_stays() {
    case("|abc", find('b', true, true), None, "|abc");
}

#[test]
fn repeat_find() {
    let f_c = MotionCtx {
        last_find: Some(CharSearch {
            ch: 'c',
            forward: true,
            till: false,
        }),
        ..MotionCtx::default()
    };
    case_with(
        "ab|cabc",
        Motion::RepeatFind { reverse: false },
        None,
        &f_c,
        "abcab|c",
    );
    case_with(
        "abcab|c",
        Motion::RepeatFind { reverse: true },
        None,
        &f_c,
        "ab|cabc",
    );
    let t_c = MotionCtx {
        last_find: Some(CharSearch {
            ch: 'c',
            forward: true,
            till: true,
        }),
        ..MotionCtx::default()
    };
    case_with(
        "a|bcabc",
        Motion::RepeatFind { reverse: false },
        None,
        &t_c,
        "abca|bc",
    );
    fails("a|bc", Motion::RepeatFind { reverse: false });
}

#[test]
fn percent_matches_pairs() {
    case("|a(b)c", Motion::MatchPair, None, "a(b|)c");
    case("a(b|)c", Motion::MatchPair, None, "a|(b)c");
    case("|(a(b)c)", Motion::MatchPair, None, "(a(b)c|)");
    case("|{\n  x\n}", Motion::MatchPair, None, "{\n  x\n|}");
    fails("|abc", Motion::MatchPair);
    fails("|(abc", Motion::MatchPair);
}

#[test]
fn percent_with_count_goes_to_percent_of_file() {
    case("|a\nb\nc\nd", Motion::MatchPair, Some(50), "a\n|b\nc\nd");
}

#[test]
fn motion_kinds() {
    let kind = |before: &str, m: Motion| {
        run(before, m, None, &MotionCtx::default())
            .1
            .expect("ok")
            .kind
    };
    assert_eq!(kind("|ab cd", W), MotionKind::Exclusive);
    assert_eq!(kind("|ab cd", E), MotionKind::Inclusive);
    assert_eq!(kind("|a\nb", Motion::Down), MotionKind::Linewise);
    assert_eq!(kind("|a\nb", Motion::FileEnd), MotionKind::Linewise);
    assert_eq!(kind("|abc", Motion::LineEnd), MotionKind::Inclusive);
    assert_eq!(kind("|abc", find('c', true, false)), MotionKind::Inclusive);
    assert_eq!(kind("ab|c", find('a', false, false)), MotionKind::Exclusive);
    assert_eq!(kind("|(a)", Motion::MatchPair), MotionKind::Inclusive);
}

#[test]
fn empty_and_eof_edge_cases() {
    let all = [
        Motion::Left,
        Motion::Right,
        Motion::Up,
        Motion::Down,
        W,
        E,
        B,
        Motion::WordStart { big: true },
        Motion::LineStart,
        Motion::FirstNonBlank,
        Motion::LineEnd,
        Motion::FileStart,
        Motion::FileEnd,
        find('x', true, false),
        find('x', false, true),
        Motion::RepeatFind { reverse: false },
        Motion::MatchPair,
    ];
    for text in ["", "\n", "\n\n"] {
        for motion in &all {
            for count in [None, Some(3)] {
                let (_, result) = run(&format!("|{text}"), *motion, count, &MotionCtx::default());
                let pos = result.map_or(0, |r| r.pos);
                assert!(pos <= text.len(), "{motion:?} on {text:?} went to {pos}");
            }
        }
    }
}
