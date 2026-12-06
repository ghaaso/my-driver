//! md-face: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod attempts;
pub mod flow;
pub mod liveness;
pub mod ports;
pub mod records;
pub mod retention;
#[cfg(feature = "testkit")]
pub mod testkit;
