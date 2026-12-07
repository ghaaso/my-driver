//! md-records: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod cbor;
pub mod chain;
pub mod envelope;
pub mod kind;
pub mod log;
pub mod merkle;
pub mod ports;
pub mod project;
pub mod projections;
pub mod tags;
pub mod upcast;
pub mod upcasters;
pub mod x_record_kinds;
#[cfg(feature = "testkit")]
pub mod testkit;
