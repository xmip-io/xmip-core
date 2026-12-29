//! How a Stream got in (ADR-0019, *Identity, Parties and the two
//! directions*). Its counterpart for a Message going out, `Departing`, was
//! deleted on 2026-12-09: no code read it.
//!
//! Separate from how an identity was established — see [`crate::established`].

use core::fmt;

/// How a Stream got into Xmip.
///
/// Three ways in, and only one of them is something turning up. A scheduled
/// pickup has no caller at all — Xmip is the client, and there is nobody on the
/// other end to present anything. Recording which of the three happened is what
/// makes the identity that follows explicable: an identity with nobody to have
/// passed it had better be inferred.
///
/// All three are arrivals. The Stream arrives at Xmip; this says how it got
/// there.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Arriving {
    /// Something connected and sent it. HTTP, SOAP, gRPC, AS2, MLLP, a queue
    /// consumer with a live producer on the other side.
    Pushed,
    /// Xmip was watching and it appeared. A folder, a queue, a table, an inbox.
    /// Nobody connected; the Stream was simply there when Xmip looked.
    Detected,
    /// A timer fired and Xmip went and fetched it. Xmip is the client, so the
    /// credential in play is Xmip's own and proves nothing about the source.
    Scheduled,
}

impl Arriving {
    /// The word it is written in, here and nowhere else.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pushed => "pushed",
            Self::Detected => "detected",
            Self::Scheduled => "scheduled",
        }
    }
}

impl fmt::Display for Arriving {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}
