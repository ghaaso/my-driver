//! Owner unit: md-c-wire
//! Module `pg_migrations` of md-wire: PostgreSQL migration numbers allocated per adapter area.
//! Each area owns a fixed range and appends within it: its migrations are `first..first + used`,
//! so a range never has a gap or a repeat. A new migration raises `used` by one (edit by the owning area).

use core::ops::Range;

/// One adapter area's range of migration numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrationRange {
    pub area: &'static str,
    pub first: u32,
    pub last: u32,
    /// Migrations written so far (numbers `first..first + used`).
    pub used: u32,
}

impl MigrationRange {
    /// The migration numbers written so far, in order.
    pub const fn numbers(&self) -> Range<u32> {
        self.first..self.first + self.used
    }
}

/// The ranges, ascending and disjoint.
pub const RANGES: &[MigrationRange] = &[
    MigrationRange {
        area: "md-store-pg",
        first: 1000,
        last: 1999,
        used: 18,
    },
    MigrationRange {
        area: "md-server-edge",
        first: 2000,
        last: 2999,
        used: 5,
    },
    MigrationRange {
        area: "md-relay",
        first: 3000,
        last: 3999,
        used: 0,
    },
    MigrationRange {
        area: "md-push",
        first: 4000,
        last: 4999,
        used: 0,
    },
    MigrationRange {
        area: "md-archive",
        first: 5000,
        last: 5999,
        used: 1,
    },
];
