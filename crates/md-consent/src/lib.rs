//! md-consent: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod exports;
pub mod log;
pub mod minors;
pub mod monitoring;
pub mod notices;
pub mod ports;
pub mod retention;
#[cfg(feature = "testkit")]
pub mod testkit;
