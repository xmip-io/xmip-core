//! A lock taken where another thread panicked holding it, and one that is
//! not.
//!
//! A `std` lock a thread panicked under is poisoned, and taking it returns
//! an error holding the guard; poisoning is advisory (std, `Mutex`). Where
//! every writer keeps the value whole between its statements, the value is
//! still sound after such a panic, and [`Locked`] takes the guard as it is,
//! in one place, rather than each lock site recovering it; the value's own
//! documentation says that its writers keep it whole. Where a writer
//! changes the value over several statements that belong together, a panic
//! between them leaves it torn, and [`Whole`] refuses it: the work that
//! finds it ends with [`Torn`] (rust-style.md section 7c).

use core::fmt;
use core::time::Duration;
use std::sync::{
    Condvar, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard,
};

/// A `Mutex` taken whether or not it is poisoned.
pub trait Locked<T: ?Sized> {
    /// The guard, waiting for the lock.
    fn locked(&self) -> MutexGuard<'_, T>;
}

impl<T: ?Sized> Locked<T> for Mutex<T> {
    fn locked(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A `Condvar` waited on whether or not the lock it pairs with is poisoned,
/// on [`Locked`]'s terms: the value the lock guards stays whole.
pub trait Waited {
    /// Let go of the lock until notified, and hold it again. A wake may come
    /// with nothing notified.
    fn waited<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T>;

    /// Let go of the lock until notified or `left` has passed, and hold it
    /// again: the guard, and whether `left` passed.
    fn waited_for<'a, T>(
        &self,
        guard: MutexGuard<'a, T>,
        left: Duration,
    ) -> (MutexGuard<'a, T>, bool);
}

impl Waited for Condvar {
    fn waited<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
        self.wait(guard).unwrap_or_else(PoisonError::into_inner)
    }

    fn waited_for<'a, T>(
        &self,
        guard: MutexGuard<'a, T>,
        left: Duration,
    ) -> (MutexGuard<'a, T>, bool) {
        let (guard, timed) = self
            .wait_timeout(guard, left)
            .unwrap_or_else(PoisonError::into_inner);
        (guard, timed.timed_out())
    }
}

/// A `Mutex` whose value a panicking writer can leave torn, taken only
/// while no thread has panicked holding it.
pub trait Whole<T: ?Sized> {
    /// The guard, waiting for the lock.
    ///
    /// # Errors
    ///
    /// [`Torn`] when a thread panicked holding the lock, so the value may be
    /// half-written.
    fn whole(&self) -> Result<MutexGuard<'_, T>, Torn>;
}

impl<T: ?Sized> Whole<T> for Mutex<T> {
    #[expect(
        clippy::map_err_ignore,
        reason = "the poison error holds the guard to a torn value, which is let go"
    )]
    fn whole(&self) -> Result<MutexGuard<'_, T>, Torn> {
        self.lock().map_err(|_| Torn)
    }
}

/// A thread panicked holding the lock, and the value it guards may be
/// half-written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Torn;

impl fmt::Display for Torn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a thread panicked holding the lock, and its value may be half-written")
    }
}

impl core::error::Error for Torn {}

/// An `RwLock` read or written whether or not it is poisoned.
pub trait ReadWriteLocked<T: ?Sized> {
    /// A read guard, waiting for any writer.
    fn read_locked(&self) -> RwLockReadGuard<'_, T>;

    /// The write guard, waiting for every reader and writer.
    fn write_locked(&self) -> RwLockWriteGuard<'_, T>;
}

impl<T: ?Sized> ReadWriteLocked<T> for RwLock<T> {
    fn read_locked(&self) -> RwLockReadGuard<'_, T> {
        self.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write_locked(&self) -> RwLockWriteGuard<'_, T> {
        self.write().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn a_lock_a_thread_panicked_under_is_still_taken_with_its_value() {
        let mutex = Arc::new(Mutex::new(1));
        let rw = Arc::new(RwLock::new(2));
        let (m, r) = (Arc::clone(&mutex), Arc::clone(&rw));
        let panicked = thread::spawn(move || {
            let _m = m.lock();
            let _r = r.write();
            panic!("held");
        })
        .join();
        assert!(panicked.is_err() && mutex.is_poisoned() && rw.is_poisoned());
        assert_eq!(*mutex.locked(), 1);
        assert_eq!(*rw.read_locked(), 2);
        *rw.write_locked() = 3;
        assert_eq!(*rw.read_locked(), 3);
    }

    #[test]
    fn a_whole_lock_is_refused_once_a_thread_panicked_under_it() {
        let mutex = Arc::new(Mutex::new(1));
        assert_eq!(mutex.whole().map(|value| *value), Ok(1));
        let held = Arc::clone(&mutex);
        let panicked = thread::spawn(move || {
            let _held = held.lock();
            panic!("held");
        })
        .join();
        assert!(panicked.is_err());
        assert_eq!(mutex.whole().map(|value| *value), Err(Torn));
    }

    #[test]
    fn a_wait_on_a_lock_a_thread_panicked_under_holds_it_again_with_its_value() {
        let mutex = Arc::new(Mutex::new(1));
        let held = Arc::clone(&mutex);
        let panicked = thread::spawn(move || {
            let _held = held.lock();
            panic!("held");
        })
        .join();
        assert!(panicked.is_err() && mutex.is_poisoned());
        let (guard, passed) = Condvar::new().waited_for(mutex.locked(), Duration::from_millis(1));
        assert!(passed, "nothing notified it");
        assert_eq!(*guard, 1);
    }
}
