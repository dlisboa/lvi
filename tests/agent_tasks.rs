//! `:ai` and `:task-cancel` with the fake agent.

use lvi::editor::tasks::{TaskId, TaskStatus};
use lvi::testing::fake_agent::FakeAgent;
use lvi::testing::harness::Harness;

fn setup() -> (Harness, FakeAgent) {
    let fake = FakeAgent::new();
    (Harness::with_agents("|hello\n", fake.spawner()), fake)
}

fn status(h: &Harness, id: u32) -> TaskStatus {
    h.app
        .editor
        .tasks
        .get(TaskId(id))
        .expect("task")
        .status
        .clone()
}

#[test]
fn ai_starts_a_running_task_with_context() {
    let (mut h, fake) = setup();
    h.keys(":ai fix the bug<CR>");
    assert_eq!(status(&h, 1), TaskStatus::Running);
    assert_eq!(h.message().as_deref(), Some("task 1 running: fix the bug"));
    let launch = &fake.launches()[0];
    assert_eq!(launch.spec.name, "claude");
    assert!(
        launch
            .prompt
            .starts_with("fix the bug\n\nContext from the editor lvi:")
    );
    assert!(launch.prompt.contains("- Project root: "));
}

#[test]
fn at_name_picks_the_agent() {
    let (mut h, fake) = setup();
    h.keys(":ai @codex explain this<CR>");
    assert_eq!(fake.launches()[0].spec.name, "codex");
    h.keys(":agent @nope x<CR>");
    assert_eq!(h.message().as_deref(), Some("E901: no agent named nope"));
    h.keys(":ai<CR>");
    assert!(h.message().is_some_and(|m| m.starts_with("E471")));
    assert_eq!(h.app.editor.tasks.all().len(), 1);
}

#[test]
fn output_and_exit_reach_the_task() {
    let (mut h, fake) = setup();
    h.keys(":ai go<CR>");
    fake.say(0, "working\n");
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| !t.log.is_empty())
    });
    fake.finish(0, None);
    h.wait_until(|h| status(h, 1) == TaskStatus::Done);
    assert_eq!(
        h.app.editor.tasks.get(TaskId(1)).expect("task").log,
        ["working"]
    );
    assert_eq!(h.message().as_deref(), Some("task 1 done: go (:tasks)"));
}

#[test]
fn a_failed_exit_is_a_failed_task() {
    let (mut h, fake) = setup();
    h.keys(":ai go<CR>");
    fake.finish(0, Some("exit status: 2"));
    h.wait_until(|h| status(h, 1) != TaskStatus::Running);
    assert_eq!(status(&h, 1), TaskStatus::Failed("exit status: 2".into()));
}

#[test]
fn max_parallel_queues_the_next_task() {
    let (mut h, fake) = setup();
    h.app.editor.config.agents.max_parallel = 1;
    h.keys(":ai one<CR>:ai two<CR>");
    assert_eq!(status(&h, 2), TaskStatus::Queued);
    assert_eq!(fake.launches().len(), 1);
    fake.finish(0, None);
    h.wait_until(|h| status(h, 2) == TaskStatus::Running);
    assert_eq!(fake.launches().len(), 2);
    assert_eq!(status(&h, 1), TaskStatus::Done);
}

#[test]
fn cancel_stops_the_newest_task_and_it_stays_cancelled() {
    let (mut h, fake) = setup();
    h.keys(":ai one<CR>:task-cancel<CR>");
    assert_eq!(status(&h, 1), TaskStatus::Cancelled);
    assert!(fake.was_cancelled(0));
    assert_eq!(h.message().as_deref(), Some("task 1 cancelled"));
    // The exit of the killed process arrives after the cancel.
    h.wait_until(|h| {
        h.app
            .editor
            .tasks
            .get(TaskId(1))
            .is_some_and(|t| t.ended.is_some())
    });
    h.pump();
    assert_eq!(status(&h, 1), TaskStatus::Cancelled);
}

#[test]
fn cancel_a_queued_task_and_the_errors() {
    let (mut h, fake) = setup();
    h.app.editor.config.agents.max_parallel = 1;
    h.keys(":ai one<CR>:ai two<CR>:task-cancel 2<CR>");
    assert_eq!(status(&h, 2), TaskStatus::Cancelled);
    assert_eq!(fake.launches().len(), 1);
    h.keys(":task-cancel 2<CR>");
    assert_eq!(h.message().as_deref(), Some("E906: task 2 is not running"));
    h.keys(":task-cancel 9<CR>");
    assert_eq!(h.message().as_deref(), Some("E905: no task 9"));
    h.keys(":task-cancel x<CR>");
    assert!(h.message().is_some_and(|m| m.starts_with("E474")));
    fake.finish(0, None);
    h.wait_until(|h| status(h, 1) == TaskStatus::Done);
    h.keys(":task-cancel<CR>");
    assert_eq!(h.message().as_deref(), Some("E904: no task to stop"));
}

#[test]
fn without_the_runtime_ai_says_so() {
    let mut h = Harness::new("|hello\n");
    h.keys(":ai go<CR>");
    assert!(h.message().is_some_and(|m| m.starts_with("E902")));
}

#[test]
fn a_program_that_does_not_start_fails_the_task() {
    let mut h = Harness::new("|x\n");
    let (tx, _rx) = std::sync::mpsc::channel();
    h.app
        .enable_agents(lvi::agent::runner::process_spawner(), tx);
    let spec = &mut h.app.editor.config.agents.agents[0];
    spec.command = vec!["lvi-no-such-agent".into()];
    h.keys(":ai go<CR>");
    let TaskStatus::Failed(why) = status(&h, 1) else {
        panic!("a failed task")
    };
    assert!(why.starts_with("cannot start lvi-no-such-agent:"), "{why}");
}

fn setup_text(text: &str) -> (Harness, FakeAgent) {
    let fake = FakeAgent::new();
    (Harness::with_agents(text, fake.spawner()), fake)
}

#[test]
fn a_range_sends_its_lines() {
    let (mut h, fake) = setup_text("|a\nb\nc\nd\n");
    h.keys(":2,3ai explain<CR>");
    let prompt = &fake.launches()[0].prompt;
    assert!(
        prompt.contains("- Selected lines 2-3:\n```\nb\nc\n```"),
        "{prompt}"
    );
    h.keys(":ai plain<CR>");
    assert!(!fake.launches()[1].prompt.contains("Selected"));
}

#[test]
fn a_visual_selection_is_a_range() {
    let (mut h, fake) = setup_text("|a\nb\nc\nd\n");
    h.keys("jVj:ai explain<CR>");
    let prompt = &fake.launches()[0].prompt;
    assert!(
        prompt.contains("- Selected lines 2-3:\n```\nb\nc\n```"),
        "{prompt}"
    );
    h.keys(":%ai all<CR>");
    assert!(fake.launches()[1].prompt.contains("- Selected lines 1-4:"));
    h.keys(":3ai one<CR>");
    assert!(
        fake.launches()[2]
            .prompt
            .contains("- Selected line 3:\n```\nc\n```")
    );
}

#[test]
fn diagnostics_of_the_cursor_line_or_the_range_go_along() {
    use lvi::editor::lsp_state::{Diagnostic, Severity};
    let (mut h, fake) = setup_text("a\n|b\nc\nd\n");
    let diag = |at: usize, message: &str| Diagnostic {
        range: (at, at + 1),
        severity: Severity::Error,
        message: message.into(),
        source: Some("rustc".into()),
        code: Some("E1".into()),
    };
    let doc = h.app.editor.current_mut().1;
    doc.diagnostics = vec![diag(0, "on a"), diag(2, "on b"), diag(6, "on d")];
    h.keys(":ai fix<CR>");
    let prompt = &fake.launches()[0].prompt;
    assert!(
        prompt.contains("- Diagnostics:\n  - line 2: error: on b (rustc E1)\n"),
        "{prompt}"
    );
    assert!(!prompt.contains("on a") && !prompt.contains("on d"));
    h.keys(":1,4ai fix<CR>");
    let all = &fake.launches()[1].prompt;
    assert!(
        all.contains("on a") && all.contains("on b") && all.contains("on d"),
        "{all}"
    );
}
