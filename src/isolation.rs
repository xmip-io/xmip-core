//! The full set of facts under which a credential operates, and whether two of
//! them may share a Host Service.
//!
//! ADR-0022 is *Identity classes and runtime isolation*; clause 2 defines the
//! identity context and clause 3 is the rule it exists for. A Host Service runs
//! the work of one identity context, because a process holds tickets, tokens,
//! session keys and connection handles, and process isolation is the boundary
//! the operating system actually enforces. [`Residency`] evaluates clauses 3
//! and 4 on the contexts one Host Service's and one node's work operate under,
//! the one evaluation of them (ADR-0022, amendment 2026-12-09).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use crate::mechanism::{IdentityClass, Mechanism};

/// The full set of facts under which a credential operates. ADR-0022 clause 2.
///
/// Two credentials share a context only when **every** fact matches, which is
/// why this compares structurally rather than by principal name.
///
/// The case that decides the shape: constrained and unconstrained Kerberos
/// delegation are distinct contexts even for the same principal, because
/// unconstrained delegation makes a ticket usable against services the
/// constrained case cannot reach. Treating them as one because the account name
/// matches is the specific mistake this exists to prevent.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct IdentityContext {
    mechanism: String,
    class: IdentityClass,
    facts: BTreeMap<String, String>,
}

impl IdentityContext {
    #[must_use]
    pub fn new(mechanism: &Mechanism) -> Self {
        Self {
            mechanism: mechanism.name().to_string(),
            class: mechanism.class(),
            facts: BTreeMap::new(),
        }
    }

    /// Add a fact. A later value for the same key replaces an earlier one.
    #[must_use]
    pub fn with(mut self, fact: impl Into<String>, value: impl Into<String>) -> Self {
        self.facts.insert(fact.into(), value.into());
        self
    }

    #[must_use]
    pub fn mechanism(&self) -> &str {
        &self.mechanism
    }

    #[must_use]
    pub const fn class(&self) -> IdentityClass {
        self.class
    }

    #[must_use]
    pub fn fact(&self, name: &str) -> Option<&str> {
        self.facts.get(name).map(String::as_str)
    }

    /// Whether these two may run in one Host Service. ADR-0022 clause 3.
    ///
    /// A Host Service runs the work of one identity context, because a process
    /// holds tickets, tokens, session keys and connection handles, and process
    /// isolation is the boundary the operating system actually enforces.
    /// Anything finer is a promise made by whatever code happens to be running
    /// — and Xmip loads third-party Modules across a C ABI, so that is not
    /// hypothetical.
    #[must_use]
    pub fn may_share_host_service(&self, other: &Self) -> bool {
        self == other
    }
}

impl fmt::Display for IdentityContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}[{}]", self.mechanism, self.class)?;

        for (fact, value) in &self.facts {
            write!(f, " {fact}={value}")?;
        }

        Ok(())
    }
}

/// One identity context, and the work that operates under it: `the Receive
/// Location 'Orders in'`, as whoever reads the work from its configuration
/// says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub context: IdentityContext,
    pub work: String,
}

/// The identity contexts the work of one Host Service, or one node, operates
/// under, each with the work under it, and what ADR-0022 clauses 3 and 4
/// find of them. A context joins the first one held that it may share a Host
/// Service with ([`IdentityContext::may_share_host_service`]), so every
/// context held is one that may share with no other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Residency {
    contexts: Vec<(IdentityContext, Vec<String>)>,
}

impl Residency {
    /// The contexts `residents` operate under, in the order first met.
    #[must_use]
    pub fn of(residents: impl IntoIterator<Item = Resident>) -> Self {
        let mut contexts: Vec<(IdentityContext, Vec<String>)> = Vec::new();
        for resident in residents {
            let held = contexts
                .iter_mut()
                .find(|(held, _)| held.may_share_host_service(&resident.context));
            match held {
                Some((_, work)) => work.push(resident.work),
                None => contexts.push((resident.context, Vec::from([resident.work]))),
            }
        }
        Self { contexts }
    }

    /// Each context, with the work under it.
    #[must_use]
    pub fn contexts(&self) -> &[(IdentityContext, Vec<String>)] {
        &self.contexts
    }

    /// Clause 3, where the work is one Host Service's: every two contexts
    /// sharing it that may not, each two once, in the order first met. None
    /// where one context, or none, is held.
    #[must_use]
    pub fn sharing(&self) -> Vec<(&IdentityContext, &IdentityContext)> {
        let mut pairs = Vec::new();
        for (at, (first, _)) in self.contexts.iter().enumerate() {
            for (second, _) in &self.contexts[at + 1..] {
                if !first.may_share_host_service(second) {
                    pairs.push((first, second));
                }
            }
        }
        pairs
    }

    /// Clause 4, where the work is one node's: each `highAssurance` context
    /// that shares the node with another context, which the `regulated`
    /// profile refuses, since a node carrying one carries no other.
    #[must_use]
    pub fn high_assurance_beside_others(&self) -> Vec<&IdentityContext> {
        if self.contexts.len() < 2 {
            return Vec::new();
        }
        self.contexts
            .iter()
            .map(|(context, _)| context)
            .filter(|context| context.class() == IdentityClass::HighAssurance)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanism::stand_in as mechanism;

    fn kerberos(delegation: &str) -> IdentityContext {
        IdentityContext::new(&mechanism::kerberos())
            .with("realm", "CORP.EXAMPLE")
            .with("principal", "xmip/node-a.corp.example")
            .with("delegation-scope", delegation)
    }

    #[test]
    fn delegation_scope_separates_one_principal_into_two_contexts() {
        // The mistake ADR-0022 clause 2 exists to prevent. Same realm, same
        // principal, and a ticket that reaches services the other cannot.
        assert_ne!(kerberos("unconstrained"), kerberos("constrained"));
        assert!(!kerberos("unconstrained").may_share_host_service(&kerberos("constrained")));
    }

    #[test]
    fn identical_facts_are_one_context() {
        assert!(kerberos("constrained").may_share_host_service(&kerberos("constrained")));
    }

    #[test]
    fn anonymous_does_not_share_with_authenticated_work() {
        let open = IdentityContext::new(&mechanism::anonymous());
        let keyed = IdentityContext::new(&mechanism::api_key()).with("key-id", "party-x");

        assert!(!open.may_share_host_service(&keyed));
    }
    fn resident(context: &IdentityContext, work: &str) -> Resident {
        Resident {
            context: context.clone(),
            work: work.to_string(),
        }
    }

    /// Clause 3: one context held by two pieces of work is one context, and
    /// two contexts in one Host Service are found, each two once.
    #[test]
    fn a_residency_finds_every_two_contexts_sharing_a_host_service() {
        let constrained = kerberos("constrained");
        let open = IdentityContext::new(&mechanism::anonymous());
        let one = Residency::of([
            resident(&constrained, "first"),
            resident(&constrained, "second"),
        ]);
        assert_eq!(one.contexts().len(), 1);
        assert_eq!(one.contexts()[0].1, ["first", "second"]);
        assert!(one.sharing().is_empty(), "one context shares with none");
        assert!(one.high_assurance_beside_others().is_empty(), "alone");

        let three = Residency::of([
            resident(&constrained, "first"),
            resident(&open, "drop"),
            resident(&kerberos("unconstrained"), "third"),
        ]);
        assert_eq!(three.sharing().len(), 3, "each two once");
        assert_eq!(three.sharing()[0], (&constrained, &open));
        assert!(
            Residency::default().sharing().is_empty(),
            "no context, none shared"
        );
    }

    /// Clause 4: a highAssurance context beside any other is what the
    /// regulated profile refuses; the others are not named.
    #[test]
    fn a_high_assurance_context_beside_another_is_named() {
        let keyed = IdentityContext::new(&mechanism::api_key()).with("key-id", "party-x");
        let beside = Residency::of([
            resident(&kerberos("constrained"), "first"),
            resident(&keyed, "second"),
        ]);
        assert_eq!(
            beside.high_assurance_beside_others(),
            [&kerberos("constrained")]
        );
        let shared = Residency::of([resident(&keyed, "one"), resident(&keyed, "two")]);
        assert!(
            shared.high_assurance_beside_others().is_empty(),
            "one context twice is beside no other"
        );
    }

    #[test]
    fn a_context_reads_as_something_an_operator_can_act_on() {
        // The failure in ADR-0022 clause 5 must name both contexts. That is
        // only useful if a context prints as more than a type name.
        assert_eq!(
            kerberos("constrained").to_string(),
            "kerberos[highAssurance] delegation-scope=constrained \
             principal=xmip/node-a.corp.example realm=CORP.EXAMPLE"
        );
    }
}
