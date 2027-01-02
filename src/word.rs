//! A short text the runtime carries for every Message: a property's name, a
//! fixed word, a value read out of what arrived.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::sync::Arc;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::ops::Deref;

/// Text that is never copied once it is made (the owner, 2026-12-29, of texts
/// written out where they are used: *for tests it is bad, for runtime it is
/// murder*).
///
/// A constant is referred to where the program holds it, and allocates
/// nothing; any other text is allocated once, and every copy of the `Word`
/// refers to that one. It reads as a `str` and compares, orders and hashes by
/// its characters, whichever of the two it is.
#[derive(Clone)]
pub struct Word(Kept);

#[derive(Clone)]
enum Kept {
    Known(&'static str),
    Given(Arc<str>),
}

impl Word {
    /// A text the program holds.
    #[must_use]
    pub const fn known(text: &'static str) -> Self {
        Self(Kept::Known(text))
    }

    /// `text`, copied once.
    #[must_use]
    pub fn given(text: &str) -> Self {
        Self(Kept::Given(Arc::from(text)))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Kept::Known(text) => text,
            Kept::Given(text) => text,
        }
    }
}

impl Default for Word {
    /// No characters, which allocates nothing.
    fn default() -> Self {
        Self::known("")
    }
}

impl Deref for Word {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Word {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

// Found in a map by its text: `Eq`, `Ord` and `Hash` below are `str`'s.
impl Borrow<str> for Word {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl From<&'static str> for Word {
    fn from(text: &'static str) -> Self {
        Self::known(text)
    }
}

impl From<String> for Word {
    fn from(text: String) -> Self {
        Self(Kept::Given(Arc::from(text)))
    }
}

impl From<Word> for String {
    fn from(word: Word) -> Self {
        word.as_str().to_owned()
    }
}

impl PartialEq for Word {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Word {}

impl PartialEq<str> for Word {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for Word {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl Ord for Word {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for Word {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Word {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

/// `names` as a refusal says what there is: `tcp, http`, or `none`.
#[must_use]
pub fn listed<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let mut listed = String::new();
    for name in names {
        if !listed.is_empty() {
            listed.push_str(", ");
        }
        listed.push_str(name);
    }
    if listed.is_empty() {
        listed.push_str("none");
    }
    listed
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;
    use alloc::format;

    #[test]
    fn what_there_is_is_said_in_one_line_and_nothing_as_none() {
        assert_eq!(listed(["tcp", "http"]), "tcp, http");
        assert_eq!(listed([]), "none");
    }

    #[test]
    fn a_known_and_a_given_word_of_the_same_text_are_one() {
        let known = Word::known("claimed");
        let given = Word::given("claimed");
        assert_eq!(known, given);
        assert_eq!(known.cmp(&given), Ordering::Equal);
        assert_eq!(known, "claimed");
        assert_eq!(format!("{given} {given:?}"), "claimed \"claimed\"");
        let map = BTreeMap::from([(given, 1)]);
        assert_eq!(map.get("claimed"), Some(&1));
        assert_eq!(map.get(&known), Some(&1));
    }

    #[test]
    fn a_copy_refers_to_the_same_text() {
        let given = Word::given("PARTYX");
        let copy = given.clone();
        assert_eq!(given.as_str().as_ptr(), copy.as_str().as_ptr());
    }
}
