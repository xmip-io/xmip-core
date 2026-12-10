//! A failure the work goes on past, told and counted rather than dropped
//! unread: an audit record neither the sink nor the operating system's log
//! kept, a claim Xmip Storage did not take back, a thread that panicked
//! before it was joined, a piece of work that panicked on a thread that
//! goes on (rust-style.md section 7c).
//!
//! Each is told on standard error, which a service's manager keeps, as
//! `FAILED: <what>: <why>`, and counted, so a test or a stop record can say
//! how many there were. A panic's payload is read here too, the estate's one
//! reading of one.

use alloc::string::{String, ToString};
use core::any::Any;
use core::fmt::Display;
use core::sync::atomic::{AtomicU64, Ordering};
use std::eprintln;
use std::panic::{self, UnwindSafe};
use std::thread::JoinHandle;

static TOLD: AtomicU64 = AtomicU64::new(0);

/// `result`'s value, or `None` with its failure told as `what` and
/// counted.
pub fn told<T, E: Display>(result: Result<T, E>, what: &str) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(why) => {
            tell(what, &why);
            None
        }
    }
}

/// `thread` joined: its answer, or `None` with what its panic said told as
/// `what` and counted.
#[must_use]
pub fn joined<T>(thread: JoinHandle<T>, what: &str) -> Option<T> {
    match thread.join() {
        Ok(value) => Some(value),
        Err(thrown) => {
            tell(what, &said(thrown.as_ref()));
            None
        }
    }
}

/// `work` run, a panic in it caught: its answer, or `None` with what the
/// panic said told as `what` and counted. For a thread that outlives the
/// work it runs, as a pool's do; the caller says the work is unwind safe,
/// with `AssertUnwindSafe` where what it shares is its own to set right.
pub fn caught<T>(work: impl FnOnce() -> T + UnwindSafe, what: &str) -> Option<T> {
    match panic::catch_unwind(work) {
        Ok(value) => Some(value),
        Err(thrown) => {
            tell(what, &said(thrown.as_ref()));
            None
        }
    }
}

/// What a caught panic said: its message where it was text, and that it
/// said nothing readable otherwise.
#[must_use]
pub fn said(thrown: &(dyn Any + Send)) -> String {
    thrown
        .downcast_ref::<&str>()
        .map(|said| (*said).to_string())
        .or_else(|| thrown.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "it said nothing readable".to_string())
}

/// How many failures this process has told.
#[must_use]
pub fn count() -> u64 {
    TOLD.load(Ordering::Relaxed)
}

#[expect(
    clippy::print_stderr,
    reason = "the estate's one telling of a failure the work goes on past, on the \
              standard error a service's manager keeps"
)]
fn tell(what: &str, why: &dyn Display) {
    TOLD.fetch_add(1, Ordering::Relaxed);
    eprintln!("FAILED: {what}: {why}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn a_failure_is_told_and_counted_and_a_value_passed_on() {
        let before = count();
        assert_eq!(told(Ok::<_, String>(7), "a value"), Some(7));
        assert_eq!(told(Err::<u8, _>("refused"), "a refusal"), None);
        assert!(count() > before);
    }

    #[test]
    fn a_thread_that_panicked_is_told_and_one_that_answered_passes_its_answer() {
        assert_eq!(joined(thread::spawn(|| 3), "a thread"), Some(3));
        let before = count();
        let panicked = thread::spawn(|| -> u8 { panic!("a defect") });
        assert_eq!(joined(panicked, "a thread that panics"), None);
        assert!(count() > before);
    }

    #[test]
    fn work_that_panicked_is_told_and_work_that_answered_passes_its_answer() {
        assert_eq!(caught(|| 3, "work"), Some(3));
        let before = count();
        assert_eq!(
            caught(|| -> u8 { panic!("a defect") }, "work that panics"),
            None
        );
        assert!(count() > before);
    }

    #[test]
    fn what_a_panic_said_is_its_message_or_said_to_be_none() {
        let thrown = |run: fn()| panic::catch_unwind(run).expect_err("it should panic");
        assert_eq!(
            said(thrown(|| panic!("a unit that panics")).as_ref()),
            "a unit that panics"
        );
        let number = 7;
        let formatted =
            panic::catch_unwind(|| panic!("number {number}")).expect_err("it should panic");
        assert_eq!(said(formatted.as_ref()), "number 7", "a String");
        let other = panic::catch_unwind(|| panic::panic_any(7_u8)).expect_err("it should panic");
        assert_eq!(said(other.as_ref()), "it said nothing readable");
    }
}
