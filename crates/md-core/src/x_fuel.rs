//! Owner unit: md-x-core-fuel
//! Module `x_fuel` of md-core: md-fuel on the phone. A fill is checked (the rule flags, with the odometer cross-check on the
//! filtered trip distance of md-maps, FUEL-025, and the owner's marked stations, FUEL-038), written as a signed
//! `FuelEventRecord`, and chained with a real SHA-256 (FUEL-016). A failed check also writes a `FuelEvidenceBundle` record
//! (FUEL-012) that the server turns into a `FuelBundle` flag (FUEL-011). The pending flag clears only when the server
//! acknowledges the upload (FUEL-029). Role rule: a fill and its bundle are the driver device's own evidence, a station mark is the
//! owner's; the other role is refused before anything is signed. Record kinds: `FuelEventRecord` and `FuelEvidenceBundle` are
//! md-x-record-kinds-2's; `FuelStationMarked` (Fuel block offset 2, append-only) is this unit's.

use std::collections::BTreeMap;

use md_attendance::places::MIN_RADIUS_M;
use md_fuel::baseline::{Stratum, StratumEstimate};
use md_fuel::events::{
    CaptureStamp, CapturedPhoto, ChainHash, ChainLink, ElapsedMs, FuelBook, FuelError, FuelEvent, FuelEventDraft, FuelLog, LogOutcome, Millilitres,
    PhotoHash, PhotoSource,
};
use md_fuel::gaps::{
    BaselineSummary, Bilingual, BundleParts, EvidenceBook, EvidenceBundle, RuleContext, RuleFlag, RuleParams, ShiftWindow, StationCheck, StationPlace,
    notes_for, rule_flags,
};
use md_fuel::odometer::{GpsDistance, OdometerKm};
use md_fuel::vehicles::{DriverId, FuelType, Vehicle, VehicleId};
use md_fuel::x_record_kinds::{FuelEvidenceBundle, FuelEventRecord};
pub use md_maps::geometry::{TraceFix, haversine_m};
use md_maps::geometry::path_sum;
use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::{GENESIS, sha256};
use md_records::envelope::{Envelope, Fix, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, RecordId, Seq};
use md_types::money::Money;

use crate::ports::SecureKeyStore;
use crate::session::SessionError;
use crate::store::{Committed, HouseholdStore};
use crate::x_records::{Actor, DeviceRole, RecordWriteError};

/// The SHA-256 chain of the fuel log: `link = SHA-256(prev || canonical bytes)` (FUEL-016).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sha256Chain;

impl ChainHash for Sha256Chain {
    fn link(&self, prev: &ChainLink, entry: &[u8]) -> ChainLink {
        let mut input = Vec::with_capacity(prev.len() + entry.len());
        input.extend_from_slice(prev);
        input.extend_from_slice(entry);
        sha256(&input)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FuelWriteError {
    #[error("the record could not be written: {0}")]
    Record(RecordWriteError),
    #[error("the fill was refused: {0}")]
    Fuel(FuelError),
    #[error("the fuel record is not valid: {0}")]
    Invalid(&'static str),
}

/// The most flags one fill can raise (the number of rule flags).
const MAX_FLAGS: usize = 8;
/// A station's name is at most this many bytes (the owner types it).
pub const MAX_STATION_NAME: usize = 120;
/// A station circle is at most this wide (metres): a pump is a place, not a district.
pub const MAX_STATION_RADIUS_M: u32 = 5_000;
/// Fixes needed for a trip distance (md-maps' path-sum gate).
const MIN_TRUSTED_FIXES: usize = 2;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn record_err(e: RecordWriteError) -> FuelWriteError {
    FuelWriteError::Record(e)
}

fn log(e: SessionError) -> FuelWriteError {
    FuelWriteError::Record(RecordWriteError::Log(Box::new(e)))
}

// ---- the station mark (FUEL-038) ----

/// The owner marks a named place as a fuel station (or takes the mark off). The last record of a place id wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuelStationMarked {
    pub place: u32,
    pub name: String,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub radius_m: u32,
    pub active: bool,
}

fn check_station(s: &FuelStationMarked) -> Result<(), &'static str> {
    Latitude::from_e7(s.lat_e7).map_err(|_| "latitude outside the globe")?;
    Longitude::from_e7(s.lon_e7).map_err(|_| "longitude outside the globe")?;
    if s.name.len() > MAX_STATION_NAME {
        return Err("the station name is too long");
    }
    if !(MIN_RADIUS_M..=MAX_STATION_RADIUS_M).contains(&s.radius_m) {
        return Err("the station radius is outside 100 to 5000 m");
    }
    Ok(())
}

impl FuelStationMarked {
    pub fn new(place: u32, name: &str, centre: LatLon, radius: Metres, active: bool) -> Result<Self, FuelWriteError> {
        let s = Self { place, name: name.to_owned(), lat_e7: centre.lat().e7(), lon_e7: centre.lon().e7(), radius_m: radius.get(), active };
        check_station(&s).map_err(FuelWriteError::Invalid)?;
        Ok(s)
    }

    /// The circle the fuel station check reads.
    pub fn place_circle(&self) -> Result<StationPlace, FuelWriteError> {
        let (lat, lon) = (Latitude::from_e7(self.lat_e7), Longitude::from_e7(self.lon_e7));
        match (lat, lon) {
            (Ok(lat), Ok(lon)) => Ok(StationPlace { centre: LatLon::new(lat, lon), radius: Metres::new(self.radius_m) }),
            _ => Err(FuelWriteError::Invalid("the station is outside the globe")),
        }
    }
}

record_kind!(FuelStationMarked, owner: TagOwner::Fuel, offset: 2, version: 1, requires_place: false,
    encode: |c: &FuelStationMarked, w: &mut Writer| {
        w.array(6)?.u64(u64::from(c.place))?.text(&c.name)?.i64(i64::from(c.lat_e7))?.i64(i64::from(c.lon_e7))?;
        w.u64(u64::from(c.radius_m))?.bool(c.active)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(6)?;
        let place = r.u32()?;
        let name = r.text()?.to_owned();
        let lat_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("latitude"))?;
        let lon_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("longitude"))?;
        let s = FuelStationMarked { place, name, lat_e7, lon_e7, radius_m: r.u32()?, active: r.bool()? };
        check_station(&s).map_err(BAD)?;
        Ok(s)
    });

// ---- the two conversions between `FuelEvent` and `FuelEventRecord` ----

fn fuel_type_of(code: u8) -> Option<FuelType> {
    [FuelType::Petrol, FuelType::HighOctane, FuelType::Diesel, FuelType::Cng].into_iter().find(|t| t.code() == code)
}

/// The wire form of a recorded fill. The elapsed-realtime stamp is not in it: it is the envelope's own `elapsed_realtime_ms`.
pub fn event_to_record(e: &FuelEvent) -> FuelEventRecord {
    let c = e.capture();
    FuelEventRecord {
        id: e.id(),
        vehicle: e.vehicle().as_u128(),
        driver: e.driver().as_u128(),
        millilitres: e.litres().get(),
        amount: e.amount(),
        fuel_type: e.fuel_type().code(),
        full: e.is_full(),
        odometer_km: e.odometer().km.get(),
        odometer_photo: e.odometer().photo.0,
        pump_photo: e.pump_photo().0,
        receipt_photo: e.receipt_photo().map(|p| p.0),
        at: c.at,
        lat_e7: c.location.lat().e7(),
        lon_e7: c.location.lon().e7(),
        accuracy_m: c.accuracy.get(),
        mock_location: c.mock_location,
    }
}

/// The recorded fill of a wire record; `elapsed_realtime_ms` is the envelope's. Every check of `FuelEvent::record` runs again.
pub fn record_to_event(r: &FuelEventRecord, elapsed_realtime_ms: u64) -> Result<FuelEvent, FuelWriteError> {
    let fuel_type = fuel_type_of(r.fuel_type).ok_or(FuelWriteError::Invalid("unknown fuel type"))?;
    let location = match (Latitude::from_e7(r.lat_e7), Longitude::from_e7(r.lon_e7)) {
        (Ok(lat), Ok(lon)) => LatLon::new(lat, lon),
        _ => return Err(FuelWriteError::Invalid("the fill is outside the globe")),
    };
    // Only the in-app camera can have made a record (the phone refused a gallery photo before writing it).
    let photo = |h: [u8; 32]| CapturedPhoto { hash: PhotoHash(h), source: PhotoSource::InAppCamera };
    FuelEvent::record(FuelEventDraft {
        id: r.id,
        vehicle: VehicleId::from_u128(r.vehicle),
        driver: DriverId::from_u128(r.driver),
        litres: Millilitres::new(r.millilitres),
        amount: r.amount,
        fuel_type,
        full: r.full,
        odometer_km: OdometerKm::new(r.odometer_km),
        odometer_photo: photo(r.odometer_photo),
        pump_photo: photo(r.pump_photo),
        receipt_photo: r.receipt_photo.map(photo),
        capture: CaptureStamp { elapsed: ElapsedMs(elapsed_realtime_ms), at: r.at, location, accuracy: Metres::new(r.accuracy_m), mock_location: r.mock_location },
    })
    .map_err(FuelWriteError::Fuel)
}

// ---- the odometer cross-check on the filtered trip distance (FUEL-025) ----

fn to_u32(x: f64) -> u32 {
    if x.is_finite() && x > 0.0 { x.round().min(f64::from(u32::MAX)) as u32 } else { 0 }
}

/// The trip distance since the previous odometer reading: md-maps' filtered path-sum (mock and inaccurate fixes, teleports
/// and stationary segments left out), not the raw sum. `None` when the trace has too few trusted fixes.
pub fn gps_distance(trace: &[TraceFix]) -> Option<GpsDistance> {
    let p = path_sum(trace, MIN_TRUSTED_FIXES);
    let metres = p.metres?;
    Some(GpsDistance { metres: to_u32(metres), band_metres: to_u32(p.band_m), coverage_permille: u16::try_from(to_u32(p.coverage * 1000.0)).unwrap_or(1000) })
}

// ---- the phone's fuel state ----

/// What the caller knows about the vehicle and the trip when a fill is entered.
pub struct FillContext<'a> {
    pub vehicle: &'a Vehicle,
    pub stratum: Stratum,
    pub estimate: StratumEstimate,
    /// The trip's fixes since the previous odometer reading, in trace order.
    pub trace: &'a [TraceFix],
    pub shift: Option<ShiftWindow>,
    pub notified_price: Option<Money>,
    pub params: RuleParams,
}

/// A fill that is checked and built, but not yet written.
pub struct FillPlan {
    pub event: FuelEvent,
    pub event_record: FuelEventRecord,
    pub place: Fix,
    pub flags: Vec<RuleFlag>,
    pub station_check: StationCheck,
    pub bundles: Vec<(EvidenceBundle, FuelEvidenceBundle)>,
}

/// What a written fill produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FillOutcome {
    pub event_record: RecordId,
    pub bundle_records: Vec<RecordId>,
    pub flags: Vec<RuleFlag>,
    pub station_check: StationCheck,
    pub duplicate_warning: bool,
}

/// The driver phone's fuel book, hash-chained log, sealed bundles and the stations the owner marked.
#[derive(Default)]
pub struct FuelPhone {
    book: FuelBook,
    log: FuelLog,
    sealed: EvidenceBook,
    written: Vec<(FuelEvent, RecordId)>,
    stations: BTreeMap<u32, StationPlace>,
}

fn ml_per_100km(l_per_100km: f64) -> i64 {
    if l_per_100km.is_finite() { (l_per_100km * 1000.0).round() as i64 } else { 0 }
}

fn trace_summary(gps: Option<GpsDistance>) -> [u8; 32] {
    let mut b = Vec::with_capacity(11);
    match gps {
        Some(g) => {
            b.push(1);
            b.extend(g.metres.to_be_bytes());
            b.extend(g.band_metres.to_be_bytes());
            b.extend(g.coverage_permille.to_be_bytes());
        }
        None => b.push(0),
    }
    sha256(&b)
}

impl FuelPhone {
    /// The stations the owner has marked, as the server last gave them (replaces the set).
    pub fn set_stations(&mut self, stations: impl IntoIterator<Item = (u32, StationPlace)>) {
        self.stations = stations.into_iter().collect();
    }

    pub fn stations(&self) -> Vec<StationPlace> {
        self.stations.values().copied().collect()
    }

    /// Fills not yet acknowledged by the server (FUEL-029).
    pub fn pending(&self) -> Result<usize, FuelError> {
        Ok(self.book.balance()?.pending)
    }

    /// The fuel log: every entry linked to the one before with SHA-256.
    pub fn log(&self) -> &FuelLog {
        &self.log
    }

    pub fn sealed(&self) -> &EvidenceBook {
        &self.sealed
    }

    /// The server accepted this device's records below `next_seq` (the upload answer's `next_seq`): the fills they hold are synced.
    /// Called only with the server's answer; nothing else clears the pending flag. Returns how many fills it cleared.
    pub fn acknowledge(&mut self, device: DeviceId, next_seq: u64) -> Result<usize, FuelError> {
        let acked: Vec<EventId> = self.written.iter().filter(|(_, r)| r.device() == device && r.seq().get() < next_seq).map(|(e, _)| e.id()).collect();
        let mut cleared = 0;
        for id in acked {
            let was_pending = self.book.entries().iter().any(|(e, s)| e.id() == id && *s == md_fuel::events::SyncState::Pending);
            self.book.mark_synced(id)?;
            cleared += usize::from(was_pending);
        }
        Ok(cleared)
    }

    /// Checks one fill and builds its records (nothing is written). Driver devices only.
    pub fn plan_fill(&self, a: &Actor, times: &TimeFields, mut draft: FuelEventDraft, ctx: &FillContext<'_>) -> Result<FillPlan, FuelWriteError> {
        if a.role != DeviceRole::Driver {
            return Err(record_err(RecordWriteError::RoleRefused { role: a.role, what: "a fuel fill" }));
        }
        // The envelope carries the monotonic stamp, so the owner side rebuilds the same event and the same chain link.
        draft.capture.elapsed = ElapsedMs(times.elapsed_realtime_ms);
        let event = FuelEvent::record(draft).map_err(FuelWriteError::Fuel)?;
        let previous = self.written.iter().rev().map(|(e, _)| e).find(|e| e.vehicle() == event.vehicle());
        let stations = self.stations();
        let gps = gps_distance(ctx.trace);
        let rule_ctx = RuleContext {
            vehicle: ctx.vehicle,
            event: &event,
            previous_fill: previous,
            previous_odometer: previous.map(|p| p.odometer().km),
            gps,
            stations: &stations,
            shift: ctx.shift,
            notified_price: ctx.notified_price,
            params: &ctx.params,
        };
        let outcome = rule_flags(&rule_ctx);
        let notes = notes_for(&outcome);
        let baseline = BaselineSummary::of(ctx.stratum, &ctx.estimate);
        let c = event.capture();
        let arithmetic = |flag: &RuleFlag| Bilingual {
            en: format!(
                "{}: {} ml bought (tank {} ml), odometer {} km, trip distance {}; baseline {:.2} L/100 km, band {:.2} to {:.2}.",
                flag.code(),
                event.litres().get(),
                ctx.vehicle.tank_capacity().get(),
                event.odometer().km.get(),
                gps.map_or_else(|| "unknown".to_owned(), |g| format!("{} m +/- {} m", g.metres, g.band_metres)),
                ctx.estimate.median.get(),
                ctx.estimate.lower,
                ctx.estimate.upper
            ),
            ur: flag.rule_text().ur,
        };
        let bundles = outcome
            .flags
            .iter()
            .take(MAX_FLAGS)
            .map(|flag| {
                let (arith, rule) = (arithmetic(flag), flag.rule_text());
                let parts = BundleParts {
                    event: event.id(),
                    flag_code: flag.code(),
                    readings: vec![event.odometer().km],
                    photos: event.photo_hashes(),
                    trace: gps,
                    baseline: baseline.clone(),
                    arithmetic: arith.clone(),
                    rule_text: rule.clone(),
                    notes: notes.clone(),
                };
                let record = FuelEvidenceBundle {
                    event: event.id(),
                    raised_at: c.at,
                    photos: event.photo_hashes().iter().map(|h| h.0).collect(),
                    trace_summary: trace_summary(gps),
                    baseline: ml_per_100km(ctx.estimate.median.get()),
                    band_low: ml_per_100km(ctx.estimate.lower),
                    band_high: ml_per_100km(ctx.estimate.upper),
                    stratum: format!("{:?}/{:?}", ctx.stratum.urban, ctx.stratum.season),
                    arithmetic: arith.en,
                    rule_en: rule.en,
                    rule_ur: rule.ur,
                };
                (EvidenceBundle::new(parts), record)
            })
            .collect();
        Ok(FillPlan {
            event_record: event_to_record(&event),
            place: Fix { position: c.location, accuracy: c.accuracy },
            event,
            flags: outcome.flags,
            station_check: outcome.station_check,
            bundles,
        })
    }

    /// Takes a written plan into the book, the SHA-256 chain and the sealed bundles. Call it after every record of the plan is applied.
    pub fn commit(&mut self, plan: FillPlan, event_record: RecordId, bundle_records: Vec<RecordId>) -> Result<FillOutcome, FuelWriteError> {
        let LogOutcome { duplicate_warning } = self.book.log_offline(plan.event.clone());
        self.log.append(plan.event.clone(), &Sha256Chain);
        for (bundle, _) in plan.bundles {
            self.sealed.seal(bundle).map_err(FuelWriteError::Fuel)?;
        }
        self.written.push((plan.event, event_record));
        Ok(FillOutcome { event_record, bundle_records, flags: plan.flags, station_check: plan.station_check, duplicate_warning })
    }

    /// Driver: checks a fill, writes its record (and a bundle record for each failed check), and takes it into the book.
    pub fn record_fill<S: Store, K: SecureKeyStore>(
        &mut self,
        a: &Actor,
        store: &HouseholdStore<S>,
        keys: &K,
        times: TimeFields,
        draft: FuelEventDraft,
        ctx: &FillContext<'_>,
    ) -> Result<FillOutcome, FuelWriteError> {
        let plan = self.plan_fill(a, &times, draft, ctx)?;
        let (event_id, bytes) = build_fuel_record(a, store, keys, times, Some(plan.place), &plan.event_record)?;
        store.apply(&bytes).map_err(log)?;
        let mut bundle_ids = Vec::new();
        for (_, record) in &plan.bundles {
            let (id, bytes) = build_fuel_record(a, store, keys, times, None, record)?;
            store.apply(&bytes).map_err(log)?;
            bundle_ids.push(id);
        }
        self.commit(plan, event_id, bundle_ids)
    }
}

/// Builds, signs and encodes the next record of this device's chain around a fuel record; nothing is written. The caller has
/// checked the role.
pub fn build_fuel_record<S: Store, K: SecureKeyStore, R: RecordKind>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    place: Option<Fix>,
    kind: &R,
) -> Result<(RecordId, Vec<u8>), FuelWriteError> {
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| log(SessionError::Store(e)))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| log(SessionError::Store(e)))?.ok_or(record_err(RecordWriteError::MissingLast(id)))?;
            let prev = Envelope::decode(&bytes).map_err(|e| record_err(RecordWriteError::Envelope(e)))?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e| record_err(RecordWriteError::Cbor(e)))?, prev.lamport + 1)
        }
    };
    let id = RecordId::new(a.device, seq);
    let mut env = Envelope::new(id, lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, place, None, kind)
        .map_err(|e| record_err(RecordWriteError::Envelope(e)))?;
    let signing = env.signing_bytes().map_err(|e| record_err(RecordWriteError::Cbor(e)))?;
    env.signature = keys.sign(&signing, false).map_err(|e| record_err(RecordWriteError::Key(e)))?;
    Ok((id, env.encode().map_err(|e| record_err(RecordWriteError::Cbor(e)))?))
}

/// Owner: marks a named place as a fuel station (or takes the mark off). A driver device is refused before anything is signed.
pub fn mark_fuel_station<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    mark: &FuelStationMarked,
) -> Result<Committed, FuelWriteError> {
    if a.role != DeviceRole::Owner {
        return Err(record_err(RecordWriteError::RoleRefused { role: a.role, what: "a fuel station mark" }));
    }
    check_station(mark).map_err(FuelWriteError::Invalid)?;
    let (_, bytes) = build_fuel_record(a, store, keys, times, None, mark)?;
    store.apply(&bytes).map_err(log)
}

/// The fuel events of one device's log in order, as an owner reads them: each record decoded and its chain relinked with SHA-256.
/// A record that does not decode is an error: nothing partial is returned.
pub fn chain_of_records(records: &[Envelope]) -> Result<FuelLog, FuelWriteError> {
    let mut entries = Vec::new();
    let mut prev = md_fuel::events::GENESIS;
    for env in records.iter().filter(|e| e.tag == FuelEventRecord::TAG) {
        let rec = env.payload_as::<FuelEventRecord>().map_err(|_| FuelWriteError::Invalid("a fuel record does not decode"))?;
        let event = record_to_event(&rec, env.times.elapsed_realtime_ms)?;
        let link = Sha256Chain.link(&prev, &event.canonical_bytes());
        entries.push(md_fuel::events::LogEntry { event, link });
        prev = link;
    }
    FuelLog::from_entries(entries, &Sha256Chain).map_err(FuelWriteError::Fuel)
}
