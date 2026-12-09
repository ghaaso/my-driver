//! md-workflow: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod errands;
pub mod instances;
pub mod ports;
pub mod review;
pub mod schedules;
pub mod templates;
pub mod transitions;
pub mod waivers;
pub mod wizard;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
