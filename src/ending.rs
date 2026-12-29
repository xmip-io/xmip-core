//! A thread's end, told as it comes: whoever stops a thread waits for it
//! until a deadline and is woken the moment it ends, never by polling. Until
//! 2026-12-09 the operate plane waited for its threads in four places, each
//! asking every 200 µs whether the thread had finished (the course's
//! finding 9).
//!
//! A thread started by [`Ends::spawn`] holds the guard [`Ending::telling`]
//! from its start; dropped as the thread returns or unwinds, it tells. The
//! stopper joins it with [`Ends::joined_by`], or waits for its end alone
//! with [`Ending::ended_by`].

use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use core::mem::DropGuard;
use std::io;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::told::joined;
use crate::wake::Watched;

/// Whether a thread has ended, and the threads waiting for it to.
#[derive(Debug, Default)]
pub struct Ending(Watched<bool>);

/// The guard a thread holds while it runs, which tells its [`Ending`] as
/// it drops.
pub type Telling = DropGuard<Arc<Ending>, fn(Arc<Ending>)>;

impl Ending {
    /// A thread's end, not come yet, to be shared with the thread.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// The guard the thread holds from its start: told as the thread
    /// returns, and as it unwinds.
    #[must_use]
    pub fn telling(self: &Arc<Self>) -> Telling {
        let tell: fn(Arc<Self>) = Self::tell;
        DropGuard::new(Arc::clone(self), tell)
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "DropGuard hands its value to the function it runs, which takes it whole"
    )]
    fn tell(ending: Arc<Self>) {
        let mut ended = ending.0.lock();
        *ended = true;
        ended.notify_all();
    }

    /// Whether the thread has ended.
    #[must_use]
    pub fn ended(&self) -> bool {
        *self.0.lock()
    }

    /// Whether the thread ended by `until`, woken the moment it does. Past
    /// already, it does not wait.
    #[must_use]
    pub fn ended_by(&self, until: Instant) -> bool {
        let (ended, _) = self.0.lock().wait_until_while(until, |ended| !*ended);
        *ended
    }
}

/// A thread that tells its [`Ending`] as it ends.
#[derive(Debug)]
pub struct Ends<T> {
    thread: JoinHandle<T>,
    ending: Arc<Ending>,
}

impl<T: Send + 'static> Ends<T> {
    /// `work` on a thread `builder` starts, which tells as it ends.
    ///
    /// # Errors
    /// Where the thread cannot be started.
    pub fn spawn(
        builder: thread::Builder,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> io::Result<Self> {
        let ending = Ending::new();
        let telling = ending.telling();
        // Told as `work` returns, and as the closure's captures drop where
        // it unwinds.
        let thread = builder.spawn(move || {
            let answer = work();
            drop(telling);
            answer
        })?;
        Ok(Self { thread, ending })
    }
}

impl<T> Ends<T> {
    /// Its end, to wait for apart from a join.
    #[must_use]
    pub const fn ending(&self) -> &Arc<Ending> {
        &self.ending
    }

    /// Whether it has ended.
    #[must_use]
    pub fn ended(&self) -> bool {
        self.ending.ended()
    }

    /// Joined where it ends by `until`, woken the moment it does: its
    /// answer, or `None` where it panicked, what it said told as `what`
    /// (`crate::told`), or where it had not ended, left to end alone.
    #[expect(
        clippy::must_use_candidate,
        reason = "a stop joins for the end alone, and its answer is the caller's to read or not"
    )]
    pub fn joined_by(self, until: Instant, what: &str) -> Option<T> {
        if self.ending.ended_by(until) {
            joined(self.thread, what)
        } else {
            None
        }
    }

    /// Joined where it ends within `bound` of now, as [`Ends::joined_by`]
    /// joins it: what a `stop` answers.
    ///
    /// # Errors
    /// Where `what` had not ended by then, left to end alone, or panicked,
    /// its panic told.
    pub fn stopped_within(self, bound: Duration, what: &str) -> Result<T, String> {
        if !self.ending.ended_by(Instant::now() + bound) {
            return Err(format!("{what} had not ended within its bound"));
        }
        joined(self.thread, what).ok_or_else(|| format!("{what} panicked"))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    #[test]
    fn a_thread_that_returns_or_unwinds_tells_its_end() {
        let returns = Ends::spawn(thread::Builder::new(), || 3).expect("it should start");
        assert_eq!(
            returns.joined_by(Instant::now() + LONG, "a thread"),
            Some(3)
        );
        let unwinds = Ends::spawn(thread::Builder::new(), || -> u8 { panic!("a defect") })
            .expect("it should start");
        assert!(unwinds.ending().ended_by(Instant::now() + LONG));
        assert_eq!(
            unwinds.joined_by(Instant::now(), "a thread that panics"),
            None
        );
    }

    #[test]
    fn a_stop_answers_what_kept_it_from_its_thread_s_end() {
        let ends = Ends::spawn(thread::Builder::new(), || 3).expect("it should start");
        assert_eq!(ends.stopped_within(LONG, "a thread"), Ok(3));
        let ends = Ends::spawn(thread::Builder::new(), || -> u8 { panic!("a defect") })
            .expect("it should start");
        assert_eq!(
            ends.stopped_within(LONG, "it"),
            Err(String::from("it panicked"))
        );
        let (release, held) = std::sync::mpsc::channel::<()>();
        let ends = Ends::spawn(thread::Builder::new(), move || held.recv().is_ok())
            .expect("it should start");
        let refused = ends
            .stopped_within(Duration::ZERO, "it")
            .expect_err("it runs");
        assert_eq!(refused, "it had not ended within its bound");
        release.send(()).expect("it still runs");
    }

    #[test]
    fn a_thread_still_running_at_its_deadline_is_left_running() {
        let ending = Ending::new();
        let telling = ending.telling();
        assert!(!ending.ended_by(Instant::now() + Duration::from_millis(5)));
        drop(telling);
        assert!(ending.ended_by(Instant::now()));
    }

    #[test]
    fn a_wait_for_an_end_wakes_as_it_comes_not_at_its_deadline() {
        let ending = Ending::new();
        let telling = ending.telling();
        let ends = thread::spawn(move || {
            thread::sleep(Duration::from_millis(10));
            drop(telling);
        });
        let began = Instant::now();
        assert!(ending.ended_by(began + LONG));
        assert!(began.elapsed() < LONG / 2, "{:?}", began.elapsed());
        ends.join().expect("it should end");
    }
}
