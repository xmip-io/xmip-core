//! A thread's end, told as it comes: whoever stops a thread waits for it
//! until a deadline and is woken the moment it ends, never by polling. Until
//! 2026-12-09 the operate plane waited for its threads in four places, each
//! asking every 200 µs whether the thread had finished (the course's
//! finding 9).
//!
//! A thread started by [`Ends::spawn`] holds the guard [`Ending::telling`]
//! from its start; dropped as the thread returns or unwinds, it tells. The
//! stopper joins it with [`Ends::joined_by`], or waits with
//! [`Ending::ended_by_asking`] where the thread must be asked again while
//! it is waited for: a read on a pipe has no timeout to look between, and
//! is cancelled each time in case it began after the cancel before.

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

    /// Whether the thread ended by `until`: `ask` run first, and again after
    /// each `every` it has not, for a thread whose wait a stop must cancel
    /// more than once; woken the moment it ends. Where `ask` answers false
    /// the wait ends there, and says the thread has not ended.
    pub fn ended_by_asking(
        &self,
        until: Instant,
        every: Duration,
        mut ask: impl FnMut() -> bool,
    ) -> bool {
        loop {
            if !ask() {
                return self.ended();
            }
            let turn = Instant::now()
                .checked_add(every)
                .map_or(until, |next| next.min(until));
            if self.ended_by(turn) {
                return true;
            }
            if Instant::now() >= until {
                return false;
            }
        }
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
    fn a_thread_still_running_at_its_deadline_is_left_running() {
        let ending = Ending::new();
        let telling = ending.telling();
        assert!(!ending.ended_by(Instant::now() + Duration::from_millis(5)));
        let mut asked = 0;
        let until = Instant::now() + Duration::from_millis(20);
        let every = Duration::from_millis(1);
        assert!(!ending.ended_by_asking(until, every, || {
            asked += 1;
            true
        }));
        assert!(asked > 1, "asked again while it ran: {asked}");
        assert!(!ending.ended_by_asking(Instant::now() + LONG, every, || false));
        drop(telling);
        assert!(ending.ended_by_asking(Instant::now(), LONG, || true));
    }

    #[test]
    fn a_wait_for_an_end_wakes_as_it_comes_not_at_the_next_turn() {
        let ending = Ending::new();
        let telling = ending.telling();
        let ends = thread::spawn(move || {
            thread::sleep(Duration::from_millis(10));
            drop(telling);
        });
        let began = Instant::now();
        assert!(ending.ended_by_asking(began + LONG, LONG, || true));
        assert!(began.elapsed() < LONG / 2, "{:?}", began.elapsed());
        ends.join().expect("it should end");
    }
}
