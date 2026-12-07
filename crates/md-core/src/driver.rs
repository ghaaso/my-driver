//! Owner unit: md-core-driver
//! Module `driver` of md-core: the driver-role use cases the phone shell calls: duty notification and sampler start,
//! the duty badge, onboarding order, battery-exemption prompt, navigation hand-off, the rules query and the daily figure.
//! They return plain values; the shell shows or performs them. The driver role never calls `md_sensing::score` (OR-1).

use md_attendance::duty::{DutyError, DutySession, Tap};
use md_attendance::ports::{Clock as AttendanceClock, ClockError as AttendanceClockError};
use md_rewards::rewards::RewardRule;
use md_types::geometry::LatLon;
use md_types::money::Money;
use md_types::time::Timestamp;

use crate::ports::{Clock, ClockError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DriverError {
    #[error("the clock failed: {0}")]
    Clock(ClockError),
    #[error("duty refused: {0}")]
    Duty(DutyError),
    #[error("the sampler starts only from a visible app")]
    AppNotVisible,
    #[error("the sampler starts only while on duty")]
    NotOnDuty,
    #[error("onboarding step {got:?} was answered out of order (next is {expected:?})")]
    OutOfOrder { expected: Option<Step>, got: Step },
}

/// Hands md-core's injected clock to md-attendance, which has its own `Clock` port.
struct ClockBridge<'a, C: Clock>(&'a C);

impl<C: Clock> AttendanceClock for ClockBridge<'_, C> {
    fn now(&self) -> Result<Timestamp, AttendanceClockError> {
        self.0.now().map_err(|e| AttendanceClockError::Refused(e.to_string()))
    }
}

/// The driver's tap, timed by the core's clock (MOV-001).
pub fn live_tap<C: Clock>(clock: &C) -> Result<Tap, DriverError> {
    Tap::now(&ClockBridge(clock)).map_err(DriverError::Duty)
}

/// Why a capture notification is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureKind {
    OnDuty,
    FindSession,
}

/// The persistent notification: always ongoing, with no field that could hide it (PRV-008).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureNotification {
    pub kind: CaptureKind,
}

/// Present exactly while a capture may run (on duty or in a find session); `None` removes it (MOV-004, PRV-008).
pub fn capture_notification(duty: &DutySession) -> Option<CaptureNotification> {
    if duty.open_since().is_some() {
        Some(CaptureNotification { kind: CaptureKind::OnDuty })
    } else if duty.sampling_allowed() {
        Some(CaptureNotification { kind: CaptureKind::FindSession })
    } else {
        None
    }
}

/// The foreground service the shell must start in the tap's own call (MOV-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplerService {
    pub service_type_location: bool,
    pub started_by_tap_at: Timestamp,
}

pub fn start_sampler(duty: &DutySession, tap: Tap, app_visible: bool) -> Result<SamplerService, DriverError> {
    if !app_visible {
        return Err(DriverError::AppNotVisible);
    }
    if duty.open_since().is_none() {
        return Err(DriverError::NotOnDuty);
    }
    Ok(SamplerService { service_type_location: true, started_by_tap_at: tap.at() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    Neutral,
    OnDuty,
    OffDuty,
}

/// `duty` is `None` while loading. Offline or loading shows neutral, never a guessed state (MOV-034).
pub fn duty_badge(duty: Option<&DutySession>, online: bool) -> Badge {
    match duty {
        Some(d) if online => if d.open_since().is_some() { Badge::OnDuty } else { Badge::OffDuty },
        _ => Badge::Neutral,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Notifications,
    /// Foreground location, asked together with activity recognition.
    ForegroundLocation,
    /// Asked only when the architecture uses it to restart the sampler.
    BackgroundLocation,
    BatteryExemption,
}

/// Onboarding asks in a fixed order; a refusal is recorded and never stops the flow (MOV-039).
#[derive(Clone, Debug)]
pub struct Onboarding {
    order: Vec<Step>,
    answers: Vec<(Step, bool)>,
}

impl Onboarding {
    pub fn new(background_restart: bool) -> Self {
        let mut order = vec![Step::Notifications, Step::ForegroundLocation];
        if background_restart {
            order.push(Step::BackgroundLocation);
        }
        order.push(Step::BatteryExemption);
        Self { order, answers: Vec::new() }
    }

    pub fn next(&self) -> Option<Step> {
        self.order.get(self.answers.len()).copied()
    }

    pub fn answer(&mut self, step: Step, granted: bool) -> Result<(), DriverError> {
        let expected = self.next();
        if expected != Some(step) {
            return Err(DriverError::OutOfOrder { expected, got: step });
        }
        self.answers.push((step, granted));
        Ok(())
    }

    pub fn granted(&self, step: Step) -> bool {
        self.answers.iter().any(|&(s, g)| s == step && g)
    }

    /// Whether the driver may go on to the app: always, whatever was refused.
    pub const fn may_continue(&self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Xiaomi,
    Samsung,
    Huawei,
    Oppo,
    Other,
}

impl Vendor {
    pub const ALL: [Vendor; 5] = [Vendor::Xiaomi, Vendor::Samsung, Vendor::Huawei, Vendor::Oppo, Vendor::Other];

    /// Message key of the vendor's guidance text (the shell owns the words).
    pub const fn guidance_key(self) -> &'static str {
        match self {
            Vendor::Xiaomi => "battery.xiaomi.autostart_and_app_lock",
            Vendor::Samsung => "battery.samsung.sleeping_apps",
            Vendor::Huawei => "battery.huawei.app_launch",
            Vendor::Oppo => "battery.oppo.auto_launch",
            Vendor::Other => "battery.generic",
        }
    }
}

/// Re-offered while on duty without the exemption (MOV-040); the guidance key is the vendor's.
pub fn battery_prompt(on_duty: bool, exempt: bool, vendor: Vendor) -> Option<&'static str> {
    (on_duty && !exempt).then(|| vendor.guidance_key())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Android,
    Iphone,
}

fn e7(v: i32) -> String {
    let a = i64::from(v).abs();
    format!("{}{}.{:07}", if v < 0 { "-" } else { "" }, a / 10_000_000, a % 10_000_000)
}

/// The generic map intent for the destination; no routing call is made (MOV-049). `None` when no maps app is installed.
pub fn navigate_intent(dest: LatLon, platform: Platform, maps_app_installed: bool) -> Option<String> {
    if !maps_app_installed {
        return None;
    }
    let ll = format!("{},{}", e7(dest.lat().e7()), e7(dest.lon().e7()));
    Some(match platform {
        Platform::Android => format!("geo:{ll}?q={ll}"),
        Platform::Iphone => format!("https://maps.apple.com/?daddr={ll}"),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    Scoring,
    Reward,
    Eligibility,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleBody {
    Reward(RewardRule),
    Published { published_at: Timestamp },
}

/// One rule that affects the driver's score, rewards or eligibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublishedRule {
    pub kind: RuleKind,
    /// Message key of the rule's text.
    pub key: &'static str,
    pub body: RuleBody,
}

impl PublishedRule {
    fn readable(&self, now: Timestamp) -> bool {
        match self.body {
            RuleBody::Reward(r) => r.readable_by_driver(now),
            RuleBody::Published { published_at } => published_at <= now,
        }
    }
}

/// The driver's rules query: every rule published by `now`, of every kind (RWD-19).
pub fn driver_rules(rules: &[PublishedRule], now: Timestamp) -> Vec<PublishedRule> {
    rules.iter().filter(|r| r.readable(now)).copied().collect()
}

/// One day's stored figure, read from the pay ledger's verdict, not recomputed here (RWD-20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DailyFigure {
    pub gross_accrued: Money,
    pub net_balance: Money,
    pub had_activity: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DailyNotice {
    pub gross_accrued: Money,
    pub net_balance: Money,
}

/// Gross and net shown apart; no notice on a day without activity.
pub fn daily_notice(figure: &DailyFigure) -> Option<DailyNotice> {
    figure.had_activity.then_some(DailyNotice { gross_accrued: figure.gross_accrued, net_balance: figure.net_balance })
}
