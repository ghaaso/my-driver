use md_notify::grouping::GROUP_WINDOW_MILLIS;
use md_notify::message::Duty;
use md_notify::outbox::{meets_urgent_target, urgent_delay_millis};
use md_notify::tiers::{Kind, Tier};
use md_notify::watchdog::*;
use md_types::geometry::{LatLon, Latitude, Longitude};
use md_types::ids::DeviceId;
use md_types::time::{Minutes, Timestamp};

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;

fn at(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

fn driver() -> DeviceId {
    DeviceId::from_u128(1)
}

/// A "Not received" fixture gives one urgent item to the employer and no ledger change; a record unanswered at 73 hours gives one daily item to the employer and one reminder a day to the driver (posting, voiding and the "no answer after 3 days" face are the ledger's part).
#[test]
fn pay_034() {
    let sent = at(0);
    let window = DEFAULT_ACK_WINDOW;
    assert_eq!(payment_item(PaymentAnswer::NotReceived, sent, at(HOUR), window), Some(Kind::PaymentNotReceived));
    assert_eq!(Kind::PaymentNotReceived.default_tier(), Tier::Urgent);
    assert!(!Kind::PaymentNotReceived.is_flag());
    assert_eq!(payment_item(PaymentAnswer::None, sent, at(72 * HOUR), window), None);
    assert_eq!(payment_item(PaymentAnswer::None, sent, at(73 * HOUR), window), Some(Kind::PaymentUnanswered));
    assert_eq!(Kind::PaymentUnanswered.default_tier(), Tier::Daily);
    assert_eq!(payment_item(PaymentAnswer::Received, sent, at(100 * HOUR), window), None);
    // One reminder a day.
    assert!(!reminder_due(sent, None, at(72 * HOUR), window));
    assert!(reminder_due(sent, None, at(73 * HOUR), window));
    assert!(!reminder_due(sent, Some(at(73 * HOUR)), at(96 * HOUR), window));
    assert!(reminder_due(sent, Some(at(73 * HOUR)), at(97 * HOUR), window));
}

/// A fixture licence expiring in 30 days produces one daily-tier item and on its expiry day one urgent item; a licence already expired at submission is submitted and shown as expired.
#[test]
fn prof_003() {
    let expiry = at(100 * DAY + 5 * HOUR);
    assert_eq!(licence_item_due(expiry, at(70 * DAY + 20 * HOUR)), Some(Kind::LicenceExpiresIn30Days));
    assert_eq!(Kind::LicenceExpiresIn30Days.default_tier(), Tier::Daily);
    assert_eq!(licence_item_due(expiry, at(71 * DAY)), None);
    assert_eq!(licence_item_due(expiry, at(100 * DAY + 1)), Some(Kind::LicenceExpiresToday));
    assert_eq!(Kind::LicenceExpiresToday.default_tier(), Tier::Urgent);
    assert_eq!(licence_status(expiry, at(100 * DAY + 23 * HOUR)), LicenceStatus::Valid);
    assert_eq!(licence_status(expiry, at(101 * DAY)), LicenceStatus::Expired);
    assert_eq!(licence_item_due(expiry, at(101 * DAY)), None);
}

/// A fixture of each item kind lands in its default tier; every fixture flag is in the flag list; an urgent item produces a push, a daily item appears only in that day's digest, a record item produces no notice.
#[test]
fn watch_001() {
    let mut w = Watchdog::default();
    assert_eq!(w.raise(Kind::FailedFaceCheck, driver(), at(10)), Raised::Push);
    assert_eq!(w.raise(Kind::OtherFlag, driver(), at(20)), Raised::Digest);
    assert_eq!(w.raise(Kind::OtherNotice, driver(), at(30)), Raised::Silent);
    let tiers: Vec<Tier> = w.items().iter().map(|i| i.tier).collect();
    assert_eq!(tiers, [Tier::Urgent, Tier::Daily, Tier::Record]);
    assert_eq!(w.flag_list(), [0, 1]);
    assert_eq!(w.pushes().len(), 1);
    let digest = w.digest(at(0), at(DAY));
    assert_eq!(digest.len(), 1);
    assert_eq!(digest[0].kind, Kind::OtherFlag);
    assert!(w.digest(at(DAY), at(2 * DAY)).is_empty());
}

/// Each listed kind's fixture lands urgent; any other flag kind lands daily; after the employer moves a kind to daily, its next item lands daily.
#[test]
fn watch_002() {
    let urgent = [
        Kind::NoDutyStart,
        Kind::HardIntegrityFlag,
        Kind::FailedFaceCheck,
        Kind::DrivingFlag,
        Kind::NoLocation,
        Kind::DutyOverShiftCap,
        Kind::PaymentNotReceived,
        Kind::LicenceExpiresToday,
        Kind::TrafficAffectsTrip,
        Kind::DriverEmergency,
    ];
    let mut w = Watchdog::default();
    for kind in urgent {
        assert_eq!(w.tiers_mut().tier_of(kind), Tier::Urgent, "{kind:?}");
    }
    assert_eq!(w.tiers_mut().tier_of(Kind::SpeedingInferredLimit), Tier::Daily);
    assert_eq!(w.tiers_mut().tier_of(Kind::OtherFlag), Tier::Daily);
    assert_eq!(w.tiers_mut().tier_of(Kind::OtherNotice), Tier::Record);
    w.tiers_mut().move_kind(Kind::DrivingFlag, Tier::Daily);
    assert_eq!(w.raise(Kind::DrivingFlag, driver(), at(0)), Raised::Digest);
    assert_eq!(w.items()[0].tier, Tier::Daily);
}

/// Five speeding flags within 20 minutes give one push showing 5 and five flags in the list; a sixth 31 minutes after the first gives a second push.
#[test]
fn watch_003() {
    // Speeding on an inferred limit is daily by default; the employer moved it to urgent for this fixture.
    let mut w = Watchdog::default();
    w.tiers_mut().move_kind(Kind::SpeedingInferredLimit, Tier::Urgent);
    assert_eq!(w.raise(Kind::SpeedingInferredLimit, driver(), at(0)), Raised::Push);
    for m in [5, 10, 15, 20] {
        assert_eq!(w.raise(Kind::SpeedingInferredLimit, driver(), at(m * MIN)), Raised::Grouped);
    }
    assert_eq!(w.pushes().len(), 1);
    assert_eq!(w.pushes()[0].count, 5);
    assert_eq!(w.flag_list().len(), 5);
    assert_eq!(w.raise(Kind::SpeedingInferredLimit, driver(), at(31 * MIN)), Raised::Push);
    assert_eq!(w.pushes().len(), 2);
    assert_eq!(w.items().len(), 6);
    // The boundary: exactly 30 minutes still joins; another driver never joins.
    assert_eq!(w.raise(Kind::SpeedingInferredLimit, driver(), at(31 * MIN + GROUP_WINDOW_MILLIS)), Raised::Grouped);
    assert_eq!(w.raise(Kind::SpeedingInferredLimit, DeviceId::from_u128(2), at(32 * MIN)), Raised::Push);
}

/// With four fixture Mondays of 40 km, a Monday of 61 km raises one notice and one of 59 km none; a duty start 70 minutes before the shift raises one notice; with fewer than 4 past same weekdays no distance notice is raised; neither creates a flag.
#[test]
fn watch_004() {
    let mondays = [40_000_u64; 4];
    assert!(distance_above_own_pattern(&mondays, 61_000));
    assert!(!distance_above_own_pattern(&mondays, 59_000));
    assert!(!distance_above_own_pattern(&mondays[..3], 61_000));
    // Only the last 4 weeks count; an even median is the mean of the middle two.
    let five = [500_000, 30_000, 40_000, 40_000, 50_000];
    assert!(distance_above_own_pattern(&five, 61_000) && !distance_above_own_pattern(&five, 59_000));
    let (shift_start, shift_end) = (at(8 * HOUR), at(18 * HOUR));
    assert!(duty_outside_shift_window(at(8 * HOUR - 70 * MIN), at(17 * HOUR), shift_start, shift_end));
    assert!(!duty_outside_shift_window(at(8 * HOUR - 60 * MIN), at(19 * HOUR), shift_start, shift_end));
    assert!(duty_outside_shift_window(at(8 * HOUR), at(19 * HOUR + MIN), shift_start, shift_end));
    for kind in [Kind::DistanceAboveOwnPattern, Kind::DutyOutsideShiftWindow] {
        assert_eq!(kind.default_tier(), Tier::Daily);
        assert!(!kind.is_flag());
    }
}

/// The same household data gives the same items and tiers on every device and on the server; the dependency list shows no AI or analytics service (the network capture is an evidence row); a stored item has kind, tier and action.
#[test]
fn watch_005() {
    let run = || {
        let mut w = Watchdog::default();
        w.raise(Kind::DriverEmergency, driver(), at(1));
        w.raise(Kind::PhoneSilent, driver(), at(2));
        w.raise(Kind::OtherNotice, driver(), at(3));
        assert!(w.act(1, Action::DeductionConfirmed));
        assert!(!w.act(9, Action::Opened));
        w.items().to_vec()
    };
    let items = run();
    assert_eq!(items, run());
    assert_eq!((items[1].kind, items[1].tier, items[1].action), (Kind::PhoneSilent, Tier::Daily, Some(Action::DeductionConfirmed)));
    let manifest = include_str!("../../Cargo.toml");
    let deps = manifest.split("[dependencies]").nth(1).and_then(|s| s.split("[dev-dependencies]").next()).unwrap_or_default();
    let names: Vec<&str> = deps.lines().filter_map(|l| l.split('=').next()).map(|n| n.trim().trim_end_matches(".workspace")).filter(|n| !n.is_empty()).collect();
    assert_eq!(names, ["md-types", "thiserror"]);
}

/// The employer's view shows each driver phone's last sync time (the server's last receipt is the sync layer's part); a fixture phone silent for 25 hours over a duty day gives one daily item; one silent 25 hours over a rest day gives none.
#[test]
fn watch_008() {
    let duty_days = [(at(10 * DAY), at(11 * DAY))];
    let last = at(10 * DAY - 2 * HOUR);
    assert!(phone_silent_over_duty_day(last, at(10 * DAY + 23 * HOUR), &duty_days));
    let rest_last = at(12 * DAY);
    assert!(!phone_silent_over_duty_day(rest_last, rest_last.checked_add(Minutes::new(25 * 60)).unwrap(), &duty_days));
    assert!(!phone_silent_over_duty_day(last, at(10 * DAY + 20 * HOUR), &duty_days), "under 24 hours");
    let mut w = Watchdog::default();
    assert_eq!(w.raise(Kind::PhoneSilent, driver(), at(10 * DAY + 23 * HOUR)), Raised::Digest);
}

/// A fixture emergency gives each owner one urgent push with the kind, time, position and call button, within WATCH-006's target; no text field exists; no flag or ledger entry is created; the tap is not offered with duty off.
#[test]
fn watch_009() {
    let owners = [DeviceId::from_u128(10), DeviceId::from_u128(11)];
    let fix = LatLon::new(Latitude::from_e7(311_000_000).unwrap(), Longitude::from_e7(741_000_000).unwrap());
    let alerts = raise_emergency(Duty::On, EmergencyKind::Accident, at(1_000), Some(fix), &owners).unwrap();
    assert_eq!(alerts.len(), 2);
    for (a, owner) in alerts.iter().zip(owners) {
        assert_eq!((a.owner, a.kind, a.at, a.position, a.call_button), (owner, EmergencyKind::Accident, at(1_000), Some(fix), true));
    }
    assert_eq!(raise_emergency(Duty::Off, EmergencyKind::Breakdown, at(0), None, &owners), Err(EmergencyError::OffDuty));
    assert_eq!(Kind::DriverEmergency.default_tier(), Tier::Urgent);
    assert!(!Kind::DriverEmergency.is_flag());
    let mut w = Watchdog::default();
    assert_eq!(w.raise(Kind::DriverEmergency, owners[0], at(1_000)), Raised::Push);
    assert!(w.flag_list().is_empty());
    let delay = urgent_delay_millis(at(1_000), at(31_000)).unwrap();
    assert!(meets_urgent_target(&[delay]));
}
