//! md-traffic: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod aggregation;
pub mod dedupe;
pub mod expiry;
pub mod ports;
pub mod relevance;
pub mod wording;
#[cfg(feature = "testkit")]
pub mod testkit;
