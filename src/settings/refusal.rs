//! Why a Location's settings were refused, each naming the technology and
//! the setting, so a developer reads what to change without looking it up.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::Applies;

/// One setting refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The technology declares no setting of this name.
    Unknown {
        technology: &'static str,
        setting: String,
    },
    /// The technology declares it for the other side only.
    OtherSide {
        technology: &'static str,
        setting: &'static str,
        applies: Applies,
    },
    /// The value is not of the declared kind, or not within it.
    Kind {
        technology: &'static str,
        setting: &'static str,
        expected: &'static str,
        reason: String,
    },
    /// A required setting was left out.
    Missing {
        technology: &'static str,
        setting: &'static str,
    },
}

impl Refusal {
    /// The setting refused, as the Location wrote or should have written it.
    #[must_use]
    pub fn setting(&self) -> &str {
        match self {
            Self::Unknown { setting, .. } => setting,
            Self::OtherSide { setting, .. }
            | Self::Kind { setting, .. }
            | Self::Missing { setting, .. } => setting,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown {
                technology,
                setting,
            } => write!(f, "{technology} has no setting {setting:?}"),
            Self::OtherSide {
                technology,
                setting,
                applies,
            } => write!(
                f,
                "{technology} reads {setting:?} on a {} Location only",
                applies.word()
            ),
            Self::Kind {
                technology,
                setting,
                expected,
                reason,
            } => write!(
                f,
                "{technology} reads {setting:?} as {expected}, and {reason}"
            ),
            Self::Missing {
                technology,
                setting,
            } => write!(f, "{technology} requires {setting:?}, and it is missing"),
        }
    }
}

/// Every refusal one reading found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub Vec<Refusal>);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, refusal) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{refusal}")?;
        }
        Ok(())
    }
}

impl core::error::Error for Refused {}

/// Why one value is not of its setting's kind, or not within it: what a
/// [`Refusal::Kind`] says after the kind it expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unheld {
    /// Another kind was given, by the word for it.
    Given(&'static str),
    /// Text that is blank where it may not be.
    Empty,
    /// A word that is none of the choices.
    NoChoice {
        text: String,
        choices: &'static [&'static str],
    },
    /// A duration's text, refused as [`super::duration`] says.
    Duration(String),
    /// A number outside its range.
    Outside {
        number: i64,
        minimum: i64,
        maximum: i64,
    },
    /// A table's entry that is blank.
    BlankEntry(String),
    /// A table's entry that is not text.
    EntryNotText(String),
}

impl fmt::Display for Unheld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Given(word) => write!(f, "a {word} was given"),
            Self::Empty => f.write_str("it is empty"),
            Self::NoChoice { text, choices } => {
                write!(f, "{text:?} is not one of ")?;
                for (index, choice) in choices.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str(choice)?;
                }
                Ok(())
            }
            Self::Duration(refused) => f.write_str(refused),
            Self::Outside {
                number,
                minimum,
                maximum,
            } => write!(f, "{number} is not from {minimum} to {maximum}"),
            Self::BlankEntry(key) => write!(f, "{key:?} is empty"),
            Self::EntryNotText(key) => write!(f, "{key:?} is not text"),
        }
    }
}

impl core::error::Error for Unheld {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;

    #[test]
    fn every_refusal_names_the_technology_and_the_setting() {
        let refused = Refused(Vec::from([
            Refusal::Missing {
                technology: "xmip-core-transport-kafka",
                setting: "topic",
            },
            Refusal::OtherSide {
                technology: "xmip-core-transport-kafka",
                setting: "group",
                applies: Applies::Receive,
            },
        ]));
        assert_eq!(
            format!("{refused}"),
            "xmip-core-transport-kafka requires \"topic\", and it is missing; \
             xmip-core-transport-kafka reads \"group\" on a receive Location only"
        );
        assert_eq!(refused.0[1].setting(), "group");
    }
}
