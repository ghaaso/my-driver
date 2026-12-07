//! Owner unit: md-integrity
//! Clock-trust windows and the drift flag (INT-26), measured against the relay anchor or witness receipt time
//! in place of EMS's `server_time`; time segments and time-gap events (INT-10).

use md_types::time::Timestamp;

const MIN_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MIN_MS;
/// Device time at least this far from the anchor raises the drift flag.
pub const DRIFT_FLAG_MS: i64 = 120_000;
/// How far ahead of the anchor a device time may be and still be trusted.
pub const FORWARD_WINDOW_MS: i64 = 2 * MIN_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Punches: 24 h back.
    Punch,
    /// Pings: 240 h back.
    Ping,
    /// Job GPS: 48 h back.
    JobGps,
}

impl Kind {
    pub const fn back_window_ms(self) -> i64 {
        match self {
            Kind::Punch => 24 * HOUR_MS,
            Kind::Ping => 240 * HOUR_MS,
            Kind::JobGps => 48 * HOUR_MS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockCheck {
    /// Device time minus anchor time, in milliseconds (saturating).
    pub drift_ms: i64,
    /// Inside the trust window. Outside it the time is device-claimed, never re-bucketed.
    pub trusted: bool,
    pub drift_flag: bool,
}

pub fn check(kind: Kind, device_time: Timestamp, anchor_time: Timestamp) -> ClockCheck {
    let drift_ms = device_time.unix_millis().saturating_sub(anchor_time.unix_millis());
    ClockCheck {
        drift_ms,
        trusted: drift_ms <= FORWARD_WINDOW_MS && drift_ms >= kind.back_window_ms().saturating_neg(),
        drift_flag: drift_ms.saturating_abs() >= DRIFT_FLAG_MS,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapReason {
    Reboot,
    ElapsedWentBack,
    GnssDiscontinuity,
}

/// A time-gap event: a new `elapsedRealtime` segment started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeGap {
    pub reason: GapReason,
    pub segment: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeClaim {
    /// The segment has a relay anchor.
    Anchored,
    /// No anchor yet: the time is the device's claim.
    DeviceClaimed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observed {
    pub segment: u32,
    pub claim: TimeClaim,
    pub gap: Option<TimeGap>,
}

/// Follows the device's segments. A segment starts unanchored.
#[derive(Debug, Default)]
pub struct SegmentTracker {
    current: Option<Current>,
    next_segment: u32,
}

#[derive(Debug)]
struct Current {
    boot_id: u64,
    last_elapsed_ms: u64,
    segment: u32,
    anchored: bool,
}

impl SegmentTracker {
    /// Records one reading. A different boot id, a smaller elapsed time or a GNSS discontinuity starts a new
    /// segment and returns the time-gap event.
    pub fn observe(&mut self, boot_id: u64, elapsed_ms: u64, gnss_discontinuity: bool) -> Observed {
        let reason = match &self.current {
            None => None,
            Some(c) if c.boot_id != boot_id => Some(GapReason::Reboot),
            Some(c) if elapsed_ms < c.last_elapsed_ms => Some(GapReason::ElapsedWentBack),
            Some(_) if gnss_discontinuity => Some(GapReason::GnssDiscontinuity),
            Some(_) => None,
        };
        let mut cur = match (self.current.take(), reason) {
            (Some(c), None) => c,
            _ => {
                let segment = self.next_segment;
                self.next_segment = self.next_segment.saturating_add(1);
                Current { boot_id, last_elapsed_ms: elapsed_ms, segment, anchored: false }
            }
        };
        cur.last_elapsed_ms = elapsed_ms;
        let out = Observed {
            segment: cur.segment,
            claim: if cur.anchored { TimeClaim::Anchored } else { TimeClaim::DeviceClaimed },
            gap: reason.map(|reason| TimeGap { reason, segment: cur.segment }),
        };
        self.current = Some(cur);
        out
    }

    /// A relay time anchor arrived: the current segment is anchored from now on.
    pub fn anchor(&mut self) {
        if let Some(c) = self.current.as_mut() {
            c.anchored = true;
        }
    }
}
