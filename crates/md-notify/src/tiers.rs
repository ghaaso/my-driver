//! Owner unit: md-notify-watchdog
//! Module `tiers` of md-notify: the three watchdog tiers, the item kinds and the default tier of each (WATCH-001, WATCH-002).

use std::collections::BTreeMap;

/// Urgent: pushed at once. Daily: in the daily digest only. Record: in the app, no notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Urgent,
    Daily,
    Record,
}

/// What an item is about. Stored with each item so a learned ranking can be added later (WATCH-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    NoDutyStart,
    HardIntegrityFlag,
    FailedFaceCheck,
    DrivingFlag,
    /// A speeding flag on an inferred limit (OA-11): daily, not urgent.
    SpeedingInferredLimit,
    NoLocation,
    DutyOverShiftCap,
    PaymentNotReceived,
    LicenceExpiresToday,
    LicenceExpiresIn30Days,
    PaymentUnanswered,
    TrafficAffectsTrip,
    DriverEmergency,
    /// Any other flag kind: daily.
    OtherFlag,
    DistanceAboveOwnPattern,
    DutyOutsideShiftWindow,
    PhoneSilent,
    /// Any other notice: record.
    OtherNotice,
}

impl Kind {
    /// Whether the item is also a flag in the employer's flag list (UR-10). Notices and the emergency are not flags.
    pub const fn is_flag(self) -> bool {
        matches!(
            self,
            Kind::HardIntegrityFlag
                | Kind::FailedFaceCheck
                | Kind::DrivingFlag
                | Kind::SpeedingInferredLimit
                | Kind::NoLocation
                | Kind::DutyOverShiftCap
                | Kind::NoDutyStart
                | Kind::OtherFlag
        )
    }

    /// The default tier of the kind (WATCH-002).
    pub const fn default_tier(self) -> Tier {
        match self {
            Kind::NoDutyStart
            | Kind::HardIntegrityFlag
            | Kind::FailedFaceCheck
            | Kind::DrivingFlag
            | Kind::NoLocation
            | Kind::DutyOverShiftCap
            | Kind::PaymentNotReceived
            | Kind::LicenceExpiresToday
            | Kind::TrafficAffectsTrip
            | Kind::DriverEmergency => Tier::Urgent,
            Kind::SpeedingInferredLimit
            | Kind::OtherFlag
            | Kind::LicenceExpiresIn30Days
            | Kind::PaymentUnanswered
            | Kind::DistanceAboveOwnPattern
            | Kind::DutyOutsideShiftWindow
            | Kind::PhoneSilent => Tier::Daily,
            Kind::OtherNotice => Tier::Record,
        }
    }
}

/// The employer's tier table: the defaults, with the employer's moves on top.
#[derive(Clone, Debug, Default)]
pub struct Tiers(BTreeMap<Kind, Tier>);

impl Tiers {
    /// The employer moves a kind to another tier; later items of the kind land there.
    pub fn move_kind(&mut self, kind: Kind, tier: Tier) {
        self.0.insert(kind, tier);
    }

    pub fn tier_of(&self, kind: Kind) -> Tier {
        self.0.get(&kind).copied().unwrap_or_else(|| kind.default_tier())
    }
}
