//! Bytes held once and shared: what a stream brought, from the read that
//! took them off the wire to the last that needs them.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::ops::Deref;

/// Bytes that are never copied to be shared, and never changed once they are
/// (the owner, 2026-12-30: *Reuse the incoming stream if possible*).
///
/// A `Vec` is taken over as it is, its allocation with it, and every clone
/// refers to that one. There is no way to write to them: an `Arc` of a slice
/// would share them as well, and copy them all once to begin with.
#[derive(Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::rc_buffer,
    reason = "an Arc<[u8]> would copy the bytes once, which this type is there to avoid"
)]
pub struct SharedBytes(Arc<Vec<u8>>);

impl SharedBytes {
    /// Whether `other` is the same bytes in memory, not only equal ones.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Deref for SharedBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8]> for SharedBytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl From<Vec<u8>> for SharedBytes {
    fn from(mut bytes: Vec<u8>) -> Self {
        // Room it was read into and did not fill is given back: it may be
        // held far longer than it took to read.
        bytes.shrink_to_fit();
        Self(Arc::new(bytes))
    }
}

/// The bytes to change or to give away: taken over where nothing else holds
/// them, else copied.
impl From<SharedBytes> for Vec<u8> {
    fn from(bytes: SharedBytes) -> Self {
        Arc::unwrap_or_clone(bytes.0)
    }
}

impl PartialEq<[u8]> for SharedBytes {
    fn eq(&self, other: &[u8]) -> bool {
        **self == *other
    }
}

impl PartialEq<Vec<u8>> for SharedBytes {
    fn eq(&self, other: &Vec<u8>) -> bool {
        **self == **other
    }
}

impl<const N: usize> PartialEq<[u8; N]> for SharedBytes {
    fn eq(&self, other: &[u8; N]) -> bool {
        **self == *other
    }
}

impl fmt::Debug for SharedBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_vec_is_taken_over_and_never_copied_to_be_shared() {
        let bytes = vec![1_u8, 2, 3];
        let at = bytes.as_ptr();
        let shared = SharedBytes::from(bytes);
        let clone = shared.clone();
        assert!(core::ptr::eq(at, clone.as_ptr()));
        assert!(shared.same(&clone));
        assert_eq!(shared, clone);
        drop(clone);
        assert!(core::ptr::eq(at, Vec::from(shared).as_ptr()), "given back");
    }

    #[test]
    fn what_another_still_holds_is_copied_to_be_changed() {
        let shared = SharedBytes::from(vec![1_u8]);
        let mut own = Vec::from(shared.clone());
        own.push(2);
        assert_eq!(own, [1, 2]);
        assert_eq!(shared, [1]);
        assert!(!shared.same(&SharedBytes::from(vec![1])), "equal, and two");
    }
}
