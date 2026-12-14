//! Background jobs: a worker thread that sends items to the main thread
//! in batches. The pickers use them to list files and to grep, and the
//! `:sh` popup uses one to run a command.
//!
//! ```text
//! worker thread:  work(&Sink) ── add ─▶ pending ── flush ─▶ queue ──┐
//!                                          Waker (Event::Job) ────┤
//! main thread:    Picker::poll ◀── Job::take ◀───────────────────────┘
//!                 drop(Job) / Job::cancel ─▶ flag + kill + reap child
//! ```
//!
//! Each job has its own queue, so the items of a cancelled job never mix
//! with the items of the next one. The worker calls its `Waker` only when
//! the queue changes from empty to not empty, and when it ends. The app
//! makes a waker that sends `Event::Job`; this module imports nothing
//! from the project. The
//! main thread never joins the worker: `cancel` sets the flag, kills the
//! child process and reaps it, then returns.

use std::cell::{Cell, RefCell};
use std::io::{self, BufRead, BufReader, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// The worker moves its pending items to the queue at this count.
const BATCH: usize = 1000;

/// The worker moves its pending items to the queue after this time.
const FLUSH_EVERY: Duration = Duration::from_millis(30);

/// Wakes the main thread when a job has new items or has ended.
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    /// A waker that calls `wake`.
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(wake))
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

/// The state that the job and its worker share.
#[derive(Debug)]
struct Shared<T> {
    cancelled: AtomicBool,
    done: AtomicBool,
    queue: Mutex<Vec<T>>,
    child: Mutex<Option<Child>>,
    /// The pid of the child process, or 0.
    pid: AtomicU32,
}

impl<T> Shared<T> {
    fn new(items: Vec<T>, done: bool) -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            done: AtomicBool::new(done),
            queue: Mutex::new(items),
            child: Mutex::new(None),
            pid: AtomicU32::new(0),
        }
    }

    fn queue(&self) -> MutexGuard<'_, Vec<T>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn child(&self) -> MutexGuard<'_, Option<Child>> {
        self.child.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep `child`, so that `cancel` can kill it. If the job is already
    /// cancelled, kill it now.
    fn attach(&self, child: Child) {
        self.pid.store(child.id(), Ordering::SeqCst);
        *self.child() = Some(child);
        if self.cancelled.load(Ordering::SeqCst) {
            self.reap();
        }
    }

    /// Kill the child process, if any, and wait for it, so that no zombie
    /// stays. A child that has already exited is only waited for.
    fn reap(&self) {
        if let Some(mut child) = self.child().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Wait for the child to exit, and return its status. Return `None`
    /// if a cancel killed it. The lock is free while this sleeps, so that
    /// `cancel` can kill the child.
    fn wait_status(&self) -> Option<ExitStatus> {
        loop {
            {
                let mut child = self.child();
                match child.as_mut()?.try_wait() {
                    Ok(Some(status)) => {
                        child.take();
                        return Some(status);
                    }
                    Ok(None) => {}
                    Err(_) => {
                        child.take();
                        return None;
                    }
                }
            }
            if self.cancelled.load(Ordering::SeqCst) {
                return None;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.reap();
    }
}

/// The main-thread side of a background job. Dropping it cancels the job.
#[derive(Debug)]
pub struct Job<T> {
    shared: Arc<Shared<T>>,
}

impl<T> Job<T> {
    /// A job that has ended already, with `items`. For a source that has
    /// its items at once, and for tests.
    pub fn finished(items: Vec<T>) -> Self {
        Self {
            shared: Arc::new(Shared::new(items, true)),
        }
    }

    /// Take the items that arrived since the last call.
    pub fn take(&self) -> Vec<T> {
        std::mem::take(&mut *self.shared.queue())
    }

    /// True when the worker has ended. Read this before `take`: then the
    /// last `take` gets all items.
    pub fn is_done(&self) -> bool {
        self.shared.done.load(Ordering::SeqCst)
    }

    /// Stop the job: set the cancel flag, kill and reap the child process.
    /// The worker sees the flag at its next item and ends.
    pub fn cancel(&self) {
        self.shared.cancel();
    }

    /// The pid of the child process that the worker started, if any.
    pub fn pid(&self) -> Option<u32> {
        Some(self.shared.pid.load(Ordering::SeqCst)).filter(|&p| p != 0)
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.shared.cancel();
    }
}

/// The worker side of a job: it collects items and sends them in batches.
/// Dropping it moves the last items to the queue and marks the job done.
#[derive(Debug)]
pub struct Sink<T> {
    shared: Arc<Shared<T>>,
    wake: Option<Waker>,
    limit: usize,
    count: Cell<usize>,
    pending: RefCell<Vec<T>>,
    last_flush: Cell<Instant>,
}

impl<T> Sink<T> {
    fn new(shared: Arc<Shared<T>>, wake: Option<Waker>, limit: usize) -> Self {
        Self {
            shared,
            wake,
            limit,
            count: Cell::new(0),
            pending: RefCell::new(Vec::new()),
            last_flush: Cell::new(Instant::now()),
        }
    }

    /// Add one item. Return false when the worker must stop: the job is
    /// cancelled, or it has `limit` items (the item that reaches the limit
    /// is kept).
    pub fn add(&self, item: T) -> bool {
        if self.is_cancelled() || self.count.get() >= self.limit {
            return false;
        }
        let len = {
            let mut pending = self.pending.borrow_mut();
            pending.push(item);
            pending.len()
        };
        self.count.set(self.count.get() + 1);
        if len >= BATCH || self.last_flush.get().elapsed() >= FLUSH_EVERY {
            self.flush();
        }
        self.count.get() < self.limit
    }

    /// Move the pending items to the queue, and wake the main thread if
    /// the queue was empty.
    pub fn flush(&self) {
        self.last_flush.set(Instant::now());
        let batch = std::mem::take(&mut *self.pending.borrow_mut());
        if batch.is_empty() {
            return;
        }
        let was_empty = {
            let mut queue = self.shared.queue();
            let was_empty = queue.is_empty();
            queue.extend(batch);
            was_empty
        };
        if was_empty {
            self.wake();
        }
    }

    /// How many items the worker has added.
    pub fn count(&self) -> usize {
        self.count.get()
    }

    /// True after `Job::cancel`, or after the `Job` was dropped.
    pub fn is_cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::SeqCst)
    }

    /// Run `cmd` and give each line of its stdout to `each`, until the end
    /// of the output, a cancel, or `each` returns false. The child is
    /// registered with the job, so a cancel kills it. At the end the child
    /// is killed if it still runs, and reaped.
    ///
    /// # Errors
    ///
    /// Fails if the command does not start, for example when it is not
    /// on `PATH`.
    pub fn lines(&self, cmd: &mut Command, mut each: impl FnMut(&str) -> bool) -> io::Result<()> {
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout = child.stdout.take();
        self.shared.attach(child);
        let Some(stdout) = stdout else {
            self.shared.reap();
            return Ok(());
        };
        self.pump(stdout, &mut each);
        self.shared.reap();
        Ok(())
    }

    /// Run `cmd` with its stdout and stderr on one pipe, so that the
    /// lines come in the order that the command wrote them. Give each
    /// line to `each`, as `lines` does. Return the exit status, or `None`
    /// if the job was cancelled or `each` stopped the reading: then the
    /// child is killed, because nobody reads its output any more.
    ///
    /// # Errors
    ///
    /// Fails if the pipe cannot be made or the command does not start.
    pub fn merged_lines(
        &self,
        mut cmd: Command,
        mut each: impl FnMut(&str) -> bool,
    ) -> io::Result<Option<ExitStatus>> {
        let (reader, writer) = io::pipe()?;
        let child = cmd
            .stdin(Stdio::null())
            .stdout(writer.try_clone()?)
            .stderr(writer)
            .spawn()?;
        // `cmd` holds the write end of the pipe. Without this drop the
        // reader never sees the end of the output.
        drop(cmd);
        self.shared.attach(child);
        if !self.pump(reader, &mut each) {
            self.shared.reap();
            return Ok(None);
        }
        Ok(self.shared.wait_status())
    }

    /// Give each line of `source` to `each`. Return false if the job was
    /// cancelled or `each` returned false before the end of the output.
    fn pump(&self, source: impl Read, each: &mut impl FnMut(&str) -> bool) -> bool {
        let mut reader = BufReader::new(source);
        let mut buf = Vec::new();
        while !self.is_cancelled() {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => return true,
                Ok(_) => {}
            }
            let line = String::from_utf8_lossy(&buf);
            if !each(line.trim_end_matches(['\n', '\r'])) {
                return false;
            }
            // Nothing more is ready: show what there is now.
            if reader.buffer().is_empty() {
                self.flush();
            }
        }
        false
    }

    fn wake(&self) {
        if let Some(wake) = &self.wake {
            (wake.0)();
        }
    }
}

impl<T> Drop for Sink<T> {
    fn drop(&mut self) {
        self.flush();
        self.shared.done.store(true, Ordering::SeqCst);
        self.wake();
    }
}

/// Start `work` on a new thread. It gets a `Sink` that keeps at most
/// `limit` items. `wake` runs when items arrive and when the work ends.
pub fn spawn<T: Send + 'static>(
    wake: Option<Waker>,
    limit: usize,
    work: impl FnOnce(&Sink<T>) + Send + 'static,
) -> Job<T> {
    let shared = Arc::new(Shared::new(Vec::new(), false));
    let worker = Arc::clone(&shared);
    thread::spawn(move || {
        let sink = Sink::new(worker, wake, limit);
        work(&sink);
    });
    Job { shared }
}

/// Run `work` on this thread and return its items, at most `limit`. For
/// a source that must have all items before the picker opens.
pub fn collect<T>(limit: usize, work: impl FnOnce(&Sink<T>)) -> Vec<T> {
    let shared = Arc::new(Shared::new(Vec::new(), false));
    {
        let sink = Sink::new(Arc::clone(&shared), None, limit);
        work(&sink);
    }
    std::mem::take(&mut *shared.queue())
}
