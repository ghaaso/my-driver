//! md-attendance: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod classify;
pub mod duty;
pub mod geofence;
pub mod hours;
pub mod leave;
pub mod places;
pub mod ports;
pub mod presence;
pub mod revisions;
pub mod rules;
pub mod stops;
pub mod trips;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
