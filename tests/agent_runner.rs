//! The runner with a real process and with the fake agent.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use lvi::agent::AgentEvent;
use lvi::agent::runner::{Launch, process_spawner, start};
use lvi::config::agents::{AgentSpec, Isolation, OutputFormat, PromptVia};
use lvi::editor::tasks::TaskId;
use lvi::event::Event;
use lvi::testing::fake_agent::FakeAgent;

fn launch(command: &[&str], via: PromptVia) -> Launch {
    Launch {
        spec: AgentSpec {
            name: "test".into(),
            command: command.iter().map(ToString::to_string).collect(),
            prompt_via: via,
            output: OutputFormat::Plain,
            isolation: Isolation::InPlace,
        },
        prompt: "the prompt".into(),
        cwd: PathBuf::from("."),
    }
}

/// All events of task 7 until `Done`: the lines, and the failure.
fn collect(rx: &mpsc::Receiver<Event>) -> (Vec<String>, Option<String>) {
    let mut lines = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_secs(10)).expect("an event") {
            Event::Agent(TaskId(7), AgentEvent::Lines(l)) => lines.extend(l),
            Event::Agent(TaskId(7), AgentEvent::Done(failure)) => return (lines, failure),
            other => panic!("unexpected {other:?}"),
        }
    }
}

#[test]
fn real_process_output_and_exit_status() {
    let (tx, rx) = mpsc::channel();
    let l = launch(
        &["sh", "-c", "echo out; echo err 1>&2; exit 3"],
        PromptVia::Arg,
    );
    start(&process_spawner(), TaskId(7), &l, &tx).expect("sh starts");
    let (mut lines, failure) = collect(&rx);
    lines.sort();
    assert_eq!(lines, ["err", "out"]);
    assert_eq!(failure.as_deref(), Some("exit status: 3"));
}

#[test]
fn the_prompt_goes_in_the_argument_or_on_stdin() {
    let (tx, rx) = mpsc::channel();
    let by_arg = launch(&["echo", "{prompt}"], PromptVia::Arg);
    start(&process_spawner(), TaskId(7), &by_arg, &tx).expect("echo starts");
    assert_eq!(collect(&rx), (vec!["the prompt".to_string()], None));
    let by_stdin = launch(&["cat"], PromptVia::Stdin);
    start(&process_spawner(), TaskId(7), &by_stdin, &tx).expect("cat starts");
    assert_eq!(collect(&rx), (vec!["the prompt".to_string()], None));
}

#[test]
fn a_missing_program_is_an_error() {
    let (tx, _rx) = mpsc::channel();
    let l = launch(&["lvi-no-such-agent"], PromptVia::Arg);
    assert!(start(&process_spawner(), TaskId(7), &l, &tx).is_err());
}

#[test]
fn cancel_stops_a_real_process() {
    let (tx, rx) = mpsc::channel();
    let l = launch(&["sh", "-c", "echo up; sleep 30"], PromptVia::Arg);
    let handle = start(&process_spawner(), TaskId(7), &l, &tx).expect("sh starts");
    let first = rx.recv_timeout(Duration::from_secs(10)).expect("an event");
    assert!(matches!(first, Event::Agent(_, AgentEvent::Lines(_))));
    handle.cancel();
    let (_, failure) = collect(&rx);
    assert!(failure.is_some_and(|f| f.contains("signal")));
}

#[test]
fn the_fake_agent_is_scripted() {
    let (tx, rx) = mpsc::channel();
    let fake = FakeAgent::new();
    let l = launch(&["fake"], PromptVia::Arg);
    start(&fake.spawner(), TaskId(7), &l, &tx).expect("the fake starts");
    fake.say(0, "one\ntwo\n");
    fake.finish(0, Some("exit status: 1"));
    let (lines, failure) = collect(&rx);
    assert_eq!(lines, ["one", "two"]);
    assert_eq!(failure.as_deref(), Some("exit status: 1"));
    assert_eq!(fake.launches(), [l]);
}
