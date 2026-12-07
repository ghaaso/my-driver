//! Owner unit: md-rewards
//! Streaks (RWD-05): consecutive scheduled work days meeting the day's minimum, with an automatic monthly freeze.
//! Zone-aware day boundary (RWD-20) via jiff.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use md_types::time::Timestamp;

/// Freeze days per calendar month, applied automatically.
pub const FREEZES_PER_MONTH: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayStatus {
    /// Scheduled and the minimum (on time, checked in) was met.
    Met,
    /// Scheduled and missed.
    Missed,
    /// Off day, approved leave or holiday: neither counts nor breaks.
    Excused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Streak {
    pub length: u32,
    /// Freezes used in the calendar month of the last day given.
    pub freezes_used_this_month: u32,
}

/// `days` is oldest first, one entry per calendar day.
pub fn streak(days: &[(Date, DayStatus)]) -> Streak {
    let mut length = 0u32;
    let mut used: Option<((i16, i8), u32)> = None;
    for (date, status) in days {
        let month = (date.year(), date.month());
        let mut used_here = match used {
            Some((m, n)) if m == month => n,
            _ => 0,
        };
        match status {
            DayStatus::Met => length = length.saturating_add(1),
            DayStatus::Excused => {}
            DayStatus::Missed if used_here < FREEZES_PER_MONTH => used_here += 1,
            DayStatus::Missed => length = 0,
        }
        used = Some((month, used_here));
    }
    Streak { length, freezes_used_this_month: used.map_or(0, |(_, n)| n) }
}

/// The local calendar day of a moment in `zone`; `None` for a moment outside jiff's range.
pub fn local_day(at: Timestamp, zone: &TimeZone) -> Option<Date> {
    jiff::Timestamp::from_millisecond(at.unix_millis()).ok().map(|t| zone.to_datetime(t).date())
}
