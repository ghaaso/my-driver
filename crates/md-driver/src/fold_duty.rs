//! Owner unit: md-x-int-drv-skel
//! The duty half of the driver's read model: `DutyState` and the fold that fills it from the driver's own records and the feeds.
//! Skeleton: `DutyState` is empty and `fold` does nothing. md-x-int-drv-duty owns this file and adds its fields and fold code here
//! (the struct and the function keep their names and signatures).

use crate::replica::{DriverReplica, Records};

/// What the duty views read (the driver's duty, trips, errands, fuel, checklists, consent and profile state).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DutyState {}

/// Folds the decoded records into `replica.duty`. `records` holds the driver's own records and the three record feeds, each sorted by
/// wall time then device then sequence; the fold reads what it needs and ignores the rest.
pub fn fold(_replica: &mut DriverReplica, _records: &Records<'_>) {}
