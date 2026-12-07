//! Owner unit: md-face
//! Module `retention` of md-face: retention data for check records and evidence photos (FACE-11, FACE-12).

use crate::records::FaceSettings;
use md_types::time::{Minutes, Timestamp};

pub const RECORD_DAYS_ON_PHONE: u32 = 90;
pub const EVIDENCE_DAYS_AFTER_FLAG_CLOSE: u32 = 30;

fn after_days(start: Timestamp, days: u32) -> Option<Timestamp> {
    start.checked_add(Minutes::new(days.checked_mul(24 * 60)?)).ok()
}

/// A record leaves the phone only at 90 days and only after the server confirmed it (never purged).
pub fn record_may_leave_phone(recorded_at: Timestamp, now: Timestamp, server_confirmed: bool) -> bool {
    server_confirmed && after_days(recorded_at, RECORD_DAYS_ON_PHONE).is_some_and(|due| now >= due)
}

/// An evidence photo exists only for a flagged check, with evidence photos enabled and the driver's up-front consent.
pub fn evidence_photo_allowed(settings: &FaceSettings, driver_consented: bool, check_flagged: bool) -> bool {
    check_flagged && settings.evidence_photos && driver_consented
}

/// When the photo must be gone: 30 days after the flag closed.
pub fn evidence_delete_at(flag_closed_at: Timestamp) -> Option<Timestamp> {
    after_days(flag_closed_at, EVIDENCE_DAYS_AFTER_FLAG_CLOSE)
}
