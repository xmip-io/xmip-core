//! Mechanisms a test stands in with, under `test-support` alone: each with
//! the name, class, layer and assurance of the one a module declares, and
//! declared by no module, `stand-in` (ADR-0068, amendment 2026-12-04). A
//! test below the capabilities — a policy's, a context's, a Party's — needs
//! a mechanism's facts and may not depend on the module that declares it;
//! a test that can reach that module takes its declaration instead.
//!
//! `anonymous`, `edi-x12-interchange` and `passkey` are declared nowhere
//! else: no module implements them yet, and only tests name them.

use super::Assurance::{Authenticates, Identifies};
use super::IdentityClass::{Anonymous, Federated, HighAssurance, SharedSecret};
use super::Layer::{Message, Transport};
use super::Mechanism;

/// The module every stand-in is declared by.
pub const MODULE: &str = "stand-in";

/// A stand-in for `xmip-core-identify`'s `mutual-tls`.
#[must_use]
pub fn mutual_tls() -> Mechanism {
    Mechanism::declare(
        MODULE,
        "mutual-tls",
        HighAssurance,
        Transport,
        Authenticates,
    )
}

/// A stand-in for `kerberos`.
#[must_use]
pub fn kerberos() -> Mechanism {
    Mechanism::declare(MODULE, "kerberos", HighAssurance, Transport, Authenticates)
}

/// A stand-in for `certificate`.
#[must_use]
pub fn certificate() -> Mechanism {
    Mechanism::declare(
        MODULE,
        "certificate",
        HighAssurance,
        Transport,
        Authenticates,
    )
}

/// A stand-in for `ssh-key`.
#[must_use]
pub fn ssh_key() -> Mechanism {
    Mechanism::declare(MODULE, "ssh-key", HighAssurance, Transport, Authenticates)
}

/// WebAuthn and FIDO2, which reach Xmip through its GUIs rather than a
/// transport; no module implements it yet.
#[must_use]
pub fn passkey() -> Mechanism {
    Mechanism::declare(MODULE, "passkey", HighAssurance, Transport, Authenticates)
}

/// A stand-in for `peer-credentials`.
#[must_use]
pub fn peer_credentials() -> Mechanism {
    Mechanism::declare(
        MODULE,
        "peer-credentials",
        HighAssurance,
        Transport,
        Authenticates,
    )
}

/// A stand-in for `oauth2`.
#[must_use]
pub fn oauth2() -> Mechanism {
    Mechanism::declare(MODULE, "oauth2", Federated, Transport, Authenticates)
}

/// A stand-in for `oidc`.
#[must_use]
pub fn oidc() -> Mechanism {
    Mechanism::declare(MODULE, "oidc", Federated, Transport, Authenticates)
}

/// A stand-in for `broker`.
#[must_use]
pub fn broker() -> Mechanism {
    Mechanism::declare(MODULE, "broker", Federated, Transport, Authenticates)
}

/// A stand-in for `basic`.
#[must_use]
pub fn basic() -> Mechanism {
    Mechanism::declare(MODULE, "basic", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `digest`.
#[must_use]
pub fn digest() -> Mechanism {
    Mechanism::declare(MODULE, "digest", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `bearer`.
#[must_use]
pub fn bearer() -> Mechanism {
    Mechanism::declare(MODULE, "bearer", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `api-key`.
#[must_use]
pub fn api_key() -> Mechanism {
    Mechanism::declare(MODULE, "api-key", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `scram`.
#[must_use]
pub fn scram() -> Mechanism {
    Mechanism::declare(MODULE, "scram", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `password`.
#[must_use]
pub fn password() -> Mechanism {
    Mechanism::declare(MODULE, "password", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `circumstance`.
#[must_use]
pub fn circumstance() -> Mechanism {
    Mechanism::declare(
        MODULE,
        "circumstance",
        SharedSecret,
        Transport,
        Authenticates,
    )
}

/// An authenticated "nobody" (ADR-0019 clause 2); no module implements it
/// yet.
#[must_use]
pub fn anonymous() -> Mechanism {
    Mechanism::declare(MODULE, "anonymous", Anonymous, Transport, Authenticates)
}

/// X12 ISA05–ISA08, which names a Party and proves nothing; no module
/// implements it yet.
#[must_use]
pub fn edi_x12_interchange() -> Mechanism {
    Mechanism::declare(
        MODULE,
        "edi-x12-interchange",
        SharedSecret,
        Message,
        Identifies,
    )
}

/// A stand-in for `ip`.
#[must_use]
pub fn ip() -> Mechanism {
    Mechanism::declare(MODULE, "ip", SharedSecret, Transport, Identifies).naming_a_network_address()
}

/// A stand-in for `mac`.
#[must_use]
pub fn mac() -> Mechanism {
    Mechanism::declare(MODULE, "mac", SharedSecret, Transport, Identifies)
}

/// A stand-in for `dns`.
#[must_use]
pub fn dns() -> Mechanism {
    Mechanism::declare(MODULE, "dns", SharedSecret, Transport, Identifies)
}

/// A stand-in for `header`.
#[must_use]
pub fn header() -> Mechanism {
    Mechanism::declare(MODULE, "header", SharedSecret, Transport, Identifies)
}

/// A stand-in for `cookie`.
#[must_use]
pub fn cookie() -> Mechanism {
    Mechanism::declare(MODULE, "cookie", SharedSecret, Transport, Identifies)
}

/// A stand-in for `username`.
#[must_use]
pub fn username() -> Mechanism {
    Mechanism::declare(MODULE, "username", SharedSecret, Transport, Identifies)
}

/// A stand-in for `endpoint`.
#[must_use]
pub fn endpoint() -> Mechanism {
    Mechanism::declare(MODULE, "endpoint", SharedSecret, Transport, Identifies)
}

/// A stand-in for `party`.
#[must_use]
pub fn party() -> Mechanism {
    Mechanism::declare(MODULE, "party", SharedSecret, Transport, Identifies)
}

/// A stand-in for `transport`.
#[must_use]
pub fn transport() -> Mechanism {
    Mechanism::declare(MODULE, "transport", SharedSecret, Transport, Identifies)
}

/// A stand-in for `jwt`.
#[must_use]
pub fn jwt() -> Mechanism {
    Mechanism::declare(MODULE, "jwt", Federated, Transport, Authenticates)
}

/// A stand-in for `saml`.
#[must_use]
pub fn saml() -> Mechanism {
    Mechanism::declare(MODULE, "saml", Federated, Transport, Authenticates)
}

/// A stand-in for `ntlm`.
#[must_use]
pub fn ntlm() -> Mechanism {
    Mechanism::declare(MODULE, "ntlm", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `ldap`.
#[must_use]
pub fn ldap() -> Mechanism {
    Mechanism::declare(MODULE, "ldap", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `pam`.
#[must_use]
pub fn pam() -> Mechanism {
    Mechanism::declare(MODULE, "pam", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `windows`.
#[must_use]
pub fn windows() -> Mechanism {
    Mechanism::declare(MODULE, "windows", SharedSecret, Transport, Authenticates)
}

/// A stand-in for `message`.
#[must_use]
pub fn message() -> Mechanism {
    Mechanism::declare(MODULE, "message", SharedSecret, Message, Identifies)
}

/// A stand-in for `contract`.
#[must_use]
pub fn contract() -> Mechanism {
    Mechanism::declare(MODULE, "contract", SharedSecret, Message, Identifies)
}
