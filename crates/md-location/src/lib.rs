//! md-location: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod chunks;
pub mod clean;
pub mod compress;
pub mod ports;
pub mod sampler;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
