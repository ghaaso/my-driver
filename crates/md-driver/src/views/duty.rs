//! Owner unit: md-x-int-drv-skel
//! The duty-side driver views (K-D1): join, profile, status, consent, duty, trip, errand, fuel, checklist, face-check.
//! Skeleton: answers `None` so `query` falls through to `{"notBuilt":true}`. md-x-int-drv-duty fills it.

use serde_json::Value;

use crate::replica::DriverReplica;

/// The view object of `view` when this module builds it, `None` otherwise.
pub fn query(_view: &str, _params: &Value, _replica: &DriverReplica) -> Option<Value> {
    None
}
