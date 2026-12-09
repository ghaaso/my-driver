//! Owner unit: md-core-employer
//! Module `employer` of md-core: the employer role's use cases. Every one first asks the install whether owner commands are
//! reachable in it, so a driver install cannot call them. The weekly driving score is called only from here (OR-1).
//! Failures are `EmployerError` values with no `From` impls (ARCH §8 item 7).

use std::collections::BTreeMap;

use jiff::ToSpan;
use jiff::civil::Date;
use md_attendance::hours::{DayHours, DayOff, Session, attribute, day_hours};
use md_attendance::places::{Place, PlaceBook, PlaceError, PlaceId, PlaceKind, PlaceRadius, Shape};
use md_attendance::ports::Fence;
use md_attendance::rules::{RuleBook, RuleError};
use md_attendance::trips::{Trip, TripId};
use md_flags::packages::{EvidencePackage, PackageError};
use md_identity::roles::{CommandKind, Install, RoleError};
use md_ledger::pay::{PayError, PayInput, PayResult, compute};
use md_sensing::score::{WeeklyScore, weekly_score};
use md_sensing::summary::TripDrivingSummary;
use md_types::geometry::{LatLon, Metres};

use crate::ports::{Clock, ClockError, Telephony, TelephonyError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EmployerError {
    #[error("not allowed in this install: {0}")]
    Role(RoleError),
    #[error("place refused: {0}")]
    Place(PlaceError),
    #[error("hours or rules refused: {0}")]
    Rule(RuleError),
    #[error("the clock failed: {0}")]
    Clock(ClockError),
    #[error("evidence package refused: {0}")]
    Package(PackageError),
    #[error("pay refused: {0}")]
    Pay(PayError),
    #[error("the phone failed to dial: {0}")]
    Telephony(TelephonyError),
    #[error("not a phone number: 7 to 15 digits, an optional leading +")]
    BadNumber,
    #[error("no trip with id {0}")]
    UnknownTrip(u64),
    #[error("the month is out of range")]
    BadDate,
}

fn owner(install: &Install) -> Result<(), EmployerError> {
    install.authorize(CommandKind::OwnerOnly).map_err(EmployerError::Role)
}

/// The employer's places (MOV-026). `PlaceBook` has no in-place edit, so an edit adds the new version and retires the old id
/// (old records keep pointing at the id they were made under); the shell re-registers `fences()` after any change.
#[derive(Clone, Debug, Default)]
pub struct EmployerPlaces {
    book: PlaceBook,
    retired: BTreeMap<PlaceId, PlaceId>,
}

impl EmployerPlaces {
    pub fn new() -> Self {
        Self::default()
    }

    /// A circle at a map point. `radius_m: None` takes the default; a given radius under the minimum is refused (MOV-047).
    pub fn create(
        &mut self,
        install: &Install,
        name: &str,
        kind: PlaceKind,
        centre: LatLon,
        radius_m: Option<u32>,
    ) -> Result<PlaceId, EmployerError> {
        owner(install)?;
        let radius = radius_m.map(|r| PlaceRadius::new(Metres::new(r))).transpose().map_err(EmployerError::Place)?;
        self.book.add_circle(name, kind, centre, radius).map_err(EmployerError::Place)
    }

    /// Edits a live place: the new version keeps the Wi-Fi list; the old id is retired. Returns the new id.
    pub fn edit(
        &mut self,
        install: &Install,
        id: PlaceId,
        name: &str,
        kind: PlaceKind,
        centre: LatLon,
        radius_m: u32,
    ) -> Result<PlaceId, EmployerError> {
        owner(install)?;
        if self.retired.contains_key(&id) {
            return Err(EmployerError::Place(PlaceError::UnknownPlace(id.get())));
        }
        let bssids = self.book.get(id).ok_or(EmployerError::Place(PlaceError::UnknownPlace(id.get())))?.bssids().to_vec();
        let radius = PlaceRadius::new(Metres::new(radius_m)).map_err(EmployerError::Place)?;
        let new = self.book.add_circle(name, kind, centre, Some(radius)).map_err(EmployerError::Place)?;
        self.book.set_bssids(new, bssids).map_err(EmployerError::Place)?;
        self.retired.insert(id, new);
        Ok(new)
    }

    pub fn live(&self) -> impl Iterator<Item = &Place> {
        self.book.list().iter().filter(|p| !self.retired.contains_key(&p.id()))
    }

    /// The circles the OS should watch now.
    pub fn fences(&self) -> Vec<Fence> {
        self.live().map(Place::fence).collect()
    }

    /// The shape of a live place, for the map editor.
    pub fn shape(&self, id: PlaceId) -> Option<&Shape> {
        self.live().find(|p| p.id() == id).map(Place::shape)
    }
}

/// How a figure on a screen was obtained (the caption under it, MOV-042).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// Counted from the duty punches.
    Punches,
    /// A trip drawn from the phone's own fixes.
    Breadcrumbs { samples: usize },
    /// A trip with no fixes between its ends: start and stop only.
    Estimate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripView {
    pub trip: Trip,
    pub provenance: Provenance,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayView {
    pub day: Date,
    pub hours: DayHours,
    pub trips: Vec<TripView>,
    pub provenance: Provenance,
}

/// What the employer screens read from: records already replayed by the caller.
#[derive(Clone, Copy, Debug)]
pub struct EmployerData<'a> {
    pub rules: &'a RuleBook,
    pub sessions: &'a [Session],
    pub trips: &'a [Trip],
    /// Holidays and leave by day; a day not listed is an ordinary day.
    pub off: &'a BTreeMap<Date, DayOff>,
}

fn trip_view(trip: &Trip) -> TripView {
    let samples = trip.waypoints.len();
    let provenance = if samples == 0 { Provenance::Estimate } else { Provenance::Breadcrumbs { samples } };
    TripView { trip: trip.clone(), provenance }
}

impl EmployerData<'_> {
    /// A day's hours and its trips (MOV-042 day detail).
    pub fn day(&self, install: &Install, day: Date) -> Result<DayView, EmployerError> {
        owner(install)?;
        let off = self.off.get(&day).copied().unwrap_or_default();
        let hours = day_hours(self.rules, day, self.sessions, off).map_err(EmployerError::Rule)?;
        let mut trips = Vec::new();
        for t in self.trips {
            if attribute(self.rules, t.start.at).map_err(EmployerError::Rule)?.day == day {
                trips.push(trip_view(t));
            }
        }
        Ok(DayView { day, hours, trips, provenance: Provenance::Punches })
    }

    /// Today, by the injected clock.
    pub fn today<C: Clock>(&self, install: &Install, clock: &C) -> Result<DayView, EmployerError> {
        owner(install)?;
        let now = clock.now().map_err(EmployerError::Clock)?;
        self.day(install, attribute(self.rules, now).map_err(EmployerError::Rule)?.day)
    }

    /// Every day of the month holding `any_day`, in order (the monthly grid).
    pub fn month(&self, install: &Install, any_day: Date) -> Result<Vec<DayView>, EmployerError> {
        owner(install)?;
        let (first, last) = (any_day.first_of_month(), any_day.last_of_month());
        let mut out = Vec::new();
        let mut d = first;
        while d <= last {
            out.push(self.day(install, d)?);
            d = d.checked_add(1.day()).map_err(|_| EmployerError::BadDate)?;
        }
        Ok(out)
    }

    pub fn trip(&self, install: &Install, id: TripId) -> Result<TripView, EmployerError> {
        owner(install)?;
        self.trips.iter().find(|t| t.id == id).map(trip_view).ok_or(EmployerError::UnknownTrip(id.get()))
    }
}

/// A phone number kept as the profile holds it: 7 to 15 digits, an optional leading `+` (PROF-004).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneNumber(String);

impl PhoneNumber {
    pub fn new(s: &str) -> Result<Self, EmployerError> {
        let digits = s.strip_prefix('+').unwrap_or(s);
        if (7..=15).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()) {
            Ok(Self(s.to_owned()))
        } else {
            Err(EmployerError::BadNumber)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One-tap call: the phone's own dialler through the `Telephony` port. Nothing else is touched: no network, no contacts.
pub fn call(phone: &impl Telephony, number: &PhoneNumber) -> Result<(), EmployerError> {
    phone.dial(number.as_str()).map_err(EmployerError::Telephony)
}

/// The link that opens a WhatsApp chat with the number, or `None` where WhatsApp is not installed (not offered).
pub fn whatsapp_link(number: &PhoneNumber, installed: bool) -> Option<String> {
    installed.then(|| format!("https://wa.me/{}", number.as_str().trim_start_matches('+')))
}

/// The weekly driving score for the employer (OR-1: the driver role never reaches it).
pub fn driving_score(install: &Install, trips: &[TripDrivingSummary]) -> Result<WeeklyScore, EmployerError> {
    owner(install)?;
    Ok(weekly_score(trips))
}

/// Re-checks an evidence package before it is shown or sent (structure only for now; md-flags owns the rest).
pub fn check_evidence(install: &Install, package: &EvidencePackage) -> Result<(), EmployerError> {
    owner(install)?;
    package.verify().map_err(EmployerError::Package)
}

/// One pay computation for the employer.
pub fn compute_pay(install: &Install, input: &PayInput) -> Result<PayResult, EmployerError> {
    owner(install)?;
    compute(input).map_err(EmployerError::Pay)
}
