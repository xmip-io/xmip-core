//! A way of proving identity, and the three facts that follow from it.
//!
//! **None of `class`, `layer` or `assurance` is configurable.** ADR-0022
//! clause 1: an operator who could declare an API key `highAssurance` would
//! have declared away the only thing the classification is for. ADR-0019
//! clause 5 says the same of the layer — feasibility is a property of the
//! technology, and a file dropped in a folder carries no transport credential
//! however the TOML reads.
//!
//! A mechanism is declared by the module that implements it, through
//! [`Mechanism::declare`], and is never built from configuration. The core
//! holds the types alone and declares no mechanism (ADR-0068, amendment
//! 2026-12-04): each module hands its declarations to the build, which
//! collects them ([`Declared`]), and a word a configuration writes for one
//! is looked up there ([`Mechanisms::named`]), finding one or none.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::Word;

/// Mechanisms a test stands in with, declared by no module.
#[cfg(any(test, feature = "test-support"))]
pub mod stand_in;

/// Where an identity travels.
///
/// The line, from ADR-0019 clause 5, needs no other concept: anything Xmip can
/// read *before* Message creation is transport, anything requiring the Message
/// to exist is message.
///
/// RFC 9421 HTTP Message Signatures is the case that proves the rule is about
/// readability rather than about what is proven. It signs selected headers and
/// the body — so what it proves is content integrity — but it is read before
/// Message creation, and Xmip therefore treats it as transport.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Layer {
    /// Who opened the connection.
    Transport,
    /// On whose behalf the content was produced.
    Message,
}

/// How an identity is proven. ADR-0022 clause 1.
///
/// A property of the proof, not of who holds it and not of how much it is
/// trusted. A Party may hold identities in several classes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum IdentityClass {
    /// Cryptographic proof bound to a named principal.
    HighAssurance,
    /// Asserted by a trusted third party.
    Federated,
    /// A secret both sides hold.
    SharedSecret,
    /// No identity is claimed. A context like any other, and the cheapest to
    /// isolate — also the one most likely to be reached by an attacker.
    Anonymous,
}

impl IdentityClass {
    /// The word it is written in, here and nowhere else.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::HighAssurance => "highAssurance",
            Self::Federated => "federated",
            Self::SharedSecret => "sharedSecret",
            Self::Anonymous => "anonymous",
        }
    }
}

impl fmt::Display for IdentityClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// Whether a mechanism can settle the second gate, or only the first.
///
/// ADR-0019 clause 2 orders the gates: identity, then authentication, then
/// authorization. Most of the estate does both boxes at once — a client
/// certificate names a Party *and* proves it. Some mechanisms only ever do the
/// first.
///
/// X12's ISA06 and EDIFACT's UNB S002 name the counterparty and carry no
/// cryptography whatever. `identity-by-technology.md` calls treating them as
/// authentication "the classic B2B mistake": they are enough to route and bill
/// a Message, and proving the claim is the transport's job, or AS2's. HL7's
/// MSH-3 is the same shape in healthcare, and MLLP gives it nothing to lean on.
///
/// **This is what the protocol provides, not a choice Xmip makes.** X12 was
/// standardized without cryptography and HL7 v2 travels over a framing protocol
/// with no security whatever. Xmip covers them because they are most of the
/// installed base, and it covers them honestly — recording that a name was
/// claimed rather than that a claim was proven.
///
/// This value does not gate anything on its own. Every arrival is authenticated
/// and authorized at runtime regardless, and authorization is where "may a
/// Party recognized only by an ISA06 send this contract on this Path" is
/// answered. The distinction exists so that question has something true to read.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Assurance {
    /// Names a Party. Proves nothing.
    Identifies,
    /// Names a Party and proves the claim.
    Authenticates,
}

/// A way of proving identity, and the three facts that follow from it.
///
/// **None of `class`, `layer` or `assurance` is configurable.** ADR-0022
/// clause 1: an operator who could declare an API key `highAssurance` would
/// have declared away the only thing the classification is for. ADR-0019
/// clause 5 says the same of the layer — feasibility is a property of the
/// technology, and a file dropped in a folder carries no transport credential
/// however the TOML reads.
///
/// A mechanism is declared by the module that implements it, through
/// [`Mechanism::declare`], and is never built from configuration.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Mechanism {
    name: Word,
    class: IdentityClass,
    layer: Layer,
    assurance: Assurance,
    module: &'static str,
    network_address: bool,
}

impl Mechanism {
    /// Declared by `module`, the module that implements the mechanism —
    /// `env!("CARGO_PKG_NAME")` where it is declared.
    ///
    /// Not reachable from TOML, which is the point. A third party adding
    /// `xmip-<provider>-authenticate-scim` states its own class, layer and
    /// assurance because it is the only code that knows them; an operator
    /// deploying it does not get to disagree. Its module is recorded, so a
    /// build that links two modules declaring one name refuses to start,
    /// naming both ([`Declared::collect`]).
    #[must_use]
    pub fn declare(
        module: &'static str,
        name: impl Into<Word>,
        class: IdentityClass,
        layer: Layer,
        assurance: Assurance,
    ) -> Self {
        Self {
            name: name.into(),
            class,
            layer,
            assurance,
            module,
            network_address: false,
        }
    }

    /// Declared as naming a network address: the value of an identity it
    /// carries is the address the far end is at, which a rule on networks
    /// reads. Any other mechanism's value is a name, whatever it looks like.
    #[must_use]
    pub const fn naming_a_network_address(mut self) -> Self {
        self.network_address = true;
        self
    }

    /// The word a configuration writes for it: the last segment of the
    /// repository that implements it, `xmip-core-authenticate-<name>` or
    /// `xmip-core-identify-<name>`, where one module implements it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The name, as every Message that presents it shares it.
    #[must_use]
    pub fn word(&self) -> Word {
        self.name.clone()
    }

    /// The module that declared it.
    #[must_use]
    pub const fn module(&self) -> &'static str {
        self.module
    }

    #[must_use]
    pub const fn class(&self) -> IdentityClass {
        self.class
    }

    #[must_use]
    pub const fn layer(&self) -> Layer {
        self.layer
    }

    #[must_use]
    pub const fn assurance(&self) -> Assurance {
        self.assurance
    }

    /// Whether the value of an identity it carries is a network address, as
    /// its module declared ([`Mechanism::naming_a_network_address`]).
    #[must_use]
    pub const fn names_a_network_address(&self) -> bool {
        self.network_address
    }

    /// Whether this mechanism can settle the authentication gate on its own.
    #[must_use]
    pub const fn authenticates(&self) -> bool {
        matches!(self.assurance, Assurance::Authenticates)
    }
}

/// The mechanisms a build declares: each module implementing one hands its
/// declaration in, and the build's composition root collects them
/// (ADR-0068, amendment 2026-12-04). A word a configuration writes for a
/// mechanism is looked up here, and a mechanism an extender's module
/// declares is found the same way as one of Xmip's own.
pub trait Mechanisms: Send + Sync {
    /// The mechanism declared under `name`, where one is: nothing is built
    /// from the word.
    fn named(&self, name: &str) -> Option<Mechanism>;

    /// Every mechanism declared, each once.
    fn declared(&self) -> Vec<Mechanism>;
}

/// The declarations a build collected, each name once: what its
/// composition root builds from the modules it links and hands in as the
/// build's [`Mechanisms`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declared(Vec<Mechanism>);

impl Declared {
    /// `mechanisms`, as they were handed in; one handed in more than once,
    /// as a module's checking and presenting sides each hand theirs, is
    /// kept once.
    ///
    /// # Errors
    ///
    /// In words naming both modules, where two declare the same name, or
    /// one declares it twice with other facts: silence would let one
    /// module's mechanism stand for another's.
    pub fn collect(mechanisms: impl IntoIterator<Item = Mechanism>) -> Result<Self, String> {
        let mechanisms = mechanisms.into_iter();
        let mut declared: Vec<Mechanism> = Vec::with_capacity(mechanisms.size_hint().0);
        for mechanism in mechanisms {
            match declared.iter().find(|seen| seen.name() == mechanism.name()) {
                None => declared.push(mechanism),
                Some(seen) if *seen == mechanism => {}
                Some(seen) if seen.module() == mechanism.module() => {
                    return Err(format!(
                        "the mechanism '{}' is declared twice by {}, each time otherwise",
                        mechanism.name(),
                        mechanism.module()
                    ));
                }
                Some(seen) => {
                    return Err(format!(
                        "the mechanism '{}' is declared by both {} and {}; a build links \
                         one module declaring a name",
                        mechanism.name(),
                        seen.module(),
                        mechanism.module()
                    ));
                }
            }
        }
        Ok(Self(declared))
    }
}

impl Mechanisms for Declared {
    fn named(&self, name: &str) -> Option<Mechanism> {
        self.0.named(name)
    }

    fn declared(&self) -> Vec<Mechanism> {
        self.0.clone()
    }
}

/// The mechanisms as listed, a word finding the first declared under it:
/// what a program hands in whose list is checked elsewhere, as a node's is
/// as it starts, or a test's of one mechanism.
impl Mechanisms for Vec<Mechanism> {
    fn named(&self, name: &str) -> Option<Mechanism> {
        self.iter()
            .find(|mechanism| mechanism.name() == name)
            .cloned()
    }

    fn declared(&self) -> Vec<Mechanism> {
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(module: &'static str, name: &'static str) -> Mechanism {
        Mechanism::declare(
            module,
            name,
            IdentityClass::SharedSecret,
            Layer::Transport,
            Assurance::Authenticates,
        )
    }

    #[test]
    fn a_word_finds_the_declaration_under_it_and_a_stranger_none() {
        let key = declared("xmip-core-authenticate-ssh-key", "ssh-key");
        let built = Declared::collect([key.clone(), declared("xmip-partner-x-scim", "scim")])
            .expect("collected");
        assert_eq!(built.named("ssh-key"), Some(key.clone()));
        assert_eq!(
            built.named("scim").map(|found| found.module()),
            Some("xmip-partner-x-scim")
        );
        assert_eq!(built.named("not-declared"), None);
        let again = Declared::collect([key.clone(), key]).expect("handed in twice");
        assert_eq!(again.declared().len(), 1);
    }

    #[test]
    fn a_value_is_a_network_address_only_where_the_module_declares_it_whatever_the_name() {
        let named = declared("xmip-partner-x-ip", "ip");
        assert!(!named.names_a_network_address());
        let address = declared("xmip-partner-x-far-end", "far-end").naming_a_network_address();
        assert!(address.names_a_network_address());
        let twice = Declared::collect([named.clone(), named.naming_a_network_address()]);
        assert!(twice.is_err(), "declared twice, otherwise");
    }

    #[test]
    fn a_name_two_modules_declare_is_refused_naming_both() {
        let clash = Declared::collect([
            declared("xmip-core-authenticate-bearer", "bearer"),
            declared("xmip-partner-x-bearer", "bearer"),
        ])
        .expect_err("a clash");
        assert_eq!(
            clash,
            "the mechanism 'bearer' is declared by both xmip-core-authenticate-bearer and \
             xmip-partner-x-bearer; a build links one module declaring a name"
        );
        let other = Mechanism::declare(
            "xmip-core-authenticate-bearer",
            "bearer",
            IdentityClass::HighAssurance,
            Layer::Transport,
            Assurance::Authenticates,
        );
        let twice = Declared::collect([declared("xmip-core-authenticate-bearer", "bearer"), other])
            .expect_err("twice, otherwise");
        assert!(
            twice.contains("declared twice by xmip-core-authenticate-bearer"),
            "{twice}"
        );
    }
}
