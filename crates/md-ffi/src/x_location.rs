//! Owner unit: md-x-core-location
//! Exports of the location actions of md-core (`md_core::x_location`) on `Session`: the duty event fix, the parked fix, the
//! find record, a harsh-driving event and the emergency, each written the way `write_duty_started` is (build and sign with the
//! shell's key store, apply through the session so an upload is queued), and the reader of the server's find notice. The few helpers and the session's core it needs are `pub(crate)` in `bindings`. Everything from the shell is
//! untrusted: ids are 16 bytes, positions are range-checked, codes are bounded.

use md_core::x_location::{self as loc, EmergencyKind, FindNotice};
use md_location::clean::Fix;
use md_location::x_record_kinds::{FindRecord, FixData};
use md_sensing::harsh::{HarshEvent, HarshKind, HarshLevel};
use md_types::ids::EventId;

use std::sync::Arc;

use md_records::envelope::TimeFields;
use md_types::geometry::{Latitude, Longitude};
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiTimes, Session, actor, bad, core_err, id128, lock};
use crate::bridge::{FfiPosition, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

/// One position reading as the shell reports it; `provider` is 0 gps, 1 network, 2 fused, 3 other.
#[derive(uniffi::Record)]
pub struct FfiFixData {
    pub at_unix_ms: i64,
    pub position: FfiPosition,
    pub accuracy_m: u32,
    pub is_mock: bool,
    pub provider: u8,
    /// The phone's monotonic time of the fix.
    pub elapsed_ms: u64,
}

/// What the server told this phone about the employer's find session; `session` is 16 bytes (empty for a close).
#[derive(uniffi::Record)]
pub struct FfiFindNotice {
    pub open: bool,
    pub session: Vec<u8>,
}

/// Reads an outbox notice (its tier and body) as a find signal; `None` for any other notice.
#[uniffi::export]
pub fn location_find_notice(tier: String, body: String) -> Option<FfiFindNotice> {
    FindNotice::parse(&tier, &body).map(|n| match n {
        FindNotice::Open { session } => FfiFindNotice { open: true, session: session.as_u128().to_be_bytes().to_vec() },
        FindNotice::Closed => FfiFindNotice { open: false, session: Vec::new() },
    })
}

fn fix_of(f: &FfiFixData) -> Result<Fix, FfiError> {
    if f.provider > 3 {
        return Err(bad("an unknown provider"));
    }
    Latitude::from_e7(f.position.lat_e7).map_err(bad)?;
    Longitude::from_e7(f.position.lon_e7).map_err(bad)?;
    let data = FixData { at: Timestamp::from_unix_millis(f.at_unix_ms), lat_e7: f.position.lat_e7, lon_e7: f.position.lon_e7, accuracy_m: f.accuracy_m, is_mock: f.is_mock, provider: f.provider };
    loc::clean_fix(&data, f.elapsed_ms).map_err(core_err)
}

fn times_of(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id)?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

/// The most fixes one call carries (a find session keeps at most `MAX_FIND_FIXES`, a trail window a few hundred).
const MAX_FIXES: usize = 2_000;

#[uniffi::export]
impl Session {
    /// Driver: the event fix of a duty start or stop (MOV-001), with its accuracy, the mock flag and the optional 6-byte BSSID.
    pub fn write_duty_event(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, fix: FfiFixData, bssid: Option<Vec<u8>>) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, fix) = (actor(&actor_of)?, times_of(&times)?, fix_of(&fix)?);
            let bssid = bssid.map(|b| <[u8; 6]>::try_from(b.as_slice()).map_err(|_| bad("a BSSID is 6 bytes"))).transpose()?;
            let bytes = loc::duty_event(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, &fix, bssid).map_err(core_err)?;
            self.apply(bytes)
        })
    }

    /// Driver: at a trip's last stop, the best fix of the stop's first three minutes is saved with the optional 32-byte photo
    /// content id (FIND-006); `false` when the stop has no usable fix and nothing was written.
    #[allow(clippy::too_many_arguments)]
    pub fn write_parked_fix(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, trip: Vec<u8>, trail: Vec<FfiFixData>, stop_start_elapsed_ms: u64, photo: Option<Vec<u8>>) -> Result<bool, FfiError> {
        guard(|| {
            if trail.len() > MAX_FIXES {
                return Err(bad("too many fixes"));
            }
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let trip = EventId::from_u128(id128(&trip)?);
            let photo = photo.map(|p| <[u8; 32]>::try_from(p.as_slice()).map_err(|_| bad("a content id is 32 bytes"))).transpose()?;
            let trail = trail.iter().map(fix_of).collect::<Result<Vec<_>, _>>()?;
            let built = loc::parked_fix(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, trip, &trail, stop_start_elapsed_ms, photo).map_err(core_err)?;
            built.map_or(Ok(false), |bytes| self.apply(bytes))
        })
    }

    /// Driver: the fixes of one closed find session as one record (FIND-003).
    pub fn write_find_record(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, session: Vec<u8>, fixes: Vec<FfiFixData>) -> Result<bool, FfiError> {
        guard(|| {
            if fixes.len() > MAX_FIXES {
                return Err(bad("too many fixes"));
            }
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let fixes = fixes.iter().map(|f| fix_of(f).map(|f| loc::fix_data(&f))).collect::<Result<Vec<_>, _>>()?;
            let record = FindRecord { session: EventId::from_u128(id128(&session)?), fixes };
            let bytes = loc::find_record(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, &record).map_err(core_err)?;
            self.apply(bytes)
        })
    }

    /// Driver: a harsh-driving event with its trip and place (DRIVE-001); `kind` 0 acceleration, 1 braking, 2 cornering.
    #[allow(clippy::too_many_arguments)]
    pub fn write_harsh_driving(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, trip: Vec<u8>, kind: u8, peak_mg: u32, duration_ms: u32, fix: FfiFixData) -> Result<bool, FfiError> {
        guard(|| {
            let kind = match kind {
                0 => HarshKind::Acceleration,
                1 => HarshKind::Braking,
                2 => HarshKind::Cornering,
                _ => return Err(bad("an unknown harsh-driving kind")),
            };
            let (a, times, fix) = (actor(&actor_of)?, times_of(&times)?, fix_of(&fix)?);
            let event = HarshEvent { kind, level: HarshLevel::Harsh, start: fix.captured_at, duration_ms, peak_mg };
            let trip = EventId::from_u128(id128(&trip)?);
            let bytes = loc::harsh_driving(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, trip, &event, &fix).map_err(core_err)?;
            self.apply(bytes)
        })
    }

    /// Driver: the one-tap emergency, only on duty (`on_duty`), with the latest fix; `kind` 0 accident, 1 breakdown, 2 other.
    /// Refused off duty: nothing is signed or appended (WATCH-009).
    pub fn write_emergency(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, on_duty: bool, kind: u8, latest: Option<FfiFixData>) -> Result<bool, FfiError> {
        guard(|| {
            let kind = match kind {
                0 => EmergencyKind::Accident,
                1 => EmergencyKind::Breakdown,
                2 => EmergencyKind::Other,
                _ => return Err(bad("an unknown emergency kind")),
            };
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let latest = latest.as_ref().map(fix_of).transpose()?;
            let bytes = loc::emergency(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, on_duty, kind, latest.as_ref()).map_err(core_err)?;
            self.apply(bytes)
        })
    }
}
