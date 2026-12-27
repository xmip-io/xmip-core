//! So much per span of time, and no more: the one arithmetic of a limit on a
//! flow, whatever it counts — attempts, Messages, bytes (open problem 698).
//!
//! **A limit shapes a flow and refuses nothing.** What passes is counted as
//! it passes ([`Rate::take`]), so a Stream of any length is counted without
//! being held, and what went past the limit is a debt: the time until the
//! flow is back within it, which the caller lets pass before it takes more.
//! What was not used is kept up to the burst, so a flow that rested may go
//! at once.
//!
//! It counts on the monotonic reading its caller hands it
//! (`crate::clock::Clock::monotonic_nanos`), and exactly: a moment is kept
//! in nanoseconds times the amount, so no rounding adds up however small
//! each count is.

use core::time::Duration;

use crate::clock::{between, nanos};

/// A limit of so much per span, and how far the flow has used it.
#[derive(Clone, Debug)]
pub struct Rate {
    /// How much passes in one `per`, at least one.
    amount: i128,
    /// The span, in nanoseconds.
    per: i128,
    /// How much an unused limit keeps, at least one.
    burst: i128,
    /// The moment all that passed is paid for, in nanoseconds times
    /// `amount`: after now, the flow is in debt.
    paid: i128,
}

impl Rate {
    /// `amount` each `per`, up to `burst` at once, unused at the monotonic
    /// reading `now`. An amount or a burst of zero is taken as one; a span
    /// of zero never waits.
    #[must_use]
    pub fn new(amount: u64, per: Duration, burst: u64, now: i128) -> Self {
        let mut rate = Self {
            amount: i128::from(amount.max(1)),
            per: nanos(per),
            burst: i128::from(burst.max(1)),
            paid: 0,
        };
        rate.paid = rate.rested(now);
        rate
    }

    /// `amount` each second, one second's worth at once.
    #[must_use]
    pub fn a_second(amount: u64, now: i128) -> Self {
        Self::new(amount, Duration::from_secs(1), amount, now)
    }

    /// Count `taken` as passed at `now`, and say how long until the flow is
    /// within its limit again: none where it still is.
    pub fn take(&mut self, taken: u64, now: i128) -> Duration {
        let cost = i128::from(taken).saturating_mul(self.per);
        self.paid = self.paid.max(self.rested(now)).saturating_add(cost);
        self.owed(now)
    }

    /// How long from `now` until all that passed is within the limit.
    #[must_use]
    pub fn owed(&self, now: i128) -> Duration {
        let debt = self.paid.saturating_sub(self.scaled(now)).max(0);
        // Rounded up: a wait a part of a nanosecond short would end in debt.
        let whole = debt / self.amount + i128::from(debt % self.amount != 0);
        between(0, whole)
    }

    /// How much may pass at `now` with no wait, at most the burst.
    #[must_use]
    pub fn available(&self, now: i128) -> u64 {
        let left = self.scaled(now).saturating_sub(self.paid).max(0);
        let left = left.checked_div(self.per).unwrap_or(self.burst);
        u64::try_from(left.min(self.burst)).unwrap_or(u64::MAX)
    }

    /// `now` in the unit `paid` is kept in.
    fn scaled(&self, now: i128) -> i128 {
        now.saturating_mul(self.amount)
    }

    /// Where `paid` stands at `now` for a flow that rested long enough.
    fn rested(&self, now: i128) -> i128 {
        let kept = self.burst.saturating_mul(self.per);
        self.scaled(now).saturating_sub(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: i128 = crate::clock::NANOS_A_SECOND;

    #[test]
    fn a_seconds_worth_goes_at_once_and_what_is_past_it_is_owed() {
        let mut rate = Rate::a_second(1_000, 0);
        assert_eq!(rate.available(0), 1_000);
        assert_eq!(rate.take(1_000, 0), Duration::ZERO);
        assert_eq!(rate.take(1, 0), Duration::from_millis(1));
        assert_eq!(rate.take(499, 0), Duration::from_millis(500));
        assert_eq!(rate.owed(SECOND / 4), Duration::from_millis(250));
        assert_eq!(rate.owed(SECOND / 2), Duration::ZERO);
        assert_eq!(rate.available(SECOND), 500);
        assert_eq!(rate.available(SECOND * 9), 1_000, "held at the burst");
    }

    #[test]
    fn small_counts_add_up_to_exactly_the_limit() {
        let mut rate = Rate::new(3, Duration::from_secs(1), 1, 0);
        for _ in 0..3_001 {
            rate.take(1, 0);
        }
        assert_eq!(rate.owed(0), Duration::from_secs(1_000));
    }

    #[test]
    fn a_wait_waited_out_leaves_no_debt() {
        let mut rate = Rate::new(3, Duration::from_secs(1), 1, 0);
        rate.take(1, 0);
        let owed = rate.take(1, 0);
        assert_eq!(owed, Duration::from_nanos(333_333_334));
        assert_eq!(rate.owed(nanos(owed)), Duration::ZERO);
    }

    #[test]
    fn one_count_of_any_size_passes_and_is_paid_for_after() {
        let mut rate = Rate::a_second(100, 0);
        assert_eq!(rate.take(1_000, 0), Duration::from_secs(9));
        assert!(!rate.take(u64::MAX, i128::from(u64::MAX)).is_zero());
    }

    #[test]
    fn a_span_of_zero_never_waits_and_nothing_is_divided_by_zero() {
        let mut rate = Rate::new(0, Duration::ZERO, 0, 7);
        assert_eq!(rate.take(5, 7), Duration::ZERO);
        assert_eq!(rate.available(7), 1);
    }
}
