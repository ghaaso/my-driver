//! md-flags: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod citations;
pub mod digest;
pub mod engine;
pub mod evidence_gap;
pub mod packages;
pub mod ports;
pub mod x_owner_home;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
