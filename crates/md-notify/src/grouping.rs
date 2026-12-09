//! Owner unit: md-notify-watchdog
//! Module `grouping` of md-notify: urgent items of one kind about one driver within 30 minutes of the first share one push that shows their count (WATCH-003).

use md_types::ids::DeviceId;
use md_types::time::Timestamp;

use crate::tiers::Kind;

pub const GROUP_WINDOW_MILLIS: i64 = 30 * 60_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Push {
    pub kind: Kind,
    pub driver: DeviceId,
    pub first_at: Timestamp,
    /// How many items the push shows.
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offered {
    /// A new push leaves, at this index of `pushes()`.
    NewPush(usize),
    /// The item joined the push at this index; nothing new leaves.
    Joined(usize),
}

#[derive(Debug, Default)]
pub struct Grouper(Vec<Push>);

impl Grouper {
    pub fn pushes(&self) -> &[Push] {
        &self.0
    }

    /// Items are offered in time order. Nothing is dropped: every item is counted by a push.
    pub fn offer(&mut self, kind: Kind, driver: DeviceId, at: Timestamp) -> Offered {
        let open = self.0.iter().rposition(|p| {
            kind != Kind::DriverEmergency // every emergency pushes (WATCH-009); routine alerts stay grouped
                && p.kind == kind
                && p.driver == driver
                && at.unix_millis().checked_sub(p.first_at.unix_millis()).is_some_and(|d| (0..=GROUP_WINDOW_MILLIS).contains(&d))
        });
        match open {
            Some(i) => {
                self.0[i].count = self.0[i].count.saturating_add(1);
                Offered::Joined(i)
            }
            None => {
                self.0.push(Push { kind, driver, first_at: at, count: 1 });
                Offered::NewPush(self.0.len() - 1)
            }
        }
    }
}
