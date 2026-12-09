//! md-notify: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod grouping;
pub mod message;
pub mod outbox;
pub mod ports;
pub mod tiers;
pub mod watchdog;
#[cfg(feature = "testkit")]
pub mod testkit;
