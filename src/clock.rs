//! The clock that timers use (the which-key delay, the spinner, the
//! debounce of live grep).
//!
//! In the real editor the clock is the system clock. Tests use a fake
//! clock that moves only when the test says so (`Harness::tick`), so that
//! timer tests are exact and fast.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A clock: the system clock, or a fake one for tests.
#[derive(Debug, Clone, Default)]
pub enum Clock {
    /// `Instant::now()`.
    #[default]
    System,
    /// A shared time that only `advance` changes.
    Fake(Rc<Cell<Instant>>),
}

impl Clock {
    /// A fake clock that starts now.
    pub fn fake() -> Self {
        Clock::Fake(Rc::new(Cell::new(Instant::now())))
    }

    /// The current time.
    pub fn now(&self) -> Instant {
        match self {
            Clock::System => Instant::now(),
            Clock::Fake(time) => time.get(),
        }
    }

    /// Wait until `at`: a fake clock moves to `at`, a system clock
    /// sleeps until then.
    pub fn wait_until(&self, at: Instant) {
        match self {
            Clock::System => std::thread::sleep(at.saturating_duration_since(Instant::now())),
            Clock::Fake(time) => time.set(time.get().max(at)),
        }
    }

    /// Move a fake clock forward. A system clock does not change.
    pub fn advance(&self, by: Duration) {
        if let Clock::Fake(time) = self {
            time.set(time.get() + by);
        }
    }
}
