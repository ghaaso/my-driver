//! Owner unit: md-x-int-drv-skel
//! The money-side driver views (K-D1): pay, pay-notice, payment, statement, advance, pay-book, me, progress, rewards, leave, driving,
//! records, details. Skeleton: answers `None` so `query` falls through to `{"notBuilt":true}`. md-x-int-drv-money fills it.

use serde_json::Value;

use crate::replica::DriverReplica;

/// The view object of `view` when this module builds it, `None` otherwise.
pub fn query(_view: &str, _params: &Value, _replica: &DriverReplica) -> Option<Value> {
    None
}
