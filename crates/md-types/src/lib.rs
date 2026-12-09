//! md-types (layer 0): the shared vocabulary of ids, money, time, geometry and shared thresholds.
//! No IO, no serde (AD-2, AD-6). Owner unit: md-skeleton (the whole crate).

pub mod geometry;
pub mod ids;
pub mod money;
pub mod thresholds;
pub mod time;
