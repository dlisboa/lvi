//! Normal-mode keys through the whole app, with the headless harness.

use vibi::editor::mode::Mode;
use vibi::testing::harness::Harness;

#[test]
fn harness_moves_cursor() {
    assert_eq!(
        Harness::new("|hello world").keys("w").markup(),
        "hello |world"
    );
}

#[test]
fn counts_and_motions() {
    assert_eq!(Harness::new("|a b c d e").keys("3w").markup(), "a b c |d e");
    assert_eq!(
        Harness::new("|a\nb\nc\nd").keys("2j").markup(),
        "a\nb\n|c\nd"
    );
    assert_eq!(
        Harness::new("|a\nb\nc\nd").keys("G").markup(),
        "a\nb\nc\n|d"
    );
    assert_eq!(
        Harness::new("a\nb\n|c\nd").keys("gg").markup(),
        "|a\nb\nc\nd"
    );
    assert_eq!(
        Harness::new("|a\nb\nc\nd").keys("3G").markup(),
        "a\nb\n|c\nd"
    );
}

#[test]
fn l_stops_at_last_char_in_normal_mode() {
    assert_eq!(Harness::new("a|bc").keys("5l").markup(), "ab|c");
    assert_eq!(Harness::new("|abc\nd").keys("w").markup(), "abc\n|d");
}

#[test]
fn dollar_then_j_keeps_end_of_line() {
    assert_eq!(
        Harness::new("|ab\nlonger\nx").keys("$j").markup(),
        "ab\nlonge|r\nx"
    );
    assert_eq!(
        Harness::new("|ab\nlonger\nx").keys("$jj").markup(),
        "ab\nlonger\n|x"
    );
}

#[test]
fn find_and_repeat() {
    assert_eq!(Harness::new("|a,b,c,d").keys("f,;;").markup(), "a,b,c|,d");
    assert_eq!(Harness::new("|a,b,c,d").keys("f,;;,").markup(), "a,b|,c,d");
    assert_eq!(Harness::new("|a,b,c,d").keys("2t,").markup(), "a,|b,c,d");
}

#[test]
fn arrows_and_home_end() {
    assert_eq!(
        Harness::new("|abc\ndef").keys("<Right><Down>").markup(),
        "abc\nd|ef"
    );
    assert_eq!(Harness::new("a|bc").keys("<End>").markup(), "ab|c");
    assert_eq!(Harness::new("ab|c").keys("<Home>").markup(), "|abc");
}

#[test]
fn huge_count_saturates() {
    let mut h = Harness::new("|a\nb\nc");
    h.keys("99999999999999999999j");
    assert_eq!(h.markup(), "a\nb\n|c");
}

#[test]
fn esc_cancels_pending_operator() {
    assert_eq!(Harness::new("|ab cd").keys("d<Esc>w").markup(), "ab |cd");
}

#[test]
fn unknown_keys_do_nothing() {
    let mut h = Harness::new("a|bc");
    h.keys("QgQ");
    assert_eq!(h.markup(), "a|bc");
    assert_eq!(h.mode(), Mode::Normal);
}

#[test]
fn screen_follows_cursor() {
    let text: String = (1..=40)
        .map(|i| format!("line {i}\n"))
        .collect::<Vec<_>>()
        .concat();
    let mut h = Harness::with_size(&format!("|{text}"), 30, 10);
    h.keys("30j");
    assert!(h.screen().contains("31 line 31"));
    assert!(!h.screen().contains("  1 line 1\n"));
}

/// The frame after `w` writes only the changed cells: the status line
/// position and the cursor. `docs/walkthroughs/movement-key.md` shows
/// these bytes.
#[test]
fn w_writes_only_the_changed_cells() {
    use vibi::app::App;
    use vibi::config::Config;
    use vibi::editor::Editor;
    use vibi::event::Event;
    use vibi::input::notation::key;
    use vibi::term::backend::TerminalBackend;

    let editor = Editor::with_text(Config::default(), "hello world\n");
    let mut app = App::new(editor, TerminalBackend::new(Vec::new(), (24, 3)));
    app.render().expect("first frame");
    let first_len = app.backend().output().len();
    app.handle_event(Event::Key(key("w")));
    app.render().expect("second frame");
    let frame = String::from_utf8_lossy(&app.backend().output()[first_len..]).into_owned();
    println!("{}", frame.escape_debug());
    assert!(
        frame.contains("m7\x1b[0m"),
        "only the column digit changes: 1:1 becomes 1:7"
    );
    assert!(
        frame.contains("\x1b[1;11H"),
        "the cursor goes to the w of world"
    );
    assert!(!frame.contains("hello"), "the text line did not change");
    assert!(frame.ends_with("\x1b[?25h\x1b[?2026l"));
}

/// The screens before and after `w`, for the movement walkthrough.
#[test]
fn w_screens_for_walkthrough() {
    let mut h = Harness::with_size("|hello world\nsecond line", 32, 5);
    h.assert_screen("p1_move_before");
    h.keys("w");
    h.assert_screen("p1_move_after");
}
