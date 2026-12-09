//! md-identity: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod delegates;
pub mod device;
pub mod households;
pub mod invite;
pub mod passkey;
pub mod ports;
pub mod profile;
pub mod revocation;
pub mod roles;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
