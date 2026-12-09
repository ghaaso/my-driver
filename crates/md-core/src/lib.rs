//! md-core: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod driver;
pub mod effects;
pub mod employer;
pub mod ports;
pub mod session;
pub mod store;
pub mod transaction;
pub mod x_access;
pub mod x_consent;
pub mod x_fuel;
pub mod x_location;
pub mod x_pay;
pub mod x_records;
pub mod x_workflow;
#[cfg(feature = "testkit")]
pub mod testkit;
