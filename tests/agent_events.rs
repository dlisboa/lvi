//! Agent events: the main loop applies the output and the end of a task.

use lvi::agent::AgentEvent;
use lvi::config::agents::Isolation;
use lvi::editor::tasks::{TaskId, TaskStatus};
use lvi::event::Event;
use lvi::testing::harness::Harness;

fn harness_with_task() -> (Harness, TaskId) {
    let mut h = Harness::new("|hello");
    let id = h
        .app
        .editor
        .tasks
        .add("fix it", "claude", Isolation::InPlace);
    h.app.editor.tasks.get_mut(id).expect("task").status = TaskStatus::Running;
    (h, id)
}

#[test]
fn lines_grow_the_log() {
    let (mut h, id) = harness_with_task();
    h.app.handle_event(Event::Agent(
        id,
        AgentEvent::Lines(vec!["a".into(), "b".into()]),
    ));
    h.app
        .handle_event(Event::Agent(id, AgentEvent::Lines(vec!["c".into()])));
    assert_eq!(
        h.app.editor.tasks.get(id).expect("task").log,
        ["a", "b", "c"]
    );
}

#[test]
fn done_sets_the_status_and_the_message() {
    let (mut h, id) = harness_with_task();
    h.app.handle_event(Event::Agent(id, AgentEvent::Done(None)));
    assert_eq!(
        h.app.editor.tasks.get(id).expect("task").status,
        TaskStatus::Done
    );
    assert_eq!(h.message().as_deref(), Some("task 1 done: fix it (:tasks)"));
}

#[test]
fn failure_shows_why() {
    let (mut h, id) = harness_with_task();
    h.app.handle_event(Event::Agent(
        id,
        AgentEvent::Done(Some("exit status 2".into())),
    ));
    let task = h.app.editor.tasks.get(id).expect("task");
    assert_eq!(task.status, TaskStatus::Failed("exit status 2".into()));
    assert_eq!(
        h.message().as_deref(),
        Some("task 1 failed: exit status 2 (:tasks)")
    );
}

#[test]
fn a_cancelled_task_stays_cancelled() {
    let (mut h, id) = harness_with_task();
    h.app.editor.tasks.get_mut(id).expect("task").status = TaskStatus::Cancelled;
    h.app
        .handle_event(Event::Agent(id, AgentEvent::Done(Some("killed".into()))));
    assert_eq!(
        h.app.editor.tasks.get(id).expect("task").status,
        TaskStatus::Cancelled
    );
    assert_eq!(h.message(), None);
}
