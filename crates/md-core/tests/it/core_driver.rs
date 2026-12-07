//! Owner unit: md-core-driver. R1 ids MOV-004, MOV-005, MOV-034, MOV-039, MOV-040, MOV-049, RWD-19, RWD-20, PRV-008.

use md_attendance::duty::DutySession;
use md_attendance::geofence::Fix;
use md_core::driver::*;
use md_core::ports::{Clock, ClockError};
use md_rewards::rewards::{Period, RewardKind, RewardRule};
use md_types::geometry::{Latitude, LatLon, Longitude, Metres};
use md_types::money::Money;
use md_types::time::Timestamp;

const T0: i64 = 1_700_000_000_000;

fn ts(offset_ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(T0 + offset_ms)
}

struct FixedClock(Result<Timestamp, ClockError>);

impl Clock for FixedClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        self.0.clone()
    }
}

fn point(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).unwrap(), Longitude::from_e7(lon_e7).unwrap())
}

fn fix() -> Fix {
    Fix { at: ts(0), pos: point(245_000_000, 673_000_000), accuracy: Some(Metres::new(10)), is_mock: false, bssid: None }
}

fn on_duty() -> (DutySession, md_attendance::duty::Tap) {
    let tap = live_tap(&FixedClock(Ok(ts(0)))).unwrap();
    let mut d = DutySession::default();
    d.start(tap, fix(), None).unwrap();
    (d, tap)
}

/// While duty is on, the notification is present; when duty stops it is removed.
#[test]
fn mov_004() {
    let (mut d, tap) = on_duty();
    assert_eq!(capture_notification(&d).map(|n| n.kind), Some(CaptureKind::OnDuty));
    d.stop(tap, fix()).unwrap();
    assert_eq!(capture_notification(&d), None);
}

/// The sampler runs as a location-type foreground service started in the tap's own call; it does not start without a visible app.
#[test]
fn mov_005() {
    let (d, tap) = on_duty();
    let s = start_sampler(&d, tap, true).unwrap();
    assert!(s.service_type_location);
    assert_eq!(s.started_by_tap_at, tap.at());
    assert_eq!(start_sampler(&d, tap, false), Err(DriverError::AppNotVisible));
    assert_eq!(start_sampler(&DutySession::default(), tap, true), Err(DriverError::NotOnDuty));
    // the tap's time comes from the injected clock, and a clock failure is an error, not a guess
    assert!(matches!(live_tap(&FixedClock(Err(ClockError::Unavailable))), Err(DriverError::Duty(_))));
}

/// The badge state is neutral when offline or loading.
#[test]
fn mov_034() {
    let (d, _) = on_duty();
    assert_eq!(duty_badge(None, true), Badge::Neutral);
    assert_eq!(duty_badge(Some(&d), false), Badge::Neutral);
    assert_eq!(duty_badge(Some(&d), true), Badge::OnDuty);
    assert_eq!(duty_badge(Some(&DutySession::default()), true), Badge::OffDuty);
}

/// Onboarding asks notifications, then foreground location with activity recognition, then the battery exemption last; refusing any of them never blocks onboarding; background location is requested only if the architecture uses it to restart the sampler.
#[test]
fn mov_039() {
    let mut o = Onboarding::new(false);
    assert_eq!(o.next(), Some(Step::Notifications));
    assert!(o.answer(Step::BatteryExemption, true).is_err(), "out of order is refused");
    for step in [Step::Notifications, Step::ForegroundLocation, Step::BatteryExemption] {
        assert!(o.may_continue());
        assert_eq!(o.next(), Some(step));
        o.answer(step, false).unwrap();
    }
    assert_eq!(o.next(), None);
    assert!(o.may_continue() && !o.granted(Step::Notifications));
    let mut b = Onboarding::new(true);
    let mut seen = Vec::new();
    while let Some(s) = b.next() {
        seen.push(s);
        b.answer(s, true).unwrap();
    }
    assert_eq!(seen, [Step::Notifications, Step::ForegroundLocation, Step::BackgroundLocation, Step::BatteryExemption]);
}

/// While on duty without exemption the request is re-offered; vendor guidance exists for each listed vendor.
#[test]
fn mov_040() {
    for v in Vendor::ALL {
        assert!(!battery_prompt(true, false, v).unwrap().is_empty());
        assert_eq!(battery_prompt(false, false, v), None);
        assert_eq!(battery_prompt(true, true, v), None);
    }
    let keys: std::collections::BTreeSet<_> = Vendor::ALL.iter().map(|v| v.guidance_key()).collect();
    assert_eq!(keys.len(), Vendor::ALL.len(), "each vendor has its own guidance");
}

/// A navigate tap opens the default maps app or the chooser with the destination's coordinates; the product makes no routing call; with no maps app installed the tap is not offered.
#[test]
fn mov_049() {
    let dest = point(245_123_456, -673_000_005);
    assert_eq!(navigate_intent(dest, Platform::Android, true).unwrap(), "geo:24.5123456,-67.3000005?q=24.5123456,-67.3000005");
    assert_eq!(navigate_intent(dest, Platform::Iphone, true).unwrap(), "https://maps.apple.com/?daddr=24.5123456,-67.3000005");
    assert_eq!(navigate_intent(dest, Platform::Android, false), None);
}

/// Each scoring, reward and eligibility rule is returned by the driver's rules query.
#[test]
fn rwd_19() {
    let reward = RewardRule {
        kind: RewardKind::Goal,
        amount: Money::from_minor(500),
        period: Period::new(ts(10_000), ts(20_000)).unwrap(),
        published_at: ts(1_000),
    };
    let rules = [
        PublishedRule { kind: RuleKind::Scoring, key: "rule.score", body: RuleBody::Published { published_at: ts(0) } },
        PublishedRule { kind: RuleKind::Reward, key: "rule.reward", body: RuleBody::Reward(reward) },
        PublishedRule { kind: RuleKind::Eligibility, key: "rule.eligible", body: RuleBody::Published { published_at: ts(0) } },
    ];
    let kinds: Vec<_> = driver_rules(&rules, ts(1_000)).iter().map(|r| r.kind).collect();
    assert_eq!(kinds, [RuleKind::Scoring, RuleKind::Reward, RuleKind::Eligibility]);
    assert_eq!(driver_rules(&rules, ts(999)).len(), 2, "a rule is readable from the moment it is created, not before");
}

/// The daily figure shows gross and net apart from a stored value; a zero-activity day produces no notice.
#[test]
fn rwd_20() {
    let day = DailyFigure { gross_accrued: Money::from_minor(1_500), net_balance: Money::from_minor(900), had_activity: true };
    let n = daily_notice(&day).unwrap();
    assert_eq!((n.gross_accrued, n.net_balance), (day.gross_accrued, day.net_balance));
    assert_ne!(n.gross_accrued, n.net_balance);
    assert_eq!(daily_notice(&DailyFigure { had_activity: false, ..day }), None);
}

/// A notification is present whenever a capture runs; no setting hides it or the app icon.
#[test]
fn prv_008() {
    let (mut d, _) = on_duty();
    assert!(capture_notification(&d).is_some());
    let mut idle = DutySession::default();
    assert_eq!(capture_notification(&idle), None);
    idle.begin_find_session();
    assert_eq!(capture_notification(&idle).map(|n| n.kind), Some(CaptureKind::FindSession));
    idle.end_find_session();
    assert_eq!(capture_notification(&idle), None);
    d.begin_find_session();
    assert!(capture_notification(&d).is_some());
}
