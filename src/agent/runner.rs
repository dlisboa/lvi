//! Start an agent process and report its output as events.
//!
//! ```text
//!                   ┌─ stdout thread ─ format::log_lines ─┐
//! start ─▶ Process ─┤                                      ├─ Event::Agent ─▶ main loop
//!                   ├─ stderr thread ─ plain lines ───────┤
//!                   └─ wait thread: join both, then wait() ─ Event::Agent(Done)
//! ```
//!
//! The wait thread joins the two reader threads before it asks for the
//! exit status, so all `Lines` events come before `Done`.
//!
//! The process runs in its own process group. `cancel` sends `SIGTERM` to
//! the group, and `SIGKILL` two seconds later if the process is still
//! there. Tests replace `process_spawner` with `testing::fake_agent`.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use super::AgentEvent;
use super::format::log_lines;
use crate::config::agents::{AgentSpec, OutputFormat, PromptVia};
use crate::editor::tasks::TaskId;
use crate::event::Event;

/// What to run: the agent, the full prompt and the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// The agent.
    pub spec: AgentSpec,
    /// The text for the agent (`prompt::build`).
    pub prompt: String,
    /// The working directory.
    pub cwd: PathBuf,
}

/// A started process, as the runner needs it.
pub struct Process {
    /// The standard output.
    pub stdout: Box<dyn Read + Send>,
    /// The standard error.
    pub stderr: Box<dyn Read + Send>,
    /// Wait for the exit. `None` is success, the text says what failed.
    pub wait: Box<dyn FnOnce() -> Option<String> + Send>,
    /// Stop the process.
    pub cancel: Arc<dyn Fn() + Send + Sync>,
}

/// Starts the process of a launch. Tests use `testing::fake_agent`.
pub type Spawner = Arc<dyn Fn(&Launch) -> io::Result<Process> + Send + Sync>;

/// The handle of a running task.
#[derive(Clone)]
pub struct Handle {
    cancel: Arc<dyn Fn() + Send + Sync>,
}

impl std::fmt::Debug for Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Handle").finish_non_exhaustive()
    }
}

impl Handle {
    /// Stop the process.
    pub fn cancel(&self) {
        (self.cancel)();
    }
}

/// Start `launch` and the threads that report to `events`.
///
/// # Errors
///
/// Returns the error of the spawner, for example a program that is not
/// on `PATH`.
pub fn start(
    spawner: &Spawner,
    id: TaskId,
    launch: &Launch,
    events: &Sender<Event>,
) -> io::Result<Handle> {
    let process = spawner(launch)?;
    let format = launch.spec.output;
    let out = spawn_reader(id, process.stdout, format, events.clone());
    let err = spawn_reader(id, process.stderr, OutputFormat::Plain, events.clone());
    let (wait, events) = (process.wait, events.clone());
    thread::spawn(move || {
        let _ = out.join();
        let _ = err.join();
        let _ = events.send(Event::Agent(id, AgentEvent::Done(wait())));
    });
    Ok(Handle {
        cancel: process.cancel,
    })
}

/// A thread that sends the lines of `reader` as events.
fn spawn_reader(
    id: TaskId,
    reader: Box<dyn Read + Send>,
    format: OutputFormat,
    events: Sender<Event>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            if !matches!(reader.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
                return;
            }
            let line = String::from_utf8_lossy(&buf);
            let lines = log_lines(format, line.trim_end_matches(['\n', '\r']));
            if !lines.is_empty()
                && events
                    .send(Event::Agent(id, AgentEvent::Lines(lines)))
                    .is_err()
            {
                return;
            }
        }
    })
}

/// The spawner of the real editor: run the command of the spec.
pub fn process_spawner() -> Spawner {
    Arc::new(|launch| {
        let spec = &launch.spec;
        let mut words = spec.command.iter().map(|w| {
            if spec.prompt_via == PromptVia::Arg && w == "{prompt}" {
                launch.prompt.clone()
            } else {
                w.clone()
            }
        });
        let program = words
            .next()
            .ok_or_else(|| io::Error::other("the command is empty"))?;
        let mut child = Command::new(program)
            .args(words)
            .current_dir(&launch.cwd)
            .process_group(0)
            .stdin(if spec.prompt_via == PromptVia::Stdin {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            let prompt = launch.prompt.clone();
            thread::spawn(move || stdin.write_all(prompt.as_bytes()));
        }
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("no stdout"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("no stderr"))?;
        let exited = Arc::new(AtomicBool::new(false));
        let pid = child.id();
        let flag = exited.clone();
        let wait = move || {
            let status = child.wait();
            flag.store(true, Ordering::SeqCst);
            match status {
                Ok(s) if s.success() => None,
                Ok(s) => Some(s.to_string()),
                Err(e) => Some(e.to_string()),
            }
        };
        let cancel = move || stop_group(pid, &exited);
        Ok(Process {
            stdout: Box::new(stdout),
            stderr: Box::new(stderr),
            wait: Box::new(wait),
            cancel: Arc::new(cancel),
        })
    })
}

/// `SIGTERM` to the process group `pid`, and `SIGKILL` after 2 seconds
/// if `exited` is still false.
fn stop_group(pid: u32, exited: &Arc<AtomicBool>) {
    signal_group("TERM", pid);
    let exited = exited.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(2));
        if !exited.load(Ordering::SeqCst) {
            signal_group("KILL", pid);
        }
    });
}

/// Send a signal to the process group of `pid`. `/bin/kill` does it, so
/// that lvi needs no `unsafe` for it.
fn signal_group(signal: &str, pid: u32) {
    let _ = Command::new("/bin/kill")
        .args([format!("-{signal}"), "--".into(), format!("-{pid}")])
        .stderr(Stdio::null())
        .status();
}
