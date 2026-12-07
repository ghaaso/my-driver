//! Owner unit: md-workflow-checklists
//! Recurrence (WF-20): an RFC 5545 subset in local time with a zone id, expanded to dates.

use jiff::civil::{Date, Time, Weekday};
use jiff::tz::TimeZone;
use md_types::time::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recurrence {
    Daily,
    /// Weekdays that repeat; must not be empty. Weeks start on Monday.
    Weekly(Vec<Weekday>),
    /// Day of month 1..=31, or -1 for the last day. A day the month lacks is skipped, not shifted.
    MonthlyDay(i8),
    /// The nth weekday of the month: 1..=4, or -1 for the last.
    MonthlyOrdinal { ordinal: i8, weekday: Weekday },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Never,
    Count(u32),
    Until(Date),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    #[error("unknown time zone id")]
    UnknownZone,
    #[error("interval must be at least 1")]
    BadInterval,
    #[error("the recurrence is malformed (empty weekdays, day or ordinal out of range)")]
    BadRule,
    #[error("local time does not exist in this zone")]
    BadLocalTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    start: Date,
    at: Time,
    zone: String,
    rule: Recurrence,
    interval: u32,
    end: End,
    exdates: Vec<Date>,
    rdates: Vec<Date>,
}

impl Schedule {
    pub fn new(start: Date, at: Time, zone: &str, rule: Recurrence, interval: u32, end: End) -> Result<Self, ScheduleError> {
        TimeZone::get(zone).map_err(|_| ScheduleError::UnknownZone)?;
        if interval == 0 {
            return Err(ScheduleError::BadInterval);
        }
        let ok = match &rule {
            Recurrence::Daily => true,
            Recurrence::Weekly(days) => !days.is_empty(),
            Recurrence::MonthlyDay(d) => (1..=31).contains(d) || *d == -1,
            Recurrence::MonthlyOrdinal { ordinal, .. } => (1..=4).contains(ordinal) || *ordinal == -1,
        };
        if !ok {
            return Err(ScheduleError::BadRule);
        }
        Ok(Self { start, at, zone: zone.to_owned(), rule, interval, end, exdates: vec![], rdates: vec![] })
    }

    /// Dates removed from the series (EXDATE).
    pub fn with_exdates(mut self, dates: Vec<Date>) -> Self {
        self.exdates = dates;
        self
    }

    /// Dates added to the series (RDATE).
    pub fn with_rdates(mut self, dates: Vec<Date>) -> Self {
        self.rdates = dates;
        self
    }

    pub fn zone(&self) -> &str {
        &self.zone
    }

    fn matches(&self, d: Date, offset: i64) -> bool {
        let n = i64::from(self.interval);
        let months = i64::from(d.year() - self.start.year()) * 12 + i64::from(d.month()) - i64::from(self.start.month());
        match &self.rule {
            Recurrence::Daily => offset % n == 0,
            Recurrence::Weekly(days) => {
                let week = (offset + i64::from(self.start.weekday().to_monday_zero_offset())) / 7;
                week % n == 0 && days.contains(&d.weekday())
            }
            Recurrence::MonthlyDay(day) => {
                let want = if *day == -1 { d.days_in_month() } else { *day };
                months % n == 0 && d.day() == want
            }
            Recurrence::MonthlyOrdinal { ordinal, weekday } => {
                months % n == 0 && d.nth_weekday_of_month(*ordinal, *weekday).is_ok_and(|x| x == d)
            }
        }
    }

    /// Dates of the series in `from..=to`, sorted, honouring COUNT/UNTIL, exception and extra dates.
    /// COUNT counts rule matches from the start date, before exception dates (RFC 5545).
    pub fn occurrences(&self, from: Date, to: Date) -> Vec<Date> {
        let last = match self.end {
            End::Until(u) if u < to => u,
            _ => to,
        };
        let mut found = Vec::new();
        let mut counted = 0u32;
        let (mut d, mut offset) = (self.start, 0i64);
        while d <= last {
            if self.matches(d, offset) {
                counted += 1;
                if matches!(self.end, End::Count(c) if counted > c) {
                    break;
                }
                found.push(d);
            }
            match d.tomorrow() {
                Ok(next) => d = next,
                Err(_) => break,
            }
            offset += 1;
        }
        found.extend(self.rdates.iter().copied());
        found.retain(|x| *x >= from && *x <= to && !self.exdates.contains(x));
        found.sort();
        found.dedup();
        found
    }

    /// When the window of the instance on `date` opens: the local start time in the zone, as a UTC moment.
    pub fn window_open(&self, date: Date) -> Result<Timestamp, ScheduleError> {
        let tz = TimeZone::get(&self.zone).map_err(|_| ScheduleError::UnknownZone)?;
        let ts = tz.to_timestamp(date.at(self.at.hour(), self.at.minute(), 0, 0)).map_err(|_| ScheduleError::BadLocalTime)?;
        Ok(Timestamp::from_unix_millis(ts.as_millisecond()))
    }

    /// The local calendar date in the schedule's zone at a UTC moment.
    pub fn local_date(&self, at: Timestamp) -> Result<Date, ScheduleError> {
        let tz = TimeZone::get(&self.zone).map_err(|_| ScheduleError::UnknownZone)?;
        let ts = jiff::Timestamp::from_millisecond(at.unix_millis()).map_err(|_| ScheduleError::BadLocalTime)?;
        Ok(tz.to_datetime(ts).date())
    }
}
