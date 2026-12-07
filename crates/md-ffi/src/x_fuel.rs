//! Owner unit: md-x-core-fuel
//! Module `x_fuel` of md-ffi: the fuel actions of the phone core as exports. `FuelDesk` holds the driver phone's fuel state
//! (md-core's `FuelPhone`); each call that writes takes the `Session` the record is applied through, so the upload is queued the
//! same way as every other record. Everything a foreign side hands over is untrusted: ids are 16 bytes, hashes 32, lists are
//! capped, and md-core only sees checked values. No `unsafe` here.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use md_core::x_fuel::{FillContext, FuelPhone, FuelStationMarked, TraceFix, build_fuel_record};
use md_core::x_records::{Actor, DeviceRole};
use md_fuel::baseline::{Baseline, LitresPer100Km, Season, Stratum, UrbanBand};
use md_fuel::events::{CaptureStamp, CapturedPhoto, ElapsedMs, FuelEventDraft, Millilitres, PhotoHash, PhotoSource};
use md_fuel::gaps::{RuleParams, ShiftWindow, StationCheck, StationPlace};
use md_fuel::odometer::OdometerKm;
use md_fuel::vehicles::{DriverId, FuelType, ReferencePhotos, Vehicle, VehicleId};
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId};
use md_types::money::Money;
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiDeviceRole, FfiTimes, Session};
use crate::bridge::{FfiPosition, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

/// A trace has at most this many fixes (bounds allocation by foreign input).
pub const MAX_TRACE_FIXES: usize = 20_000;
/// At most this many stations cross at once.
pub const MAX_STATIONS: usize = 1_000;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn bad(msg: impl std::fmt::Display) -> FfiError {
    FfiError::InvalidInput(msg.to_string())
}

fn core_err(e: impl std::fmt::Display) -> FfiError {
    FfiError::Core(crate::errors::cap(e.to_string()))
}

fn bytes_n<const N: usize>(b: &[u8], what: &str) -> Result<[u8; N], FfiError> {
    b.try_into().map_err(|_| bad(format!("{what} is {N} bytes, got {}", b.len())))
}

fn id128(b: &[u8], what: &str) -> Result<u128, FfiError> {
    Ok(u128::from_be_bytes(bytes_n::<16>(b, what)?))
}

fn position(p: &FfiPosition) -> Result<LatLon, FfiError> {
    Ok(LatLon::new(Latitude::from_e7(p.lat_e7).map_err(bad)?, Longitude::from_e7(p.lon_e7).map_err(bad)?))
}

fn actor(a: &FfiActor) -> Result<Actor, FfiError> {
    Ok(Actor {
        role: match a.role {
            FfiDeviceRole::Driver => DeviceRole::Driver,
            FfiDeviceRole::Owner => DeviceRole::Owner,
        },
        device: DeviceId::from_u128(id128(&a.device, "a device id")?),
        household: HouseholdId::from_u128(id128(&a.household, "a household id")?),
        author: AuthorId(id128(&a.author, "an author id")?),
        key: KeyId(a.key_id),
        rule_version: a.rule_version,
    })
}

fn time_fields(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id, "a boot id")?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

/// One fill as the driver app reports it; ids are 16 bytes, photo hashes 32.
#[derive(uniffi::Record)]
pub struct FfiFuelFill {
    pub event_id: Vec<u8>,
    pub vehicle: Vec<u8>,
    pub driver: Vec<u8>,
    pub millilitres: u32,
    pub amount_minor: i64,
    /// `FuelType::code`: 1 petrol, 2 high octane, 3 diesel, 4 CNG.
    pub fuel_type: u8,
    pub full: bool,
    pub odometer_km: u32,
    pub odometer_photo: Vec<u8>,
    pub pump_photo: Vec<u8>,
    pub receipt_photo: Option<Vec<u8>>,
    /// False for a photo taken from the gallery: it is refused (only the in-app camera counts).
    pub photos_from_camera: bool,
    pub at_unix_ms: i64,
    pub position: FfiPosition,
    pub accuracy_m: u32,
    pub mock_location: bool,
}

#[derive(uniffi::Record)]
pub struct FfiTraceFix {
    pub position: FfiPosition,
    pub accuracy_m: u32,
    pub elapsed_ms: i64,
    pub speed_mps: Option<f64>,
    pub mock: bool,
}

#[derive(uniffi::Record)]
pub struct FfiShift {
    pub start_unix_ms: i64,
    pub end_unix_ms: i64,
}

/// What the app knows about the vehicle and the trip when a fill is entered.
#[derive(uniffi::Record)]
pub struct FfiFuelContext {
    pub tank_millilitres: u32,
    pub vehicle_fuel_type: u8,
    /// The rated economy in thousandths of a litre per 100 km.
    pub rated_milli_l_per_100km: u32,
    pub plate_photo: Vec<u8>,
    pub dashboard_photo: Vec<u8>,
    pub urban: bool,
    pub hot_season: bool,
    pub trace: Vec<FfiTraceFix>,
    pub shift: Option<FfiShift>,
    pub notified_price_minor: Option<i64>,
}

/// What a written fill produced: the codes of the failed checks, the station check, the record's sequence number.
#[derive(uniffi::Record)]
pub struct FfiFuelOutcome {
    pub event_seq: u64,
    pub bundle_records: u32,
    pub flag_codes: Vec<String>,
    /// `skipped`, `at_station` or `not_at_station`.
    pub station_check: String,
    pub duplicate_warning: bool,
}

/// A named place the owner marks as a fuel station.
#[derive(uniffi::Record)]
pub struct FfiFuelStation {
    pub place: u32,
    pub name: String,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub radius_m: u32,
}

fn fuel_type(code: u8) -> Result<FuelType, FfiError> {
    [FuelType::Petrol, FuelType::HighOctane, FuelType::Diesel, FuelType::Cng].into_iter().find(|t| t.code() == code).ok_or_else(|| bad("an unknown fuel type"))
}

fn draft(f: &FfiFuelFill) -> Result<FuelEventDraft, FfiError> {
    let source = if f.photos_from_camera { PhotoSource::InAppCamera } else { PhotoSource::Gallery };
    let photo = |b: &[u8], what: &str| Ok::<_, FfiError>(CapturedPhoto { hash: PhotoHash(bytes_n::<32>(b, what)?), source });
    Ok(FuelEventDraft {
        id: EventId::from_u128(id128(&f.event_id, "an event id")?),
        vehicle: VehicleId::from_u128(id128(&f.vehicle, "a vehicle id")?),
        driver: DriverId::from_u128(id128(&f.driver, "a driver id")?),
        litres: Millilitres::new(f.millilitres),
        amount: Money::from_minor(f.amount_minor),
        fuel_type: fuel_type(f.fuel_type)?,
        full: f.full,
        odometer_km: OdometerKm::new(f.odometer_km),
        odometer_photo: photo(&f.odometer_photo, "a photo hash")?,
        pump_photo: photo(&f.pump_photo, "a photo hash")?,
        receipt_photo: f.receipt_photo.as_deref().map(|b| photo(b, "a photo hash")).transpose()?,
        capture: CaptureStamp { elapsed: ElapsedMs(0), at: Timestamp::from_unix_millis(f.at_unix_ms), location: position(&f.position)?, accuracy: Metres::new(f.accuracy_m), mock_location: f.mock_location },
    })
}

fn station(s: &FfiFuelStation, active: bool) -> Result<FuelStationMarked, FfiError> {
    FuelStationMarked::new(s.place, &s.name, LatLon::new(Latitude::from_e7(s.lat_e7).map_err(bad)?, Longitude::from_e7(s.lon_e7).map_err(bad)?), Metres::new(s.radius_m), active).map_err(bad)
}

/// The driver phone's fuel state.
#[derive(Default, uniffi::Object)]
pub struct FuelDesk(Mutex<FuelPhone>);

#[uniffi::export]
impl FuelDesk {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    /// Fills not yet acknowledged by the server (FUEL-029).
    pub fn pending(&self) -> Result<u32, FfiError> {
        guard(|| u32::try_from(lock(&self.0).pending().map_err(core_err)?).map_err(core_err))
    }

    /// The server's upload answer for this device: it expects `next_seq` next. Clears the pending flag of the fills below it; returns how many.
    pub fn acknowledge(&self, device: Vec<u8>, next_seq: u64) -> Result<u32, FfiError> {
        guard(|| {
            let device = DeviceId::from_u128(id128(&device, "a device id")?);
            u32::try_from(lock(&self.0).acknowledge(device, next_seq).map_err(core_err)?).map_err(core_err)
        })
    }

    /// Replaces the stations the owner marked (what the server's stations route gave).
    pub fn set_stations(&self, stations: Vec<FfiFuelStation>) -> Result<(), FfiError> {
        guard(|| {
            if stations.len() > MAX_STATIONS {
                return Err(bad(format!("at most {MAX_STATIONS} stations")));
            }
            let places = stations
                .iter()
                .map(|s| Ok((s.place, station(s, true)?.place_circle().map_err(bad)?)))
                .collect::<Result<Vec<(u32, StationPlace)>, FfiError>>()?;
            lock(&self.0).set_stations(places);
            Ok(())
        })
    }

    /// Driver: checks a fill, writes its record (and a bundle record per failed check) through `session`, and takes it into the book.
    pub fn record_fill(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, fill: FfiFuelFill, context: FfiFuelContext) -> Result<FfiFuelOutcome, FfiError> {
        guard(|| {
            if context.trace.len() > MAX_TRACE_FIXES {
                return Err(bad(format!("a trace is at most {MAX_TRACE_FIXES} fixes")));
            }
            let (a, t) = (actor(&actor_of)?, time_fields(&times)?);
            let vehicle = Vehicle::new(
                VehicleId::from_u128(id128(&fill.vehicle, "a vehicle id")?),
                Millilitres::new(context.tank_millilitres),
                fuel_type(context.vehicle_fuel_type)?,
                LitresPer100Km::new(f64::from(context.rated_milli_l_per_100km) / 1000.0).map_err(core_err)?,
                ReferencePhotos { plate: PhotoHash(bytes_n::<32>(&context.plate_photo, "a photo hash")?), dashboard: PhotoHash(bytes_n::<32>(&context.dashboard_photo, "a photo hash")?) },
            )
            .map_err(core_err)?;
            let trace = context
                .trace
                .iter()
                .map(|f| Ok(TraceFix { pos: position(&f.position)?, accuracy: Metres::new(f.accuracy_m), elapsed_ms: f.elapsed_ms, speed_mps: f.speed_mps.filter(|s| s.is_finite()), mock: f.mock }))
                .collect::<Result<Vec<_>, FfiError>>()?;
            let stratum = Stratum { urban: if context.urban { UrbanBand::Urban } else { UrbanBand::Highway }, season: if context.hot_season { Season::Hot } else { Season::Cold } };
            let ctx = FillContext {
                estimate: Baseline::new(vehicle.rated_economy()).estimate(stratum),
                vehicle: &vehicle,
                stratum,
                trace: &trace,
                shift: context.shift.as_ref().map(|s| ShiftWindow { start: Timestamp::from_unix_millis(s.start_unix_ms), end: Timestamp::from_unix_millis(s.end_unix_ms) }),
                notified_price: context.notified_price_minor.map(Money::from_minor),
                params: RuleParams::default(),
            };
            let plan = lock(&self.0).plan_fill(&a, &t, draft(&fill)?, &ctx).map_err(core_err)?;
            let keys = SecureKeyStoreBridge::new(keys);
            // Each record is built from the log as it is after the one before, so apply one by one.
            let (event_id, bytes) = {
                let core = lock(&session.core.0);
                build_fuel_record(&a, core.store(), &keys, t, Some(plan.place), &plan.event_record).map_err(core_err)?
            };
            session.apply(bytes)?;
            let mut bundle_ids = Vec::new();
            for (_, record) in &plan.bundles {
                let (id, bytes) = {
                    let core = lock(&session.core.0);
                    build_fuel_record(&a, core.store(), &keys, t, None, record).map_err(core_err)?
                };
                session.apply(bytes)?;
                bundle_ids.push(id);
            }
            let out = lock(&self.0).commit(plan, event_id, bundle_ids).map_err(core_err)?;
            Ok(FfiFuelOutcome {
                event_seq: out.event_record.seq().get(),
                bundle_records: u32::try_from(out.bundle_records.len()).unwrap_or(u32::MAX),
                flag_codes: out.flags.iter().map(|f| f.code().to_owned()).collect(),
                station_check: match out.station_check {
                    StationCheck::Skipped => "skipped",
                    StationCheck::AtStation => "at_station",
                    StationCheck::NotAtStation => "not_at_station",
                }
                .to_owned(),
                duplicate_warning: out.duplicate_warning,
            })
        })
    }

    /// Owner: marks a named place as a fuel station (`active`), or takes the mark off, through `session`.
    pub fn mark_station(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, place: FfiFuelStation, active: bool) -> Result<(), FfiError> {
        guard(|| {
            let (a, t, mark) = (actor(&actor_of)?, time_fields(&times)?, station(&place, active)?);
            if a.role != DeviceRole::Owner {
                return Err(core_err("a driver device may not write a fuel station mark"));
            }
            let keys = SecureKeyStoreBridge::new(keys);
            let (_, bytes) = {
                let core = lock(&session.core.0);
                build_fuel_record(&a, core.store(), &keys, t, None, &mark).map_err(core_err)?
            };
            session.apply(bytes)?;
            Ok(())
        })
    }
}
