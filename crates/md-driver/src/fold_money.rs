//! Owner unit: md-x-int-drv-skel
//! The money half of the driver's read model: `MoneyState` and the fold that fills it from the pay book, the driver feed and the
//! notices. Skeleton: `MoneyState` is empty and `fold` does nothing. md-x-int-drv-money owns this file and adds its fields and fold
//! code here (the struct and the function keep their names and signatures).

use crate::replica::{DriverReplica, Records};

/// What the money views read (the pay book, notices, statements, advances, goals, rewards, leave and the driver's expense claims).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoneyState {}

/// Folds the decoded records, and the `Feeds` values that are not records (`outbox`, `consent_flags`, `export_driver`), into
/// `replica.money`. `records` is as for `fold_duty::fold`.
pub fn fold(_replica: &mut DriverReplica, _records: &Records<'_>) {}
