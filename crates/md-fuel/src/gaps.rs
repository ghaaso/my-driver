//! Owner unit: md-fuel
//! The fuel gap between full fills (FUEL-008), the eight rule flags with the station check (FUEL-009, FUEL-038),
//! the statistical flags (FUEL-010), the provisional label and the confirm step (FUEL-011) and the immutable
//! bilingual evidence bundle (FUEL-012). Every flag goes to the employer; only a confirmed flag has a deduction (UR-10).

use std::collections::BTreeMap;

use md_types::geometry::{LatLon, Metres};
use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};

use crate::baseline::{
    EstimateSource, FullInterval, LitresPer100Km, MAD_TO_SIGMA, Stratum, StratumEstimate,
};
use crate::events::{FuelError, FuelEvent, Millilitres, PhotoHash};
use crate::odometer::{GpsDistance, OdometerGpsFlag, OdometerKm, compare_with_gps};
use crate::price::above_notified;
use crate::vehicles::Vehicle;

/// Text in both languages the employer and the driver read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bilingual {
    pub en: String,
    pub ur: String,
}

impl Bilingual {
    fn new(en: &str, ur: &str) -> Self {
        Self {
            en: en.to_owned(),
            ur: ur.to_owned(),
        }
    }
}

// ---- the fuel gap ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuelGap {
    /// The litres beyond the upper tolerance bound.
    pub litres: Millilitres,
    /// The most litres the interval's distance allows at the upper tolerance bound.
    pub expected_max: Millilitres,
    /// The gap litres at the intervals' own purchase price, rounded half up to the paisa.
    pub amount: Money,
}

/// The gap of a full-to-full interval: only the litres beyond the upper tolerance bound of consumption,
/// never the excess over the median, priced at what the interval's litres cost.
pub fn fuel_gap(
    interval: &FullInterval,
    estimate: &StratumEstimate,
) -> Result<Option<FuelGap>, FuelError> {
    // L/100 km x km = L; x 1000 = ml. Rounded up, so a rounding step never makes a gap.
    let expected_ml = (f64::from(interval.distance_km) * estimate.upper * 10.0).ceil();
    let expected_max = Millilitres::new(expected_ml as u32);
    let Some(gap_ml) = interval
        .litres
        .get()
        .checked_sub(expected_max.get())
        .filter(|g| *g > 0)
    else {
        return Ok(None);
    };
    let (price, gap, total) = (
        i128::from(interval.amount.minor()),
        i128::from(gap_ml),
        i128::from(interval.litres.get()),
    );
    let paisa =
        i64::try_from((price * gap * 2 + total) / (total * 2)).map_err(|_| FuelError::Overflow)?;
    Ok(Some(FuelGap {
        litres: Millilitres::new(gap_ml),
        expected_max,
        amount: Money::from_minor(paisa),
    }))
}

// ---- rule flags ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleFlag {
    OverTankCapacity,
    DoubleFill,
    OdometerNotIncreasing,
    OdometerGpsBand(OdometerGpsFlag),
    /// Not at a marked station, or the fix was poor or mocked.
    LocationSuspect,
    WrongFuelType,
    PriceAboveNotified,
    OffShift,
}

impl RuleFlag {
    pub const fn code(&self) -> &'static str {
        match self {
            RuleFlag::OverTankCapacity => "over_tank_capacity",
            RuleFlag::DoubleFill => "double_fill",
            RuleFlag::OdometerNotIncreasing => "odometer_not_increasing",
            RuleFlag::OdometerGpsBand(_) => "odometer_gps_band",
            RuleFlag::LocationSuspect => "location_suspect",
            RuleFlag::WrongFuelType => "wrong_fuel_type",
            RuleFlag::PriceAboveNotified => "price_above_notified",
            RuleFlag::OffShift => "off_shift",
        }
    }

    pub fn rule_text(&self) -> Bilingual {
        match self {
            RuleFlag::OverTankCapacity => Bilingual::new(
                "The litres bought are more than the tank can hold.",
                "خریدا گیا ایندھن ٹینک کی گنجائش سے زیادہ ہے۔",
            ),
            RuleFlag::DoubleFill => Bilingual::new(
                "Two fills within a short time together come close to a full tank.",
                "کم وقت میں دو بار ایندھن بھروایا گیا جو مل کر تقریباً پورا ٹینک بنتا ہے۔",
            ),
            RuleFlag::OdometerNotIncreasing => Bilingual::new(
                "The odometer reading is lower than the previous reading.",
                "میٹر کی ریڈنگ پچھلی ریڈنگ سے کم ہے۔",
            ),
            RuleFlag::OdometerGpsBand(OdometerGpsFlag::PhoneNotWithCar) => Bilingual::new(
                "The odometer moved far more than the phone's GPS saw: the phone was not with the car.",
                "میٹر جی پی ایس سے کہیں زیادہ چلا: فون گاڑی کے ساتھ نہیں تھا۔",
            ),
            RuleFlag::OdometerGpsBand(OdometerGpsFlag::OdometerLow) => Bilingual::new(
                "The odometer moved far less than the phone's GPS saw: the odometer may read low.",
                "میٹر جی پی ایس سے کہیں کم چلا: ہو سکتا ہے میٹر کم دکھا رہا ہو۔",
            ),
            RuleFlag::LocationSuspect => Bilingual::new(
                "The fill was not at a marked fuel station, or the location fix was poor or mocked.",
                "ایندھن نشان زدہ پمپ پر نہیں بھروایا گیا، یا لوکیشن کمزور یا جعلی تھی۔",
            ),
            RuleFlag::WrongFuelType => Bilingual::new(
                "The fuel type differs from the vehicle's fuel type.",
                "ایندھن کی قسم گاڑی کی قسم سے مختلف ہے۔",
            ),
            RuleFlag::PriceAboveNotified => Bilingual::new(
                "The price per litre is above the official notified price.",
                "فی لیٹر قیمت سرکاری نوٹیفائیڈ قیمت سے زیادہ ہے۔",
            ),
            RuleFlag::OffShift => Bilingual::new(
                "The fill was made outside the driver's shift.",
                "ایندھن ڈرائیور کی شفٹ سے باہر بھروایا گیا۔",
            ),
        }
    }
}

/// An employer-marked fuel station (a named place, MOV-017): a circle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StationPlace {
    pub centre: LatLon,
    pub radius: Metres,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftWindow {
    pub start: Timestamp,
    pub end: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationCheck {
    /// The household has marked no station: the check is skipped and the bundle says so.
    Skipped,
    AtStation,
    NotAtStation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleParams {
    /// Two fills this close in time may be a double fill.
    pub double_fill_window: Minutes,
    /// ...when together they reach this share of the tank, in thousandths.
    pub near_capacity_permille: u32,
    /// A fix with a larger accuracy radius is poor.
    pub poor_accuracy: Metres,
}

impl Default for RuleParams {
    fn default() -> Self {
        Self {
            double_fill_window: Minutes::new(30),
            near_capacity_permille: 900,
            poor_accuracy: Metres::new(50),
        }
    }
}

/// Everything the rule flags read about one fill.
#[derive(Clone, Copy, Debug)]
pub struct RuleContext<'a> {
    pub vehicle: &'a Vehicle,
    pub event: &'a FuelEvent,
    pub previous_fill: Option<&'a FuelEvent>,
    /// The reading before this fill's, if any.
    pub previous_odometer: Option<OdometerKm>,
    /// The phone's distance since that reading, if the phone has one.
    pub gps: Option<GpsDistance>,
    pub stations: &'a [StationPlace],
    /// The shift open at the fill, if any: a fill with no open shift is off-shift.
    pub shift: Option<ShiftWindow>,
    /// The notified price per litre in force, if the list has one.
    pub notified_price: Option<Money>,
    pub params: &'a RuleParams,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleOutcome {
    pub flags: Vec<RuleFlag>,
    pub station_check: StationCheck,
}

/// Notes the bundle must carry about how the checks ran.
pub fn notes_for(outcome: &RuleOutcome) -> Vec<Bilingual> {
    match outcome.station_check {
        StationCheck::Skipped => vec![Bilingual::new(
            "no station source: the household has marked no fuel station, so the location check was skipped.",
            "پمپ کا کوئی ذریعہ نہیں: گھرانے نے کوئی پمپ نشان زد نہیں کیا، اس لیے لوکیشن کی جانچ چھوڑ دی گئی۔",
        )],
        _ => Vec::new(),
    }
}

pub fn rule_flags(ctx: &RuleContext<'_>) -> RuleOutcome {
    let (event, p) = (ctx.event, ctx.params);
    let mut flags = Vec::new();
    if event.litres() > ctx.vehicle.tank_capacity() {
        flags.push(RuleFlag::OverTankCapacity);
    }
    if let Some(prev) = ctx.previous_fill {
        let apart_ms = event.capture().at.unix_millis() - prev.capture().at.unix_millis();
        let window_ms = i64::from(p.double_fill_window.get()) * 60_000;
        let together = u64::from(event.litres().get()) + u64::from(prev.litres().get());
        let near =
            u64::from(ctx.vehicle.tank_capacity().get()) * u64::from(p.near_capacity_permille);
        if (0..=window_ms).contains(&apart_ms) && together * 1000 >= near {
            flags.push(RuleFlag::DoubleFill);
        }
    }
    if let Some(prev) = ctx.previous_odometer {
        match event.odometer().km.since(prev) {
            None => flags.push(RuleFlag::OdometerNotIncreasing),
            Some(delta_km) => {
                if let Some(band) = ctx.gps.and_then(|gps| compare_with_gps(delta_km, &gps)) {
                    flags.push(RuleFlag::OdometerGpsBand(band));
                }
            }
        }
    }
    let station_check = station_check(event, ctx.stations);
    let bad_fix = event.capture().mock_location || event.capture().accuracy > p.poor_accuracy;
    if bad_fix || station_check == StationCheck::NotAtStation {
        flags.push(RuleFlag::LocationSuspect);
    }
    if event.fuel_type() != ctx.vehicle.fuel_type() {
        flags.push(RuleFlag::WrongFuelType);
    }
    if ctx
        .notified_price
        .is_some_and(|n| above_notified(event.amount(), event.litres(), n))
    {
        flags.push(RuleFlag::PriceAboveNotified);
    }
    let at = event.capture().at;
    if !ctx.shift.is_some_and(|s| s.start <= at && at <= s.end) {
        flags.push(RuleFlag::OffShift);
    }
    RuleOutcome {
        flags,
        station_check,
    }
}

fn station_check(event: &FuelEvent, stations: &[StationPlace]) -> StationCheck {
    if stations.is_empty() {
        return StationCheck::Skipped;
    }
    let here = event.capture().location;
    let inside = stations
        .iter()
        .any(|s| distance_metres(here, s.centre) <= f64::from(s.radius.get()));
    if inside {
        StationCheck::AtStation
    } else {
        StationCheck::NotAtStation
    }
}

/// Equirectangular distance in metres; within a fraction of a percent over the few hundred metres of a station circle.
fn distance_metres(a: LatLon, b: LatLon) -> f64 {
    const EARTH_RADIUS_M: f64 = 6_371_000.0;
    let deg = |e7: i32| f64::from(e7) / 1e7;
    let (lat_a, lat_b) = (
        deg(a.lat().e7()).to_radians(),
        deg(b.lat().e7()).to_radians(),
    );
    let dx = (deg(a.lon().e7()) - deg(b.lon().e7())).to_radians() * ((lat_a + lat_b) / 2.0).cos();
    (dx * dx + (lat_a - lat_b).powi(2)).sqrt() * EARTH_RADIUS_M
}

// ---- statistical flags ----

/// The parameters are configurable (FUEL-010).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatParams {
    /// A modified z-score above this is labelled.
    pub z_label: f64,
    /// CUSUM reference value, in sigma: half the shift to detect.
    pub cusum_k: f64,
    /// CUSUM decision limit, in sigma.
    pub cusum_h: f64,
}

impl Default for StatParams {
    fn default() -> Self {
        Self {
            z_label: 3.5,
            cusum_k: 0.5,
            cusum_h: 4.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StatFlag {
    /// Interval `index` consumed far more than the baseline.
    ModifiedZ { index: usize, z: f64 },
    /// Consumption drifted above the baseline; the sum crossed the limit at interval `index`.
    Cusum { index: usize, sum: f64 },
}

impl StatFlag {
    pub const fn code(&self) -> &'static str {
        match self {
            StatFlag::ModifiedZ { .. } => "modified_z",
            StatFlag::Cusum { .. } => "cusum",
        }
    }

    pub fn rule_text(&self) -> Bilingual {
        match self {
            StatFlag::ModifiedZ { .. } => Bilingual::new(
                "This interval's consumption is far above the vehicle's usual (modified z-score over the limit).",
                "اس وقفے کی کھپت گاڑی کی عام کھپت سے بہت زیادہ ہے۔",
            ),
            StatFlag::Cusum { .. } => Bilingual::new(
                "Consumption has drifted above the usual over several fills in a row.",
                "کئی بھرائیوں سے کھپت مسلسل معمول سے اوپر جا رہی ہے۔",
            ),
        }
    }
}

/// `0.6745 * (x - median) / MAD`: the modified z-score.
pub fn modified_z(x: f64, median: f64, mad: f64) -> f64 {
    0.6745 * (x - median) / mad
}

/// Statistical flags over a stratum's consecutive intervals, oldest first, against its estimate.
/// Only unusually high consumption flags: low consumption is not a loss of fuel.
pub fn statistical_flags(
    values: &[LitresPer100Km],
    estimate: &StratumEstimate,
    params: &StatParams,
) -> Vec<StatFlag> {
    let (median, sigma) = (estimate.median.get(), MAD_TO_SIGMA * estimate.mad);
    let mut flags = Vec::new();
    let mut cusum = 0.0_f64;
    for (index, value) in values.iter().enumerate() {
        let z = modified_z(value.get(), median, estimate.mad);
        if z > params.z_label {
            flags.push(StatFlag::ModifiedZ { index, z });
        }
        cusum = (cusum + (value.get() - median) / sigma - params.cusum_k).max(0.0);
        if cusum > params.cusum_h {
            flags.push(StatFlag::Cusum { index, sum: cusum });
            cusum = 0.0;
        }
    }
    flags
}

// ---- flags to the employer ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlagKind {
    Rule(RuleFlag),
    Stat(StatFlag),
}

impl FlagKind {
    pub const fn code(&self) -> &'static str {
        match self {
            FlagKind::Rule(f) => f.code(),
            FlagKind::Stat(f) => f.code(),
        }
    }
}

/// "Baseline provisional": fewer intervals than needed back a statistical flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provisional {
    pub intervals: usize,
}

/// A flag on its way to the employer. It offers confirm and carries no deduction: the amount exists only
/// after `confirm`, so no deduction can post without the employer's confirmation (UR-10).
#[derive(Clone, Debug, PartialEq)]
pub struct PendingFlag {
    event: EventId,
    kind: FlagKind,
    provisional: Option<Provisional>,
    amount: Money,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmedFlag {
    event: EventId,
    kind: FlagKind,
    amount: Money,
}

impl PendingFlag {
    /// A statistical flag from a stratum with fewer than the needed intervals is labelled provisional with the count.
    pub fn new(event: EventId, kind: FlagKind, estimate: &StratumEstimate, amount: Money) -> Self {
        let provisional = match kind {
            FlagKind::Stat(_) if estimate.provisional => Some(Provisional {
                intervals: estimate.n,
            }),
            _ => None,
        };
        Self {
            event,
            kind,
            provisional,
            amount,
        }
    }

    pub fn kind(&self) -> &FlagKind {
        &self.kind
    }

    pub fn provisional(&self) -> Option<Provisional> {
        self.provisional
    }

    /// Every flag offers the employer a confirm option.
    pub const fn offers_confirm(&self) -> bool {
        true
    }

    pub fn confirm(self) -> ConfirmedFlag {
        ConfirmedFlag {
            event: self.event,
            kind: self.kind,
            amount: self.amount,
        }
    }
}

impl ConfirmedFlag {
    pub fn event(&self) -> EventId {
        self.event
    }

    pub fn kind(&self) -> &FlagKind {
        &self.kind
    }

    /// The amount a deduction entry may carry; the ledger writes it, never this crate.
    pub fn deduction(&self) -> Money {
        self.amount
    }
}

// ---- the evidence bundle ----

#[derive(Clone, Debug, PartialEq)]
pub struct BaselineSummary {
    pub stratum: Stratum,
    pub median: LitresPer100Km,
    pub lower: f64,
    pub upper: f64,
    pub n: usize,
    pub source: EstimateSource,
}

impl BaselineSummary {
    pub fn of(stratum: Stratum, estimate: &StratumEstimate) -> Self {
        Self {
            stratum,
            median: estimate.median,
            lower: estimate.lower,
            upper: estimate.upper,
            n: estimate.n,
            source: estimate.source,
        }
    }
}

/// The parts of a bundle (FUEL-012).
#[derive(Clone, Debug, PartialEq)]
pub struct BundleParts {
    pub event: EventId,
    pub flag_code: &'static str,
    pub readings: Vec<OdometerKm>,
    pub photos: Vec<PhotoHash>,
    pub trace: Option<GpsDistance>,
    pub baseline: BaselineSummary,
    pub arithmetic: Bilingual,
    pub rule_text: Bilingual,
    pub notes: Vec<Bilingual>,
}

/// A flag's evidence, immutable once made: there is no setter and the book refuses a second bundle for the same flag.
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceBundle(BundleParts);

impl EvidenceBundle {
    pub fn new(parts: BundleParts) -> Self {
        Self(parts)
    }

    pub fn parts(&self) -> &BundleParts {
        &self.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct EvidenceBook(BTreeMap<(EventId, &'static str), EvidenceBundle>);

impl EvidenceBook {
    pub fn seal(&mut self, bundle: EvidenceBundle) -> Result<(), FuelError> {
        let key = (bundle.0.event, bundle.0.flag_code);
        if self.0.contains_key(&key) {
            return Err(FuelError::BundleSealed);
        }
        self.0.insert(key, bundle);
        Ok(())
    }

    pub fn get(&self, event: EventId, flag_code: &'static str) -> Option<&EvidenceBundle> {
        self.0.get(&(event, flag_code))
    }
}

/// The arithmetic of a gap, in both languages.
pub fn gap_arithmetic(
    interval: &FullInterval,
    estimate: &StratumEstimate,
    gap: &FuelGap,
) -> Bilingual {
    let (km, bought, allowed, beyond, paisa) = (
        interval.distance_km,
        interval.litres.get(),
        gap.expected_max.get(),
        gap.litres.get(),
        gap.amount.minor(),
    );
    Bilingual {
        en: format!(
            "Bought {bought} ml over {km} km. At the upper bound of {:.2} L/100 km at most {allowed} ml is expected. \
             {beyond} ml beyond it, {paisa} paisa at the purchase price.",
            estimate.upper
        ),
        ur: format!(
            "{km} کلومیٹر میں {bought} ملی لیٹر خریدا گیا۔ بالائی حد {:.2} لیٹر فی 100 کلومیٹر پر زیادہ سے زیادہ {allowed} ملی لیٹر متوقع تھا۔ \
             اس سے {beyond} ملی لیٹر زیادہ، خریداری کی قیمت پر {paisa} پیسے۔",
            estimate.upper
        ),
    }
}
