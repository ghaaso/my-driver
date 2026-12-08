//! Owner unit: md-x-int-views-money
//! The money views (K1). Skeleton: answers nothing, so `md_owner::query` answers `{"notBuilt":true}`.

use serde_json::Value;

use crate::replica::Replica;

/// The view object for `view` when this area builds it, else `None`.
pub fn query(_view: &str, _params: &Value, _replica: &Replica) -> Option<Value> {
    None
}
