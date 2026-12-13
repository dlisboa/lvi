//! The agent UI: the status line, the task window and the task picker.

use lvi::testing::fake_agent::FakeAgent;
use lvi::testing::harness::Harness;

fn setup() -> (Harness, FakeAgent) {
    let fake = FakeAgent::new();
    (Harness::with_agents("|hello\n", fake.spawner()), fake)
}

#[test]
fn the_status_line_counts_the_tasks() {
    let (mut h, fake) = setup();
    assert!(!h.screen().contains('⟳'), "no tasks: no segment");
    h.keys(":ai one<CR>:ai two<CR>");
    assert!(h.screen().contains("⟳2"), "{}", h.screen());
    fake.finish(0, None);
    fake.finish(1, Some("exit status: 1"));
    h.wait_until(|h| h.app.editor.tasks.counts() == (0, 1, 1));
    let screen = h.screen();
    assert!(screen.contains("✓1") && screen.contains("✗1"), "{screen}");
    assert!(!screen.contains('⟳'));
}

#[test]
fn task_open_shows_a_log_that_grows_and_follows() {
    let (mut h, fake) = setup();
    h.keys(":ai fix it<CR>:task-open<CR>");
    assert!(h.screen().contains("# Task 1: fix it"), "{}", h.screen());
    assert!(h.screen().contains("[task 1]"));
    for n in 0..40 {
        fake.say(0, &format!("step {n}\n"));
    }
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(lvi::editor::tasks::TaskId(1))
            .is_some_and(|t| t.log.len() == 40)
    });
    let screen = h.screen();
    assert!(
        screen.contains("step 39"),
        "the window follows the end:\n{screen}"
    );
    assert!(!screen.contains("step 0\n"), "the top has scrolled away");
    fake.finish(0, None);
    h.wait_until(|h| h.app.editor.tasks.counts().1 == 1);
    assert!(h.screen().contains("done"), "{}", h.screen());
}

#[test]
fn a_window_that_is_not_at_the_end_keeps_its_place() {
    let (mut h, fake) = setup();
    h.keys(":ai go<CR>:task-open<CR>");
    fake.say(0, "a\nb\nc\n");
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(lvi::editor::tasks::TaskId(1))
            .is_some_and(|t| t.log.len() == 3)
    });
    h.keys("gg");
    fake.say(0, "d\n");
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(lvi::editor::tasks::TaskId(1))
            .is_some_and(|t| t.log.len() == 4)
    });
    let pos = h.app.editor.current().0.cursors.primary().pos;
    assert_eq!(pos, 0, "the cursor stays on the first line");
}

#[test]
fn a_task_window_closes_without_a_warning() {
    let (mut h, _fake) = setup();
    h.keys(":ai go<CR>:task-open<CR>:q<CR>");
    assert_eq!(h.app.editor.views.len(), 1);
    assert!(!h.app.editor.should_quit);
}

#[test]
fn task_open_errors() {
    let (mut h, _fake) = setup();
    h.keys(":task-open<CR>");
    assert_eq!(h.message().as_deref(), Some("E904: no tasks yet"));
    h.keys(":task-open 9<CR>");
    assert_eq!(h.message().as_deref(), Some("E905: no task 9"));
}

#[test]
fn the_picker_lists_tasks_and_opens_one() {
    let (mut h, _fake) = setup();
    h.keys(":ai first thing<CR>:ai @codex second thing<CR>");
    h.keys("<Space>t");
    let screen = h.screen();
    assert!(
        screen.contains("#2 running") && screen.contains("second thing"),
        "{screen}"
    );
    assert!(
        screen.contains("#1 running") && screen.contains("first thing"),
        "{screen}"
    );
    h.keys("<CR>");
    assert!(
        h.screen().contains("# Task 2: second thing"),
        "{}",
        h.screen()
    );
    h.keys(":tasks<CR>");
    assert!(h.screen().contains("tasks"));
}

#[test]
fn an_empty_task_picker_says_so() {
    let (mut h, _fake) = setup();
    h.keys(":tasks<CR>");
    assert_eq!(h.message().as_deref(), Some("No tasks found"));
}
