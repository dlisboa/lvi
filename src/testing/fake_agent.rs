//! A scripted agent for tests. It runs no program.
//!
//! ```text
//! test ── say(n, text) ──▶ pipe ──▶ the reader thread of the runner
//! test ── finish(n, failure) ──▶ close the pipes, then `wait` answers
//! ```
//!
//! `n` is the number of the launch, from 0 in the order of the launches.

use std::io::{PipeWriter, Write};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::agent::runner::{Launch, Process, Spawner};

#[derive(Default)]
struct Proc {
    out: Option<PipeWriter>,
    err: Option<PipeWriter>,
    failure: Option<String>,
    cancelled: bool,
}

#[derive(Default)]
struct Inner {
    launches: Vec<Launch>,
    procs: Vec<Proc>,
}

/// A fake agent. Clones share the state.
#[derive(Clone, Default)]
pub struct FakeAgent {
    inner: Arc<Mutex<Inner>>,
}

fn lock(inner: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    inner
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl FakeAgent {
    /// A new fake.
    pub fn new() -> Self {
        Self::default()
    }

    /// A spawner that starts fake processes.
    pub fn spawner(&self) -> Spawner {
        let fake = self.clone();
        Arc::new(move |launch| {
            let (stdout, out) = std::io::pipe()?;
            let (stderr, err) = std::io::pipe()?;
            let n = {
                let mut inner = lock(&fake.inner);
                inner.launches.push(launch.clone());
                inner.procs.push(Proc {
                    out: Some(out),
                    err: Some(err),
                    ..Proc::default()
                });
                inner.procs.len() - 1
            };
            let (for_wait, for_cancel) = (fake.clone(), fake.clone());
            Ok(Process {
                stdout: Box::new(stdout),
                stderr: Box::new(stderr),
                wait: Box::new(move || lock(&for_wait.inner).procs[n].failure.clone()),
                cancel: Arc::new(move || for_cancel.cancel(n)),
            })
        })
    }

    fn cancel(&self, n: usize) {
        let mut inner = lock(&self.inner);
        let p = &mut inner.procs[n];
        p.cancelled = true;
        p.failure = Some("signal: 15 (SIGTERM)".into());
        (p.out, p.err) = (None, None);
    }

    /// Write `text` to the standard output of launch `n`.
    ///
    /// # Panics
    ///
    /// Panics if the process has no pipe left (it ended).
    pub fn say(&self, n: usize, text: &str) {
        let mut inner = lock(&self.inner);
        let out = inner.procs[n].out.as_mut().expect("the process still runs");
        out.write_all(text.as_bytes()).expect("write to the pipe");
    }

    /// Write `text` to the standard error of launch `n`.
    ///
    /// # Panics
    ///
    /// Panics if the process has no pipe left (it ended).
    pub fn say_err(&self, n: usize, text: &str) {
        let mut inner = lock(&self.inner);
        let err = inner.procs[n].err.as_mut().expect("the process still runs");
        err.write_all(text.as_bytes()).expect("write to the pipe");
    }

    /// End launch `n`: close its pipes. `failure` is the text of a failed
    /// exit, `None` for success.
    pub fn finish(&self, n: usize, failure: Option<&str>) {
        let mut inner = lock(&self.inner);
        let p = &mut inner.procs[n];
        p.failure = failure.map(str::to_string);
        (p.out, p.err) = (None, None);
    }

    /// The launches so far.
    pub fn launches(&self) -> Vec<Launch> {
        lock(&self.inner).launches.clone()
    }

    /// True if launch `n` was cancelled.
    pub fn was_cancelled(&self, n: usize) -> bool {
        lock(&self.inner).procs.get(n).is_some_and(|p| p.cancelled)
    }
}
