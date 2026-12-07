//! Owner unit: md-notify-watchdog
//! Module `watchdog` of md-notify: the ranked owner watchdog (UR-23). Deterministic rules and each driver's own baselines, no cloud service (WATCH-005).
//! Time never comes from a clock in here: every function takes `now` as read from the `Clock` port by the caller.

use md_types::geometry::LatLon;
use md_types::ids::DeviceId;
use md_types::time::{Minutes, Timestamp};

use crate::grouping::{Grouper, Offered};
use crate::message::Duty;
use crate::tiers::{Kind, Tier, Tiers};

const MILLIS_PER_MINUTE: i64 = 60_000;
const MILLIS_PER_HOUR: i64 = 60 * MILLIS_PER_MINUTE;
const MILLIS_PER_DAY: i64 = 24 * MILLIS_PER_HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Opened,
    Dismissed,
    DeductionConfirmed,
}

/// A stored item: kind, tier and the employer's later action (WATCH-005).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    pub tier: Tier,
    pub driver: DeviceId,
    pub at: Timestamp,
    pub action: Option<Action>,
}

#[derive(Debug, Default)]
pub struct Watchdog {
    tiers: Tiers,
    items: Vec<Item>,
    grouper: Grouper,
    flags: Vec<usize>,
}

impl Watchdog {
    pub fn tiers_mut(&mut self) -> &mut Tiers {
        &mut self.tiers
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Indexes into `items()` of every flag, whatever its tier (UR-10).
    pub fn flag_list(&self) -> &[usize] {
        &self.flags
    }

    pub fn pushes(&self) -> &[crate::grouping::Push] {
        self.grouper.pushes()
    }

    /// Records an item in the tier its kind has now. An urgent item goes to the grouper (a push leaves only when it starts a group);
    /// a daily item only shows in `digest`; a record item makes no notice.
    pub fn raise(&mut self, kind: Kind, driver: DeviceId, at: Timestamp) -> Raised {
        let tier = self.tiers.tier_of(kind);
        self.items.push(Item { kind, tier, driver, at, action: None });
        if kind.is_flag() {
            self.flags.push(self.items.len() - 1);
        }
        match tier {
            Tier::Urgent => match self.grouper.offer(kind, driver, at) {
                Offered::NewPush(_) => Raised::Push,
                Offered::Joined(_) => Raised::Grouped,
            },
            Tier::Daily => Raised::Digest,
            Tier::Record => Raised::Silent,
        }
    }

    /// The employer's later action on a stored item; `false` if there is no such item.
    pub fn act(&mut self, index: usize, action: Action) -> bool {
        self.items.get_mut(index).map(|i| i.action = Some(action)).is_some()
    }

    /// The daily-tier items raised in `[from, to)`: the day's "needs attention" digest.
    pub fn digest(&self, from: Timestamp, to: Timestamp) -> Vec<&Item> {
        self.items.iter().filter(|i| i.tier == Tier::Daily && i.at >= from && i.at < to).collect()
    }
}

/// What `Watchdog::raise` did with the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raised {
    /// A push leaves for the employer.
    Push,
    /// Counted in an earlier push (WATCH-003).
    Grouped,
    /// Only in the daily digest.
    Digest,
    /// In the app, no notice.
    Silent,
}

fn median_x2(sorted: &[u64]) -> u64 {
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2].saturating_mul(2)
    } else {
        sorted[n / 2 - 1].saturating_add(sorted[n / 2])
    }
}

/// WATCH-004: the day's distance is more than 1.5 times the median of the same weekday over the last 4 weeks.
/// `past_same_weekday` are the earlier same weekdays, oldest first (in metres); fewer than 4 raise nothing.
pub fn distance_above_own_pattern(past_same_weekday: &[u64], today: u64) -> bool {
    let Some(last4) = past_same_weekday.len().checked_sub(4).map(|s| &past_same_weekday[s..]) else {
        return false;
    };
    let mut sorted = last4.to_vec();
    sorted.sort_unstable();
    // today > 1.5 * median, with the median doubled to stay in integers: 4 * today > 3 * (2 * median).
    u128::from(today) * 4 > u128::from(median_x2(&sorted)) * 3
}

/// WATCH-004: a duty start or end more than 1 hour outside the shift window.
pub fn duty_outside_shift_window(duty_start: Timestamp, duty_end: Timestamp, shift_start: Timestamp, shift_end: Timestamp) -> bool {
    let outside = |t: Timestamp| {
        t.unix_millis().saturating_add(MILLIS_PER_HOUR) < shift_start.unix_millis()
            || t.unix_millis() > shift_end.unix_millis().saturating_add(MILLIS_PER_HOUR)
    };
    outside(duty_start) || outside(duty_end)
}

/// WATCH-008 (D-44): silent for 24 hours or more that include a scheduled duty day. `duty_days` are `[start, end)` spans.
pub fn phone_silent_over_duty_day(last_sync: Timestamp, now: Timestamp, duty_days: &[(Timestamp, Timestamp)]) -> bool {
    let silent = now.unix_millis().saturating_sub(last_sync.unix_millis()) >= MILLIS_PER_DAY;
    silent && duty_days.iter().any(|&(s, e)| s < now && e > last_sync)
}

/// PROF-003: where a licence stands. An expired licence is shown as expired; setup never refuses it (D-28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicenceStatus {
    Valid,
    Expired,
}

fn day_of(t: Timestamp) -> i64 {
    t.unix_millis().div_euclid(MILLIS_PER_DAY)
}

pub fn licence_status(expiry: Timestamp, now: Timestamp) -> LicenceStatus {
    if day_of(expiry) < day_of(now) { LicenceStatus::Expired } else { LicenceStatus::Valid }
}

/// PROF-003: the item due today: daily 30 days before expiry, urgent on the day, none otherwise.
pub fn licence_item_due(expiry: Timestamp, now: Timestamp) -> Option<Kind> {
    match day_of(expiry) - day_of(now) {
        30 => Some(Kind::LicenceExpiresIn30Days),
        0 => Some(Kind::LicenceExpiresToday),
        _ => None,
    }
}

/// How the other party answered a payment record (RL-27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentAnswer {
    Received,
    NotReceived,
    None,
}

/// The employer's acknowledgement window default (OA-7).
pub const DEFAULT_ACK_WINDOW: Minutes = Minutes::new(72 * 60);

/// PAY-034: "Not received" is urgent at once; no answer past the window is daily. Neither posts or reverses anything: the result is a notice only.
pub fn payment_item(answer: PaymentAnswer, recorded_at: Timestamp, now: Timestamp, window: Minutes) -> Option<Kind> {
    match answer {
        PaymentAnswer::NotReceived => Some(Kind::PaymentNotReceived),
        PaymentAnswer::None if past_window(recorded_at, now, window) => Some(Kind::PaymentUnanswered),
        PaymentAnswer::None | PaymentAnswer::Received => None,
    }
}

fn past_window(recorded_at: Timestamp, now: Timestamp, window: Minutes) -> bool {
    now.unix_millis().saturating_sub(recorded_at.unix_millis()) > i64::from(window.get()) * MILLIS_PER_MINUTE
}

/// PAY-034: the other party is reminded once a day while a record past the window is unanswered.
pub fn reminder_due(recorded_at: Timestamp, last_reminder: Option<Timestamp>, now: Timestamp, window: Minutes) -> bool {
    past_window(recorded_at, now, window)
        && last_reminder.is_none_or(|r| now.unix_millis().saturating_sub(r.unix_millis()) >= MILLIS_PER_DAY)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmergencyKind {
    Accident,
    Breakdown,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EmergencyError {
    #[error("an emergency can only be raised on duty")]
    OffDuty,
}

/// What each owner gets: no text field exists (WATCH-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmergencyAlert {
    pub owner: DeviceId,
    pub kind: EmergencyKind,
    pub at: Timestamp,
    pub position: Option<LatLon>,
    /// The one-tap call (PROF-004).
    pub call_button: bool,
}

/// One urgent alert per owner of the household; refused with duty off. It is a notice, never a flag or a ledger entry.
pub fn raise_emergency(
    duty: Duty,
    kind: EmergencyKind,
    at: Timestamp,
    position: Option<LatLon>,
    owners: &[DeviceId],
) -> Result<Vec<EmergencyAlert>, EmergencyError> {
    if duty == Duty::Off {
        return Err(EmergencyError::OffDuty);
    }
    Ok(owners.iter().map(|&owner| EmergencyAlert { owner, kind, at, position, call_button: true }).collect())
}
