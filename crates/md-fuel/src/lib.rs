//! md-fuel: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod baseline;
pub mod events;
pub mod gaps;
pub mod odometer;
pub mod ports;
pub mod price;
pub mod vehicles;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
