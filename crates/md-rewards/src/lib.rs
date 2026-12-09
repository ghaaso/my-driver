//! md-rewards: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod baselines;
pub mod goals;
pub mod ports;
pub mod progress;
pub mod rewards;
pub mod streaks;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
