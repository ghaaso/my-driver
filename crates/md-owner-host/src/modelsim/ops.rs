//! Owner unit: md-p58-sim
//! The operations of PLAN 4.2 as data. An `Op` is an intent drawn from the seed (which household, which actor by number, which
//! argument, which fault); it holds no state of the run, so a list of ops can lose members (the shrink) and still be played. The
//! executor (`world.rs`) resolves an actor number against the household as it is then and skips an op whose precondition does not hold.

use super::faults::{Fault, FaultRates};
use super::rng::SplitMix64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpKind {
    // ---- pairing
    MakeInvite,
    JoinExtra,
    JoinUsed,
    JoinExpired,
    JoinWrong { tries: u8 },
    ApproveProfiles,
    DeclineProfile,
    NewPhone,
    RevokeOldKey,
    // ---- duty and location
    DutyStart { driver: u8, mock: bool, accuracy: u16 },
    DutyFixes { driver: u8, count: u8, accuracy: u16, mock: bool },
    Stop { driver: u8, minutes: u8 },
    TripTwice { driver: u8 },
    DutyStop,
    PlaceCrossing,
    ForgottenEnd,
    // ---- work
    ChecklistAnswer { driver: u8, step: u8, replay: bool },
    ChecklistFinish { driver: u8 },
    ErrandRequest,
    ErrandMove { driver: u8, forbidden: bool },
    LeaveRequest,
    // ---- money
    PostWages { driver: u8, rupees: u32 },
    SetFloor,
    Payout { driver: u8, rupees: u32, cash: bool },
    ReceiptHash,
    PayoutAnswer,
    EmployerPosts72h,
    ConfirmDeduction { twice: bool, owner: u8 },
    WithdrawDeduction,
    Loan { driver: u8, rupees: u32, instalments: u8 },
    Repay { driver: u8, rupees: u32 },
    RunPay { twice: bool },
    // ---- sync
    OwnerSync { owner: u8 },
    DriverUpload { driver: u8 },
    GoOffline { driver: u8, ops: u8 },
    LateSync { driver: u8 },
    // ---- watchdog and find
    Emergency,
    UrgentGrouping,
    SyncStatus,
    FindOpen,
    DriverFind,
    // ---- isolation
    Isolation,
    // ---- time travel and restarts (the clock ones need the fake server clock)
    Advance { ms: u64 },
    DeviceRestart { target: u8 },
    ServerRestart,
    ClockOffset { target: u8, ms: i32 },
    ClockJump { target: u8, ms: u32 },
}

impl OpKind {
    /// The name the report counts the operation under.
    pub const fn name(self) -> &'static str {
        match self {
            Self::MakeInvite => "make_invite",
            Self::JoinExtra => "join_extra",
            Self::JoinUsed => "join_used",
            Self::JoinExpired => "join_expired",
            Self::JoinWrong { .. } => "join_wrong",
            Self::ApproveProfiles => "approve_profiles",
            Self::DeclineProfile => "decline_profile",
            Self::NewPhone => "new_phone",
            Self::RevokeOldKey => "revoke_old_key",
            Self::DutyStart { .. } => "duty_start",
            Self::DutyFixes { .. } => "duty_fixes",
            Self::Stop { .. } => "stop",
            Self::TripTwice { .. } => "trip_twice",
            Self::DutyStop => "duty_stop",
            Self::PlaceCrossing => "place_crossing",
            Self::ForgottenEnd => "forgotten_end",
            Self::ChecklistAnswer { .. } => "checklist_answer",
            Self::ChecklistFinish { .. } => "checklist_finish",
            Self::ErrandRequest => "errand_request",
            Self::ErrandMove { .. } => "errand_move",
            Self::LeaveRequest => "leave_request",
            Self::PostWages { .. } => "post_wages",
            Self::SetFloor => "set_floor",
            Self::Payout { .. } => "payout",
            Self::ReceiptHash => "receipt_hash",
            Self::PayoutAnswer => "payout_answer",
            Self::EmployerPosts72h => "employer_posts_72h",
            Self::ConfirmDeduction { .. } => "confirm_deduction",
            Self::WithdrawDeduction => "withdraw_deduction",
            Self::Loan { .. } => "loan",
            Self::Repay { .. } => "repay",
            Self::RunPay { .. } => "run_pay",
            Self::OwnerSync { .. } => "owner_sync",
            Self::DriverUpload { .. } => "driver_upload",
            Self::GoOffline { .. } => "go_offline",
            Self::LateSync { .. } => "late_sync",
            Self::Emergency => "emergency",
            Self::UrgentGrouping => "urgent_grouping",
            Self::SyncStatus => "sync_status",
            Self::FindOpen => "find_open",
            Self::DriverFind => "driver_find",
            Self::Isolation => "isolation",
            Self::Advance { .. } => "advance",
            Self::DeviceRestart { .. } => "device_restart",
            Self::ServerRestart => "server_restart",
            Self::ClockOffset { .. } => "clock_offset",
            Self::ClockJump { .. } => "clock_jump",
        }
    }

    /// Every operation name, once (the report lists them all, so one that never ran shows as such).
    pub const ALL_NAMES: &'static [&'static str] = &[
        "make_invite", "join_extra", "join_used", "join_expired", "join_wrong", "approve_profiles", "decline_profile", "new_phone", "revoke_old_key",
        "duty_start", "duty_fixes", "stop", "trip_twice", "duty_stop", "place_crossing", "forgotten_end", "checklist_answer", "checklist_finish",
        "errand_request", "errand_move", "leave_request", "post_wages", "set_floor", "payout", "receipt_hash", "payout_answer", "employer_posts_72h",
        "confirm_deduction", "withdraw_deduction", "loan", "repay", "run_pay", "owner_sync", "driver_upload", "go_offline", "late_sync", "emergency",
        "urgent_grouping", "sync_status", "find_open", "driver_find", "isolation", "advance", "device_restart", "server_restart", "clock_offset", "clock_jump",
    ];
}

/// One drawn operation: which household it is for, what it is, and the fault armed for its first request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Op {
    pub household: u8,
    pub kind: OpKind,
    pub fault: Option<Fault>,
}

type Make = fn(&mut SplitMix64) -> OpKind;

/// What the generator draws, with its weight. The clock operations are drawn only when the run has a fake clock.
const WEIGHTS: &[(u32, Make)] = &[
    (3, |_| OpKind::MakeInvite),
    (4, |_| OpKind::JoinExtra),
    (3, |_| OpKind::JoinUsed),
    (2, |_| OpKind::JoinExpired),
    (3, |r| OpKind::JoinWrong { tries: u8::try_from(r.range(1, 6)).unwrap_or(1) }),
    (4, |_| OpKind::ApproveProfiles),
    (1, |_| OpKind::DeclineProfile),
    (1, |_| OpKind::NewPhone),
    (1, |_| OpKind::RevokeOldKey),
    (7, |r| OpKind::DutyStart { driver: d(r), mock: r.chance(0.2), accuracy: acc(r) }),
    (14, |r| OpKind::DutyFixes { driver: d(r), count: u8::try_from(r.range(1, 8)).unwrap_or(1), accuracy: acc(r), mock: r.chance(0.05) }),
    (5, |r| OpKind::Stop { driver: d(r), minutes: if r.chance(0.5) { 4 } else { 6 } }),
    (2, |r| OpKind::TripTwice { driver: d(r) }),
    (1, |_| OpKind::DutyStop),
    (1, |_| OpKind::PlaceCrossing),
    (1, |_| OpKind::ForgottenEnd),
    (6, |r| OpKind::ChecklistAnswer { driver: d(r), step: u8::try_from(r.range(0, 1)).unwrap_or(0), replay: r.chance(0.25) }),
    (3, |r| OpKind::ChecklistFinish { driver: d(r) }),
    (3, |_| OpKind::ErrandRequest),
    (4, |r| OpKind::ErrandMove { driver: d(r), forbidden: r.chance(0.3) }),
    (1, |_| OpKind::LeaveRequest),
    (6, |r| OpKind::PostWages { driver: d(r), rupees: u32::try_from(r.range(1_000, 60_000)).unwrap_or(1_000) }),
    (1, |_| OpKind::SetFloor),
    (5, |r| OpKind::Payout { driver: d(r), rupees: u32::try_from(r.range(500, 40_000)).unwrap_or(500), cash: r.chance(0.5) }),
    (1, |_| OpKind::ReceiptHash),
    (1, |_| OpKind::PayoutAnswer),
    (1, |_| OpKind::EmployerPosts72h),
    (6, |r| OpKind::ConfirmDeduction { twice: r.chance(0.4), owner: u8::try_from(r.range(0, 1)).unwrap_or(0) }),
    (2, |_| OpKind::WithdrawDeduction),
    (3, |r| OpKind::Loan { driver: d(r), rupees: u32::try_from(r.range(2_000, 30_000)).unwrap_or(2_000), instalments: u8::try_from(r.range(2, 6)).unwrap_or(2) }),
    (3, |r| OpKind::Repay { driver: d(r), rupees: u32::try_from(r.range(500, 8_000)).unwrap_or(500) }),
    (3, |r| OpKind::RunPay { twice: r.chance(0.5) }),
    (9, |r| OpKind::OwnerSync { owner: u8::try_from(r.range(0, 1)).unwrap_or(0) }),
    (9, |r| OpKind::DriverUpload { driver: d(r) }),
    (4, |r| OpKind::GoOffline { driver: d(r), ops: u8::try_from(r.range(1, 8)).unwrap_or(1) }),
    (2, |r| OpKind::LateSync { driver: d(r) }),
    (1, |_| OpKind::Emergency),
    (1, |_| OpKind::UrgentGrouping),
    (3, |_| OpKind::SyncStatus),
    (2, |_| OpKind::FindOpen),
    (1, |_| OpKind::DriverFind),
    (4, |_| OpKind::Isolation),
    (4, |r| OpKind::DeviceRestart { target: r.range(0, 3) as u8 }),
];

/// The time-travel and clock operations: weight and constructor. Not drawn in wall mode (a clock cannot be set there).
const CLOCK_WEIGHTS: &[(u32, Make)] = &[
    (8, |r| OpKind::Advance { ms: [60_000u64, 3_600_000, 90_000_000, 262_800_000, 691_200_000][r.below(5) as usize] }),
    (2, |_| OpKind::ServerRestart),
    (3, |r| OpKind::ClockOffset { target: r.range(0, 3) as u8, ms: [0i32, 30_000, -30_000, 300_000, -300_000, 10_800_000][r.below(6) as usize] }),
    (1, |r| OpKind::ClockJump { target: r.range(0, 3) as u8, ms: 90_000 }),
];

fn d(r: &mut SplitMix64) -> u8 {
    u8::try_from(r.below(3)).unwrap_or(0)
}

fn acc(r: &mut SplitMix64) -> u16 {
    if r.chance(0.1) { 150 } else { u16::try_from(r.range(5, 30)).unwrap_or(10) }
}

/// The operations of seed `seed`: `count` of them for `households` households. The same arguments always give the same list.
pub fn generate(seed: u64, count: usize, households: usize, clock: bool, rates: &FaultRates) -> Vec<Op> {
    let mut rng = SplitMix64::derive(seed, 0x0b5);
    let table: Vec<(u32, Make)> = WEIGHTS.iter().chain(if clock { CLOCK_WEIGHTS.iter() } else { [].iter() }).copied().collect();
    let weights: Vec<u32> = table.iter().map(|(w, _)| *w).collect();
    let mut ops: Vec<Op> = (0..count)
        .map(|_| {
            let household = u8::try_from(rng.below(households.max(1) as u64)).unwrap_or(0);
            let pick = rng.weighted(&weights);
            let kind = table.get(pick).map_or(OpKind::SyncStatus, |(_, make)| make(&mut rng));
            let fault = rates.draw(&mut rng);
            Op { household, kind, fault }
        })
        .collect();
    // One move of 91 days (the phone's archive edge, MOV-036) in one seed of five, late: it ends every session (the refresh token lives 30 days).
    if clock && count >= 10 && rng.chance(0.2) {
        let at = count * 4 / 5;
        if let Some(slot) = ops.get_mut(at) {
            *slot = Op { household: 0, kind: OpKind::Advance { ms: 7_862_400_000 }, fault: None };
        }
    }
    ops
}

/// A household's shape, drawn from the seed (PLAN 4.1): owners 1 (80 %) or 2 (20 %); drivers 1 (30 %), 2 (40 %) or 3 (30 %); vehicles 1 or 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub owners: u8,
    pub drivers: u8,
    pub vehicles: u8,
}

pub fn spec_for(seed: u64, household: usize) -> Spec {
    let mut r = SplitMix64::derive(seed, 0x5bec ^ (household as u64).wrapping_mul(0x9E37));
    let owners = if r.chance(0.8) { 1 } else { 2 };
    let drivers = [1u8, 2, 3][r.weighted(&[30, 40, 30])];
    let vehicles = if r.chance(0.5) { 1 } else { 2 };
    Spec { owners, drivers, vehicles }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_operations() {
        let a = generate(11, 100, 3, true, &FaultRates::PLAN);
        let b = generate(11, 100, 3, true, &FaultRates::PLAN);
        assert_eq!(a, b);
        assert_ne!(a, generate(12, 100, 3, true, &FaultRates::PLAN));
        assert_eq!(a.len(), 100);
    }

    #[test]
    fn wall_mode_draws_no_clock_operation() {
        let ops = generate(3, 4000, 2, false, &FaultRates::PLAN);
        assert!(ops.iter().all(|o| !matches!(o.kind, OpKind::Advance { .. } | OpKind::ServerRestart | OpKind::ClockOffset { .. } | OpKind::ClockJump { .. })));
        let with = generate(3, 4000, 2, true, &FaultRates::PLAN);
        assert!(with.iter().any(|o| matches!(o.kind, OpKind::Advance { .. })));
        assert!(with.iter().all(|o| usize::from(o.household) < 2));
    }

    #[test]
    fn every_name_in_the_list_is_a_kind_and_the_shapes_follow_the_plan() {
        let ops = generate(5, 20_000, 3, true, &FaultRates::PLAN);
        for name in OpKind::ALL_NAMES {
            assert!(ops.iter().any(|o| o.kind.name() == *name), "{name} never drawn");
        }
        let (mut drivers, mut two_owners) = ([0u32; 4], 0u32);
        for h in 0..2000 {
            let s = spec_for(1, h);
            if let Some(n) = drivers.get_mut(usize::from(s.drivers)) {
                *n += 1;
            }
            two_owners += u32::from(s.owners == 2);
            assert!((1..=2).contains(&s.vehicles));
        }
        let pct = |n: u32| f64::from(n) / 20.0;
        assert!((pct(drivers[1]) - 30.0).abs() < 4.0 && (pct(drivers[2]) - 40.0).abs() < 4.0 && (pct(drivers[3]) - 30.0).abs() < 4.0, "{drivers:?}");
        assert!((pct(two_owners) - 20.0).abs() < 4.0, "{two_owners}");
    }
}
