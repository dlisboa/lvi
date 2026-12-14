//! The startup log: `vibi --startuptime FILE`.
//!
//! Code calls [`mark`] after each step of the startup. While the log is
//! off, `mark` does almost nothing. While it is on, each mark stores the
//! time since [`start`] and the time since the previous mark. [`write`]
//! saves the marks to the file. The app writes the file after the first
//! frame, and again at exit, so the second file also has the later steps
//! (for example the language server).

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

/// One step of the startup.
struct Mark {
    /// Microseconds since `start`.
    at: u128,
    /// What happened.
    what: String,
}

/// The state of the log.
struct Log {
    began: Instant,
    path: PathBuf,
    marks: Vec<Mark>,
    /// Microseconds at the `ready` mark.
    ready: Option<u128>,
}

static LOG: Mutex<Option<Log>> = Mutex::new(None);

fn with_log<T>(f: impl FnOnce(&mut Log) -> T) -> Option<T> {
    LOG.lock().ok()?.as_mut().map(f)
}

/// Turn the log on. It will be written to `path`. Call this first in
/// `main`; times count from this call.
pub fn start(path: PathBuf) {
    if let Ok(mut log) = LOG.lock() {
        *log = Some(Log {
            began: Instant::now(),
            path,
            marks: vec![Mark {
                at: 0,
                what: "vibi starts".to_string(),
            }],
            ready: None,
        });
    }
}

/// True if the log is on. Use it to skip the work of building a label.
pub fn is_on() -> bool {
    with_log(|_| ()).is_some()
}

/// Record that `what` is done now. Does nothing if the log is off.
pub fn mark(what: &str) {
    with_log(|log| {
        let at = log.began.elapsed().as_micros();
        log.marks.push(Mark {
            at,
            what: what.to_string(),
        });
    });
}

/// Record that vibi is loaded: the first frame is on the screen, with the
/// file and its syntax colors, and vibi takes keys. The header of the log
/// shows this time. Only the first call counts.
pub fn ready(what: &str) {
    with_log(|log| {
        let at = log.began.elapsed().as_micros();
        log.ready.get_or_insert(at);
        log.marks.push(Mark {
            at,
            what: what.to_string(),
        });
    });
}

/// The text of the log: one line for each mark.
fn render(log: &Log) -> String {
    let mut out = String::from("# vibi startup log\n# times are in milliseconds\n");
    match log.ready {
        Some(at) => {
            let _ = writeln!(
                out,
                "# loaded: {:.3} ms (first frame drawn with the file and its syntax colors, ready for keys)",
                ms(at)
            );
        }
        None => out.push_str("# loaded: not yet\n"),
    }
    out.push_str("#    time    +delta  event\n");
    let mut previous = 0;
    for m in &log.marks {
        let delta = m.at - previous;
        previous = m.at;
        let _ = writeln!(out, "{:>9.3} {:>9.3}  {}", ms(m.at), ms(delta), m.what);
    }
    out
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a startup time in microseconds fits an f64"
)]
fn ms(micros: u128) -> f64 {
    micros as f64 / 1000.0
}

/// Write the log to its file. Do nothing if the log is off. A write error
/// goes to stderr; the editor must not stop because of it.
pub fn write() {
    let Some((path, text)) = with_log(|log| (log.path.clone(), render(log))) else {
        return;
    };
    if let Err(e) = std::fs::write(&path, text) {
        eprintln!("vibi: cannot write {}: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_lists_each_mark_with_time_and_delta() {
        let log = Log {
            began: Instant::now(),
            path: PathBuf::new(),
            ready: Some(4000),
            marks: vec![
                Mark {
                    at: 0,
                    what: "vibi starts".into(),
                },
                Mark {
                    at: 1500,
                    what: "config".into(),
                },
                Mark {
                    at: 4000,
                    what: "first frame".into(),
                },
            ],
        };
        let text = render(&log);
        assert!(text.contains("# loaded: 4.000 ms"), "{text}");
        assert!(text.contains("    1.500     1.500  config"), "{text}");
        assert!(text.contains("    4.000     2.500  first frame"), "{text}");
    }
}
