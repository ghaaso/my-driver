//! Owner unit: md-fuel
//! Fuel events: the captured fill (FUEL-001, FUEL-002), its hash-chained append-only log (FUEL-016),
//! the offline pending book with its balance and duplicate warning (FUEL-029) and the photo byte check (FUEL-028).
//! Litres are whole millilitres and money is `Money` (paisa); no float touches an amount.

use md_types::geometry::{LatLon, Metres};
use md_types::ids::EventId;
use md_types::money::{Money, MoneyError};
use md_types::time::Timestamp;

use crate::odometer::{OdometerKm, OdometerReading, ReadingKind};
use crate::vehicles::{DriverId, FuelType, VehicleId};

/// Every way a fuel-domain operation can be refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FuelError {
    #[error("the {0:?} photo came from the gallery; only the in-app camera counts")]
    GalleryPhoto(PhotoRole),
    #[error("litres must be more than zero")]
    ZeroLitres,
    #[error("the amount must be more than zero")]
    NonPositiveAmount,
    #[error("odometer reading {got:?} is lower than the previous reading {previous:?}")]
    OdometerBackwards {
        previous: OdometerKm,
        got: OdometerKm,
    },
    #[error("a value that must be positive and finite was not ({0})")]
    InvalidValue(&'static str),
    #[error("vehicle {0:?} is already in the household")]
    DuplicateVehicle(VehicleId),
    #[error("vehicle {0:?} is not in the household")]
    UnknownVehicle(VehicleId),
    #[error("fuel event {0:?} is not in the book")]
    UnknownEvent(EventId),
    #[error("log entry {index} does not match its hash link")]
    ChainBroken { index: usize },
    #[error("an evidence bundle for this event and flag is sealed and cannot be replaced")]
    BundleSealed,
    #[error("a fuel quantity or amount overflowed")]
    Overflow,
}

impl From<MoneyError> for FuelError {
    fn from(_: MoneyError) -> Self {
        FuelError::Overflow
    }
}

/// Fuel in whole millilitres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Millilitres(u32);

impl Millilitres {
    pub const fn new(ml: u32) -> Self {
        Self(ml)
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    pub const fn from_litres(litres: u32) -> Self {
        Self(litres.saturating_mul(1000))
    }

    pub fn checked_add(self, other: Millilitres) -> Result<Millilitres, FuelError> {
        self.0
            .checked_add(other.0)
            .map(Millilitres)
            .ok_or(FuelError::Overflow)
    }
}

/// The SHA-256 of a photo, taken at capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhotoHash(pub [u8; 32]);

/// Milliseconds on the device's elapsed-realtime clock (it cannot be set back by the user).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ElapsedMs(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoRole {
    Odometer,
    PumpDisplay,
    Receipt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoSource {
    InAppCamera,
    Gallery,
}

/// A photo as the camera reports it: its hash and where it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapturedPhoto {
    pub hash: PhotoHash,
    pub source: PhotoSource,
}

impl CapturedPhoto {
    fn camera_hash(self, role: PhotoRole) -> Result<PhotoHash, FuelError> {
        match self.source {
            PhotoSource::InAppCamera => Ok(self.hash),
            PhotoSource::Gallery => Err(FuelError::GalleryPhoto(role)),
        }
    }
}

/// What the core stamps on a fill at capture (FUEL-002).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureStamp {
    pub elapsed: ElapsedMs,
    pub at: Timestamp,
    pub location: LatLon,
    pub accuracy: Metres,
    pub mock_location: bool,
}

/// What the driver entered and the camera and sensors supplied; `FuelEvent::record` validates it.
#[derive(Clone, Debug)]
pub struct FuelEventDraft {
    pub id: EventId,
    pub vehicle: VehicleId,
    pub driver: DriverId,
    pub litres: Millilitres,
    pub amount: Money,
    pub fuel_type: FuelType,
    pub full: bool,
    pub odometer_km: OdometerKm,
    pub odometer_photo: CapturedPhoto,
    pub pump_photo: CapturedPhoto,
    pub receipt_photo: Option<CapturedPhoto>,
    pub capture: CaptureStamp,
}

/// One recorded fill. Fields are private: the only way in is `record`, so every event in a log passed the checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuelEvent {
    id: EventId,
    vehicle: VehicleId,
    driver: DriverId,
    litres: Millilitres,
    amount: Money,
    fuel_type: FuelType,
    full: bool,
    odometer: OdometerReading,
    pump_photo: PhotoHash,
    receipt_photo: Option<PhotoHash>,
    capture: CaptureStamp,
}

impl FuelEvent {
    pub fn record(draft: FuelEventDraft) -> Result<Self, FuelError> {
        if draft.litres.get() == 0 {
            return Err(FuelError::ZeroLitres);
        }
        if draft.amount.minor() <= 0 {
            return Err(FuelError::NonPositiveAmount);
        }
        let odometer_hash = draft.odometer_photo.camera_hash(PhotoRole::Odometer)?;
        let pump_photo = draft.pump_photo.camera_hash(PhotoRole::PumpDisplay)?;
        let receipt_photo = draft
            .receipt_photo
            .map(|p| p.camera_hash(PhotoRole::Receipt))
            .transpose()?;
        Ok(Self {
            id: draft.id,
            vehicle: draft.vehicle,
            driver: draft.driver,
            litres: draft.litres,
            amount: draft.amount,
            fuel_type: draft.fuel_type,
            full: draft.full,
            odometer: OdometerReading {
                km: draft.odometer_km,
                kind: ReadingKind::FuelEvent,
                at: draft.capture.at,
                photo: odometer_hash,
            },
            pump_photo,
            receipt_photo,
            capture: draft.capture,
        })
    }

    pub fn id(&self) -> EventId {
        self.id
    }
    pub fn vehicle(&self) -> VehicleId {
        self.vehicle
    }
    pub fn driver(&self) -> DriverId {
        self.driver
    }
    pub fn litres(&self) -> Millilitres {
        self.litres
    }
    pub fn amount(&self) -> Money {
        self.amount
    }
    pub fn fuel_type(&self) -> FuelType {
        self.fuel_type
    }
    pub fn is_full(&self) -> bool {
        self.full
    }
    pub fn odometer(&self) -> &OdometerReading {
        &self.odometer
    }
    pub fn pump_photo(&self) -> PhotoHash {
        self.pump_photo
    }
    pub fn receipt_photo(&self) -> Option<PhotoHash> {
        self.receipt_photo
    }
    pub fn capture(&self) -> &CaptureStamp {
        &self.capture
    }

    /// Every photo hash of the event, odometer first.
    pub fn photo_hashes(&self) -> Vec<PhotoHash> {
        let mut hashes = vec![self.odometer.photo, self.pump_photo];
        hashes.extend(self.receipt_photo);
        hashes
    }

    /// A fixed byte layout of every field, the input of the log's hash chain. Big-endian, no padding.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(256);
        b.extend(self.id.as_u128().to_be_bytes());
        b.extend(self.vehicle.as_u128().to_be_bytes());
        b.extend(self.driver.as_u128().to_be_bytes());
        b.extend(self.litres.get().to_be_bytes());
        b.extend(self.amount.minor().to_be_bytes());
        b.push(self.fuel_type.code());
        b.push(u8::from(self.full));
        b.extend(self.odometer.km.get().to_be_bytes());
        b.push(self.odometer.kind.code());
        b.extend(self.odometer.at.unix_millis().to_be_bytes());
        b.extend(self.odometer.photo.0);
        b.extend(self.pump_photo.0);
        match self.receipt_photo {
            Some(p) => {
                b.push(1);
                b.extend(p.0);
            }
            None => b.push(0),
        }
        b.extend(self.capture.elapsed.0.to_be_bytes());
        b.extend(self.capture.at.unix_millis().to_be_bytes());
        b.extend(self.capture.location.lat().e7().to_be_bytes());
        b.extend(self.capture.location.lon().e7().to_be_bytes());
        b.extend(self.capture.accuracy.get().to_be_bytes());
        b.push(u8::from(self.capture.mock_location));
        b
    }
}

/// A chain link: the hash of the previous link and one entry's canonical bytes.
pub type ChainLink = [u8; 32];

/// The `prev` of the first entry.
pub const GENESIS: ChainLink = [0; 32];

/// The hash function of the chain. md-fuel has no hash dependency of its own; the core passes SHA-256
/// (as md-records does) and tests pass a stand-in.
pub trait ChainHash {
    fn link(&self, prev: &ChainLink, entry: &[u8]) -> ChainLink;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub event: FuelEvent,
    pub link: ChainLink,
}

/// The fuel log: append-only (no remove or replace), each entry linked to the one before (FUEL-016).
/// A replica is rebuilt with `from_entries`, which re-checks every link.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FuelLog(Vec<LogEntry>);

impl FuelLog {
    pub fn append(&mut self, event: FuelEvent, hash: &dyn ChainHash) {
        let link = hash.link(&self.tip(), &event.canonical_bytes());
        self.0.push(LogEntry { event, link });
    }

    /// Rebuilds a log from entries received from another device, refusing the first entry whose link is wrong.
    pub fn from_entries(entries: Vec<LogEntry>, hash: &dyn ChainHash) -> Result<Self, FuelError> {
        let mut prev = GENESIS;
        for (index, entry) in entries.iter().enumerate() {
            let want = hash.link(&prev, &entry.event.canonical_bytes());
            if want != entry.link {
                return Err(FuelError::ChainBroken { index });
            }
            prev = want;
        }
        Ok(Self(entries))
    }

    pub fn entries(&self) -> &[LogEntry] {
        &self.0
    }

    pub fn tip(&self) -> ChainLink {
        self.0.last().map_or(GENESIS, |e| e.link)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncState {
    Pending,
    Synced,
}

/// What `log_offline` tells the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogOutcome {
    pub duplicate_warning: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balance {
    pub litres: Millilitres,
    pub amount: Money,
    pub pending: usize,
}

/// Entries logged on the phone, pending until they sync; pending entries count in the balance (FUEL-029).
#[derive(Clone, Debug, Default)]
pub struct FuelBook(Vec<(FuelEvent, SyncState)>);

impl FuelBook {
    /// Holds the event as pending. Logging the same event id again changes nothing (idempotent);
    /// a different event with the same vehicle, litres, amount, fuel type, full flag and odometer warns of a duplicate.
    pub fn log_offline(&mut self, event: FuelEvent) -> LogOutcome {
        if self.0.iter().any(|(e, _)| e.id == event.id) {
            return LogOutcome {
                duplicate_warning: false,
            };
        }
        let key = |e: &FuelEvent| {
            (
                e.vehicle,
                e.litres,
                e.amount,
                e.fuel_type,
                e.full,
                e.odometer.km,
            )
        };
        let duplicate_warning = self.0.iter().any(|(e, _)| key(e) == key(&event));
        self.0.push((event, SyncState::Pending));
        LogOutcome { duplicate_warning }
    }

    pub fn mark_synced(&mut self, id: EventId) -> Result<(), FuelError> {
        let slot = self
            .0
            .iter_mut()
            .find(|(e, _)| e.id == id)
            .ok_or(FuelError::UnknownEvent(id))?;
        slot.1 = SyncState::Synced;
        Ok(())
    }

    pub fn balance(&self) -> Result<Balance, FuelError> {
        let mut balance = Balance {
            litres: Millilitres::default(),
            amount: Money::ZERO,
            pending: 0,
        };
        for (event, state) in &self.0 {
            balance.litres = balance.litres.checked_add(event.litres)?;
            balance.amount = balance.amount.checked_add(event.amount)?;
            balance.pending += usize::from(*state == SyncState::Pending);
        }
        Ok(balance)
    }

    pub fn entries(&self) -> &[(FuelEvent, SyncState)] {
        &self.0
    }
}

/// The largest photo the server takes; a stored photo above it is purged.
pub const PHOTO_MAX_BYTES: u64 = 5 * 1024 * 1024;

/// What a lookup of a photo's stored bytes found. The caller maps its `MediaStore` answer to this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredPhoto {
    Missing,
    /// The store could not answer. Never taken as present.
    Unavailable,
    Present {
        len: u64,
        hash_matches: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoVerdict {
    /// The bytes are there, within the size cap, and hash to the recorded value.
    Evidence,
    Refused,
    Purge,
    /// Neither accepted nor refused: ask again when the store answers.
    Unverified,
}

pub fn check_stored_photo(stored: StoredPhoto) -> PhotoVerdict {
    match stored {
        StoredPhoto::Missing => PhotoVerdict::Refused,
        StoredPhoto::Unavailable => PhotoVerdict::Unverified,
        StoredPhoto::Present { len, .. } if len > PHOTO_MAX_BYTES => PhotoVerdict::Purge,
        StoredPhoto::Present {
            hash_matches: false,
            ..
        } => PhotoVerdict::Refused,
        StoredPhoto::Present { .. } => PhotoVerdict::Evidence,
    }
}
