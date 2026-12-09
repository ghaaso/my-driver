//! Owner unit: md-x-core-location
//! Module `x_location` of md-core: the phone's use of md-location. `Tracker` runs the sampler (MOV-006 as changed by OA-11: a
//! request every second, a trail fix about every five seconds), holds the find session the server announced (FIND-002, FIND-003)
//! and the latest fix. The writers below build the five location kinds of md-x-record-kinds-2, check the role before anything
//! is signed (a driver device only: this is the driver's own evidence), sign through `SecureKeyStore` and apply through
//! `HouseholdStore::apply`. The kinds are flat structs; `fix_data` and `clean_fix` convert the domain fix to and from them.

use md_location::clean::{Fix, Provider};
use md_location::sampler::{Context, Sampler, SamplerState, FIND_MAX_MS, TRAIL_INTERVAL_MS};
use md_location::x_record_kinds::{EmergencyEvent, FindRecord, FixData, HarshDriving, LocationEvent, ParkedFix};
use md_maps::geometry::TraceFix;
use md_maps::parked::parked_fix as best_parked_fix;
use md_records::cbor::CborError;
use md_records::chain::GENESIS;
use md_records::envelope::{Envelope, EnvelopeError, Fix as Place, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_sensing::harsh::{HarshEvent, HarshKind};
use md_types::geometry::{GeoError, LatLon, Latitude, Longitude, Metres};
use md_types::ids::{EventId, RecordId, Seq};

use crate::ports::{Clock, ClockError, LocationSource, LocationSourceError, SecureKeyStore, SecureKeyStoreError};
use crate::session::SessionError;
use crate::store::{Committed, HouseholdStore};
use crate::x_records::{Actor, DeviceRole};

/// The most fixes one find session keeps (15 minutes at one fix every 5 s is 180).
pub const MAX_FIND_FIXES: usize = 400;
/// The trail the tracker holds in memory; older fixes are dropped (the sealed chunks of md-location keep the long trail).
pub const MAX_TRAIL: usize = 2_000;
/// Tier of the outbox notice that carries a find signal.
pub const FIND_TIER: &str = "find";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LocationError {
    #[error("a {0:?} device may not write this record")]
    RoleRefused(DeviceRole),
    #[error("an emergency is written only while on duty; nothing was appended")]
    NotOnDuty,
    #[error("no fix has been taken yet")]
    NoFix,
    #[error("the position is outside the globe: {0}")]
    Geo(GeoError),
    #[error("the location source failed: {0}")]
    Source(LocationSourceError),
    #[error("the clock failed: {0}")]
    Clock(ClockError),
    #[error("the key store refused: {0}")]
    Key(SecureKeyStoreError),
    #[error("the record is invalid: {0}")]
    Envelope(EnvelopeError),
    #[error("the record could not be encoded: {0}")]
    Cbor(CborError),
    #[error("the log refused: {0}")]
    Log(Box<SessionError>),
    #[error("the device's last record {0:?} is missing from the store")]
    MissingLast(RecordId),
}

fn log(e: SessionError) -> LocationError {
    LocationError::Log(Box::new(e))
}

/// Domain fix to the flat kind's fix (the signals the kind does not hold are dropped).
pub fn fix_data(f: &Fix) -> FixData {
    let provider = match f.provider {
        Provider::Gps => 0,
        Provider::Network => 1,
        Provider::Fused => 2,
        Provider::Other => 3,
    };
    FixData {
        at: f.captured_at,
        lat_e7: f.position.lat().e7(),
        lon_e7: f.position.lon().e7(),
        accuracy_m: f.accuracy.get(),
        is_mock: f.is_mock,
        provider,
    }
}

/// The flat kind's fix back to the domain fix; `elapsed_ms` is the phone's monotonic time of the fix (not in the kind).
pub fn clean_fix(d: &FixData, elapsed_ms: u64) -> Result<Fix, LocationError> {
    let position = LatLon::new(Latitude::from_e7(d.lat_e7).map_err(LocationError::Geo)?, Longitude::from_e7(d.lon_e7).map_err(LocationError::Geo)?);
    let provider = match d.provider {
        0 => Provider::Gps,
        1 => Provider::Network,
        2 => Provider::Fused,
        _ => Provider::Other,
    };
    Ok(Fix {
        captured_at: d.at,
        received_at: d.at,
        elapsed_ms,
        position,
        accuracy: Metres::new(d.accuracy_m),
        provider,
        speed_cm_s: None,
        speed_accuracy_cm_s: None,
        is_mock: d.is_mock,
        age_ms: 0,
        clock_discontinuities: 0,
        gnss: None,
        integrity_level: None,
    })
}

/// What the server tells the driver phone about the employer's find session (an outbox notice of tier `find`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindNotice {
    Open { session: EventId },
    Closed,
}

impl FindNotice {
    /// The notice body: `open <32 hex digits>` or `closed`.
    pub fn body(&self) -> String {
        match self {
            FindNotice::Open { session } => format!("open {:032x}", session.as_u128()),
            FindNotice::Closed => "closed".to_owned(),
        }
    }

    /// Reads an outbox notice; anything else (another tier, a bad body) is `None`. The body is untrusted.
    pub fn parse(tier: &str, body: &str) -> Option<Self> {
        if tier != FIND_TIER {
            return None;
        }
        if body == "closed" {
            return Some(FindNotice::Closed);
        }
        let hex = body.strip_prefix("open ")?;
        if hex.len() != 32 {
            return None;
        }
        u128::from_str_radix(hex, 16).ok().map(|n| FindNotice::Open { session: EventId::from_u128(n) })
    }
}

struct FindSession {
    id: EventId,
    since_ms: u64,
    fixes: Vec<FixData>,
}

/// What one `step` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing is to be sampled (off duty, no find session).
    Idle,
    /// The request interval has not passed.
    Waiting,
    /// The source was asked once; `kept` says the fix went into the stored trail.
    Polled { got: bool, kept: bool },
}

/// The phone's location state: sampler, trail, latest fix and the open find session.
pub struct Tracker {
    sampler: Sampler,
    last_poll_ms: Option<u64>,
    last_kept_ms: Option<u64>,
    trail: Vec<Fix>,
    latest: Option<Fix>,
    find: Option<FindSession>,
}

impl Tracker {
    pub fn new(state: SamplerState) -> Self {
        Self { sampler: Sampler::new(state), last_poll_ms: None, last_kept_ms: None, trail: Vec::new(), latest: None, find: None }
    }

    /// Asks the source when the sampler's request interval has passed and files the fix. `elapsed_ms` is the monotonic clock.
    pub fn step<L: LocationSource, C: Clock>(&mut self, on_duty: bool, watching_live: bool, elapsed_ms: u64, source: &L, clock: &C) -> Result<Step, LocationError> {
        let ctx = Context { on_duty, employer_watching_live: watching_live, find_open_since_ms: self.find.as_ref().map(|f| f.since_ms) };
        let Some(request) = self.sampler.request(ctx, elapsed_ms) else { return Ok(Step::Idle) };
        if self.last_poll_ms.is_some_and(|l| elapsed_ms.saturating_sub(l) < request.interval_ms) {
            return Ok(Step::Waiting);
        }
        self.last_poll_ms = Some(elapsed_ms);
        let Some(reading) = source.poll().map_err(LocationError::Source)? else { return Ok(Step::Polled { got: false, kept: false }) };
        let received_at = clock.now().map_err(LocationError::Clock)?;
        let fix = Fix {
            captured_at: reading.at,
            received_at,
            elapsed_ms,
            position: reading.position,
            accuracy: reading.accuracy,
            provider: Provider::Other,
            speed_cm_s: None,
            speed_accuracy_cm_s: None,
            is_mock: false,
            age_ms: 0,
            clock_discontinuities: 0,
            gnss: None,
            integrity_level: None,
        };
        self.sampler.on_fix(&fix);
        self.latest = Some(fix);
        if let Some(find) = &mut self.find
            && find.fixes.len() < MAX_FIND_FIXES
        {
            find.fixes.push(fix_data(&fix));
        }
        let kept = self.last_kept_ms.is_none_or(|k| elapsed_ms.saturating_sub(k) >= TRAIL_INTERVAL_MS);
        if kept {
            self.last_kept_ms = Some(elapsed_ms);
            if self.trail.len() >= MAX_TRAIL {
                self.trail.remove(0);
            }
            self.trail.push(fix);
        }
        Ok(Step::Polled { got: true, kept })
    }

    pub fn trail(&self) -> &[Fix] {
        &self.trail
    }

    pub fn latest(&self) -> Option<&Fix> {
        self.latest.as_ref()
    }

    pub fn sampler_mut(&mut self) -> &mut Sampler {
        &mut self.sampler
    }

    pub fn find_open(&self) -> bool {
        self.find.is_some()
    }

    /// A find notice from the server's outbox. An open one starts the session at `elapsed_ms` (feeding the sampler's
    /// `find_open_since_ms`); a repeated open keeps the first. A closed one ends it and returns the one record of its fixes.
    pub fn on_find_notice(&mut self, notice: FindNotice, elapsed_ms: u64) -> Option<FindRecord> {
        match notice {
            FindNotice::Open { session } => {
                if self.find.is_none() {
                    self.find = Some(FindSession { id: session, since_ms: elapsed_ms, fixes: Vec::new() });
                }
                None
            }
            FindNotice::Closed => self.find.take().map(|f| FindRecord { session: f.id, fixes: f.fixes }),
        }
    }

    /// A find session ends by itself after 15 minutes (FIND-002); the phone then writes the same record.
    pub fn expire_find(&mut self, elapsed_ms: u64) -> Option<FindRecord> {
        if self.find.as_ref().is_some_and(|f| elapsed_ms.saturating_sub(f.since_ms) >= FIND_MAX_MS) {
            return self.on_find_notice(FindNotice::Closed, elapsed_ms);
        }
        None
    }
}

/// Builds, signs and encodes the next record of this device's chain; nothing is written.
fn seal<S: Store, K: SecureKeyStore, R: RecordKind>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, place: Option<Place>, kind: &R) -> Result<Vec<u8>, LocationError> {
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| log(SessionError::Store(e)))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| log(SessionError::Store(e)))?.ok_or(LocationError::MissingLast(id))?;
            let prev = Envelope::decode(&bytes).map_err(LocationError::Envelope)?;
            (Seq::new(last.get() + 1), prev.hash().map_err(LocationError::Cbor)?, prev.lamport + 1)
        }
    };
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, place, None, kind)
        .map_err(LocationError::Envelope)?;
    env.signature = keys.sign(&env.signing_bytes().map_err(LocationError::Cbor)?, false).map_err(LocationError::Key)?;
    env.encode().map_err(LocationError::Cbor)
}

/// These are the driver's own evidence: an owner device is refused before anything is signed (deny by default).
fn driver_only(a: &Actor) -> Result<(), LocationError> {
    if a.role == DeviceRole::Driver { Ok(()) } else { Err(LocationError::RoleRefused(a.role)) }
}

fn place_of(f: &FixData) -> Option<Place> {
    let position = LatLon::new(Latitude::from_e7(f.lat_e7).ok()?, Longitude::from_e7(f.lon_e7).ok()?);
    Some(Place { position, accuracy: Metres::new(f.accuracy_m) })
}

/// Role rule, then build and sign; nothing is written. The phone applies the bytes through its session (so an upload is queued),
/// or with `commit` where there is no session.
fn built<S: Store, K: SecureKeyStore, R: RecordKind>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, place: Option<&FixData>, kind: &R) -> Result<Vec<u8>, LocationError> {
    driver_only(a)?;
    seal(a, store, keys, times, place.and_then(place_of), kind)
}

/// Applies bytes built by this module to the local log.
pub fn commit<S: Store>(store: &HouseholdStore<S>, bytes: &[u8]) -> Result<Committed, LocationError> {
    store.apply(bytes).map_err(log)
}

/// MOV-001: the event fix of a duty start or stop, with its accuracy and the mock flag (and the connected BSSID).
pub fn duty_event<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, fix: &Fix, bssid: Option<[u8; 6]>) -> Result<Vec<u8>, LocationError> {
    let data = fix_data(fix);
    built(a, store, keys, times, Some(&data), &LocationEvent { fix: data, bssid })
}

/// OA-5, FIND-006: at a trip's last stop the best fix of the stop's first three minutes is saved, with the sign photo's content
/// id when one was taken. `None` (nothing written) when the stop has no usable fix.
#[allow(clippy::too_many_arguments)]
pub fn parked_fix<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    trip: EventId,
    trail: &[Fix],
    stop_start_elapsed_ms: u64,
    photo: Option<[u8; 32]>,
) -> Result<Option<Vec<u8>>, LocationError> {
    driver_only(a)?;
    let trace: Vec<TraceFix> = trail
        .iter()
        .map(|f| TraceFix { pos: f.position, accuracy: f.accuracy, elapsed_ms: i64::try_from(f.elapsed_ms).unwrap_or(i64::MAX), speed_mps: None, mock: f.is_mock })
        .collect();
    let Some(best) = best_parked_fix(&trace, i64::try_from(stop_start_elapsed_ms).unwrap_or(i64::MAX)) else { return Ok(None) };
    let Some(fix) = trail.iter().find(|f| !f.is_mock && f.position == best.pos && f.accuracy == best.accuracy) else { return Ok(None) };
    let data = fix_data(fix);
    built(a, store, keys, times, Some(&data), &ParkedFix { trip, fix: data, photo }).map(Some)
}

/// FIND-003, D-46: the find session's fixes as one record.
pub fn find_record<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, record: &FindRecord) -> Result<Vec<u8>, LocationError> {
    built(a, store, keys, times, record.fixes.last(), record)
}

/// DRIVE-001: a harsh-driving event with its trip and place (the fix at the event).
pub fn harsh_driving<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, trip: EventId, event: &HarshEvent, fix: &Fix) -> Result<Vec<u8>, LocationError> {
    let kind = match event.kind {
        HarshKind::Acceleration => 0,
        HarshKind::Braking => 1,
        HarshKind::Cornering => 2,
    };
    let data = fix_data(fix);
    built(a, store, keys, times, Some(&data), &HarshDriving { trip, kind, fix: data, peak_milli_g: event.peak_mg, duration_ms: event.duration_ms })
}

/// What went wrong: 0 accident, 1 breakdown, 2 other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmergencyKind {
    Accident,
    Breakdown,
    Other,
}

/// WATCH-009: the one-tap emergency. Only on duty (`on_duty` is `DutySession::open_since().is_some()`); off duty it is refused
/// before anything is signed or appended. The record carries the tracker's latest fix.
pub fn emergency<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, on_duty: bool, kind: EmergencyKind, latest: Option<&Fix>) -> Result<Vec<u8>, LocationError> {
    driver_only(a)?;
    if !on_duty {
        return Err(LocationError::NotOnDuty);
    }
    let fix = fix_data(latest.ok_or(LocationError::NoFix)?);
    let code = match kind {
        EmergencyKind::Accident => 0,
        EmergencyKind::Breakdown => 1,
        EmergencyKind::Other => 2,
    };
    built(a, store, keys, times, Some(&fix), &EmergencyEvent { kind: code, fix })
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_types::time::Timestamp;

    /// The domain fix survives the flat kind and back on every signal the kind holds.
    #[test]
    fn fix_round_trip() {
        let f = clean_fix(&FixData { at: Timestamp::from_unix_millis(7), lat_e7: 123_456_789, lon_e7: -45_000_000, accuracy_m: 12, is_mock: true, provider: 1 }, 99).expect("fix");
        assert_eq!(f.elapsed_ms, 99);
        assert_eq!(clean_fix(&fix_data(&f), 99).expect("again"), f);
        assert!(clean_fix(&FixData { at: f.captured_at, lat_e7: 900_000_001, lon_e7: 0, accuracy_m: 1, is_mock: false, provider: 0 }, 0).is_err());
    }

    #[test]
    fn find_notice_round_trip() {
        for n in [FindNotice::Open { session: EventId::from_u128(0xABC) }, FindNotice::Closed] {
            assert_eq!(FindNotice::parse(FIND_TIER, &n.body()), Some(n));
        }
        assert_eq!(FindNotice::parse("urgent", "closed"), None);
        assert_eq!(FindNotice::parse(FIND_TIER, "open zz"), None);
    }
}
