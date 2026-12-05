//! Every target but Windows: `std::sync::Condvar`, whose timed wait is
//! already kept to the operating system's own precision.
//!
//! **A notify with none waiting asks the kernel nothing** (2026-12-05, open
//! problem 330): std's `Condvar` on Linux wakes its futex at every notify,
//! waiter or none, a system call each, and a node's raise of a revision, its
//! nudge of a resting Location and its send step's wake notify at every
//! Message. The threads waiting are counted here, each counted under the
//! caller's lock before it waits, so a notify that follows a change made
//! under that lock sees every thread that could miss the change, and wakes
//! the kernel only for them. Through a burst of 2,000 files side by side a
//! Message made 50 futex calls against 55.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

/// The threads waiting, as std keeps them, and how many there are.
#[derive(Default)]
pub(super) struct Waiters {
    ready: Condvar,
    waiting: AtomicUsize,
}

impl Waiters {
    pub(super) const fn new() -> Self {
        Self {
            ready: Condvar::new(),
            waiting: AtomicUsize::new(0),
        }
    }

    /// Wait until notified or `until`; whether `until` came. Counted as
    /// waiting from before the caller's lock is let go of until it is held
    /// again.
    pub(super) fn wait<'a, T>(
        &self,
        _mutex: &'a Mutex<T>,
        guard: MutexGuard<'a, T>,
        until: Option<Instant>,
    ) -> (MutexGuard<'a, T>, bool) {
        self.waiting.fetch_add(1, Ordering::SeqCst);
        let woken = match until {
            None => (
                self.ready
                    .wait(guard)
                    .unwrap_or_else(PoisonError::into_inner),
                false,
            ),
            Some(until) => {
                let left = until.saturating_duration_since(Instant::now());
                let (guard, _) = self
                    .ready
                    .wait_timeout(guard, left)
                    .unwrap_or_else(PoisonError::into_inner);
                (guard, Instant::now() >= until)
            }
        };
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        woken
    }

    pub(super) fn notify_one(&self) {
        if self.waiting.load(Ordering::SeqCst) != 0 {
            self.ready.notify_one();
        }
    }

    pub(super) fn notify_all(&self) {
        if self.waiting.load(Ordering::SeqCst) != 0 {
            self.ready.notify_all();
        }
    }
}
