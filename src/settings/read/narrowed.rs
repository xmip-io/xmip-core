//! An integer setting in the type a technology holds it in: a CAN identifier
//! in a `u32`, a data identifier in a `u16`, a byte in a `u8`. A value beyond
//! that type is refused, naming the technology and the setting, never cut to
//! fit or replaced by a default.

use alloc::format;
use alloc::vec::Vec;
use core::any::type_name;

use super::{Held, Read};
use crate::settings::{Refusal, Refused};

impl Read {
    /// An integer setting, where it has a value, as a `T`.
    ///
    /// # Errors
    /// The setting refused when its value is beyond what a `T` holds: the
    /// declaration lets through more than the technology reads.
    #[expect(
        clippy::map_err_ignore,
        reason = "the number and the type it overflows say the refusal; the conversion's own \
                  error says neither"
    )]
    pub fn optional_narrowed<T: TryFrom<i64>>(&self, name: &str) -> Result<Option<T>, Refused> {
        let Some(&(setting, Held::Integer(number))) =
            self.values.iter().find(|(held, _)| *held == name)
        else {
            return Ok(None);
        };
        T::try_from(number).map(Some).map_err(|_| {
            Refused(Vec::from([Refusal::Kind {
                technology: self.technology,
                setting,
                expected: "integer",
                reason: format!("{number} is beyond what a {} holds", type_name::<T>()),
            }]))
        })
    }

    /// An integer setting that is required or has a default, as a `T`.
    ///
    /// # Errors
    /// As [`Read::optional_narrowed`].
    ///
    /// # Panics
    /// As [`Read::text`].
    pub fn narrowed<T: TryFrom<i64>>(&self, name: &str) -> Result<T, Refused> {
        self.optional_narrowed(name)?
            .ok_or_else(|| self.absent(name))
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use crate::settings::{Applies, Fixed, Given, Kind, Presence, Setting, Settings};

    const WIDE: &Settings = &Settings {
        technology: "xmip-core-transport-example",
        settings: &[
            Setting {
                name: "did",
                kind: Kind::Integer {
                    minimum: 0,
                    maximum: 70_000,
                },
                presence: Presence::Default(Fixed::Integer(0xF190)),
                meaning: "The data identifier.",
                applies: Applies::Both,
            },
            Setting {
                name: "node",
                kind: Kind::Integer {
                    minimum: 1,
                    maximum: 127,
                },
                presence: Presence::Optional,
                meaning: "The node.",
                applies: Applies::Both,
            },
        ],
    };

    #[test]
    fn an_integer_is_read_as_the_type_the_technology_holds_it_in() {
        let read = WIDE.read(Applies::Both, &[]).expect("read");
        assert_eq!(read.narrowed::<u16>("did"), Ok(0xF190));
        assert_eq!(read.optional_narrowed::<u8>("node"), Ok(None));

        let node = [("node".to_string(), Given::Integer(5))];
        let read = WIDE.read(Applies::Both, &node).expect("read");
        assert_eq!(read.optional_narrowed::<u8>("node"), Ok(Some(5)));
    }

    #[test]
    fn a_value_beyond_the_type_is_refused_naming_the_technology_and_the_setting() {
        let did = [("did".to_string(), Given::Integer(70_000))];
        let read = WIDE.read(Applies::Both, &did).expect("read");
        let refused = read.narrowed::<u16>("did").expect_err("beyond a u16");
        assert_eq!(refused.0[0].setting(), "did");
        assert_eq!(
            refused.to_string(),
            "xmip-core-transport-example reads \"did\" as integer, and 70000 is \
             beyond what a u16 holds"
        );
    }
}
