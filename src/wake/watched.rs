//! A value under a lock and the threads waiting for it to change, held as
//! one, so a wait lets go of this value's lock and no other.
//!
//! [`Wake`]'s own waits take a lock and a guard apart, because std gives a
//! guard no way to name its lock, and a guard from another lock let go of
//! that one and came back with this one's: wrong, never unsound, and
//! nothing the compiler saw (API Guidelines C-NEWTYPE; rust-style.md
//! section 7b). Here the guard, [`Held`], is taken from its [`Watched`] and
//! keeps it, so the misuse cannot be written.

use core::fmt;
use core::ops::{Deref, DerefMut};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::Wake;
use crate::lock::Locked;

/// A value under a lock, and the threads waiting for it to change.
#[derive(Debug, Default)]
pub struct Watched<T> {
    value: Mutex<T>,
    wake: Wake,
}

impl<T> Watched<T> {
    /// `value`, none waiting.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            value: Mutex::new(value),
            wake: Wake::new(),
        }
    }

    /// The value, held once the lock is free; taken whether or not a
    /// thread panicked holding it, as [`Locked`] takes a lock.
    pub fn lock(&self) -> Held<'_, T> {
        Held {
            guard: self.value.locked(),
            of: self,
        }
    }

    /// Wake one thread waiting, the longest waiting first where the target
    /// keeps an order.
    pub fn notify_one(&self) {
        self.wake.notify_one();
    }

    /// Wake every thread waiting.
    pub fn notify_all(&self) {
        self.wake.notify_all();
    }
}

/// A [`Watched`] value, held under its lock; let go of when dropped.
pub struct Held<'a, T> {
    guard: MutexGuard<'a, T>,
    of: &'a Watched<T>,
}

impl<T: fmt::Debug> fmt::Debug for Held<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Held").field(&*self.guard).finish()
    }
}

impl<T> Deref for Held<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<T> DerefMut for Held<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

impl<'a, T> Held<'a, T> {
    /// Let go of the lock until notified, and take it again. A wake may
    /// come with nothing notified: wait in a loop, or use
    /// [`Held::wait_while`].
    #[must_use]
    pub fn wait(self) -> Self {
        let of = self.of;
        Self {
            guard: of.wake.wait(&of.value, self.guard),
            of,
        }
    }

    /// Wait while `condition` holds.
    #[must_use]
    pub fn wait_while(self, condition: impl FnMut(&mut T) -> bool) -> Self {
        let of = self.of;
        Self {
            guard: of.wake.wait_while(&of.value, self.guard, condition),
            of,
        }
    }

    /// Wait until notified or `until`, whichever is first; the lock taken
    /// again, and whether `until` came. Past already, it does not wait.
    #[must_use]
    pub fn wait_until(self, until: Instant) -> (Self, bool) {
        let of = self.of;
        let (guard, came) = of.wake.wait_until(&of.value, self.guard, until);
        (Self { guard, of }, came)
    }

    /// Wait until notified or for `timeout`; whether it ran out. A timeout
    /// too long to count waits until notified.
    #[must_use]
    pub fn wait_timeout(self, timeout: Duration) -> (Self, bool) {
        let of = self.of;
        let (guard, ran_out) = of.wake.wait_timeout(&of.value, self.guard, timeout);
        (Self { guard, of }, ran_out)
    }

    /// Wait while `condition` holds, for at most `timeout`; whether it ran
    /// out with `condition` still holding.
    #[must_use]
    pub fn wait_timeout_while(
        self,
        timeout: Duration,
        condition: impl FnMut(&mut T) -> bool,
    ) -> (Self, bool) {
        let of = self.of;
        let (guard, ran_out) =
            of.wake
                .wait_timeout_while(&of.value, self.guard, timeout, condition);
        (Self { guard, of }, ran_out)
    }

    /// Wait while `condition` holds, until `until` at the latest; whether
    /// it came with `condition` still holding.
    #[must_use]
    pub fn wait_until_while(
        self,
        until: Instant,
        condition: impl FnMut(&mut T) -> bool,
    ) -> (Self, bool) {
        let of = self.of;
        let (guard, came) = of
            .wake
            .wait_until_while(&of.value, self.guard, until, condition);
        (Self { guard, of }, came)
    }

    /// Wake one other thread waiting on this value.
    pub fn notify_one(&self) {
        self.of.wake.notify_one();
    }

    /// Wake every other thread waiting on this value.
    pub fn notify_all(&self) {
        self.of.wake.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    /// A wait lets go of its own value's lock: another thread takes it,
    /// changes the value and notifies, and the wait comes back with the
    /// change.
    #[test]
    fn a_wait_lets_go_of_its_own_lock_and_comes_back_with_the_change() {
        let watched = Arc::new(Watched::new(0_u32));
        let changer = {
            let watched = Arc::clone(&watched);
            thread::spawn(move || {
                let mut held = watched.lock();
                *held = 7;
                held.notify_all();
            })
        };
        let (held, ran_out) = watched
            .lock()
            .wait_timeout_while(Duration::from_secs(5), |value| *value == 0);
        assert!(!ran_out, "notified before the time ran out");
        assert_eq!(*held, 7);
        drop(held);
        changer.join().expect("the changer should not panic");
    }

    /// A due time already past does not wait.
    #[test]
    fn a_due_time_past_does_not_wait() {
        let watched = Watched::new(());
        let (_held, came) = watched.lock().wait_until(Instant::now());
        assert!(came);
    }
}
