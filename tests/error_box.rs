//! Errors show in a box above the command line (`ui::error_box`).

use vibi::testing::harness::Harness;

fn rows(h: &Harness) -> Vec<String> {
    h.screen().lines().map(str::to_string).collect()
}

#[test]
fn an_error_is_a_box_with_a_title() {
    let mut h = Harness::with_size("|hello\n", 60, 12);
    h.keys(":nosuchcommand<CR>");
    let rows = rows(&h);
    let at = |needle: &str| rows.iter().position(|r| r.contains(needle));
    assert!(at("E492") < at("NOR"), "the box is above the status line");
    let screen = rows.join("\n");
    assert!(screen.contains("╭─ Error"), "{screen}");
    assert!(screen.contains("E492: Not an editor command: nosuchcommand"));
    assert!(screen.contains("╰"), "{screen}");
}

#[test]
fn a_long_error_wraps_inside_the_box() {
    let mut h = Harness::with_size("|hello\n", 30, 14);
    let text = "Language server: /Users/me/.local/share/mise/installs/ruby/3.3.10/lib/ruby_lsp/document.rb:298";
    h.app
        .editor
        .set_error(format!("{text}\nfrom /another/line.rb:1"));
    h.app.render().expect("render");
    let rows = rows(&h);
    let boxed: Vec<&String> = rows.iter().filter(|r| r.contains('│')).collect();
    assert!(boxed.len() >= 4, "wrapped rows: {boxed:?}");
    assert!(rows.iter().all(|r| r.chars().count() <= 30), "{rows:?}");
    assert!(boxed.iter().any(|r| r.contains("/another/line.rb")));
}

#[test]
fn the_title_is_red_and_the_text_is_not() {
    let mut h = Harness::with_size("|hello\n", 40, 12);
    h.app.editor.set_error("boom");
    h.app.render().expect("render");
    let theme = h.app.editor.config.theme.clone();
    let screen = &h.app.backend().screen;
    let (mut title, mut text) = (None, None);
    for y in 0..12 {
        for x in 0..40 {
            let cell = screen.get(x, y).expect("a cell");
            match cell.symbol.as_str() {
                "E" if title.is_none() => title = Some(cell.style),
                "b" if text.is_none() => text = Some(cell.style),
                _ => {}
            }
        }
    }
    assert_eq!(title.expect("title").fg, theme.message_error.fg);
    assert_eq!(text.expect("text").fg, theme.popup.fg);
}

#[test]
fn a_warning_stays_on_the_message_line() {
    let mut h = Harness::with_size("|foo bar foo\n", 30, 6);
    h.keys("/foo<CR>n");
    let screen = h.screen();
    assert!(!screen.contains("╭"), "{screen}");
    assert!(screen.contains("search hit BOTTOM"), "{screen}");
}
