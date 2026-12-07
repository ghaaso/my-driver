//! Owner unit: md-fuel
//! One test per R1 id of the md-fuel row (MODULE-MAP section 4); the doc comment is the criterion sentence.

use md_fuel::baseline::{
    Baseline, EstimateSource, FullInterval, LitresPer100Km, Season, Stratum, UrbanBand,
    intervals_from_events,
};
use md_fuel::events::{
    CaptureStamp, CapturedPhoto, ChainHash, ChainLink, ElapsedMs, FuelBook, FuelError, FuelEvent,
    FuelEventDraft, FuelLog, Millilitres, PHOTO_MAX_BYTES, PhotoHash, PhotoRole, PhotoSource,
    PhotoVerdict, StoredPhoto, check_stored_photo,
};
use md_fuel::gaps::{
    BaselineSummary, BundleParts, EvidenceBook, EvidenceBundle, FlagKind, PendingFlag, RuleContext,
    RuleFlag, RuleParams, ShiftWindow, StatFlag, StatParams, StationCheck, StationPlace, fuel_gap,
    gap_arithmetic, notes_for, rule_flags, statistical_flags,
};
use md_fuel::odometer::{
    GpsDistance, OdometerGpsFlag, OdometerHistory, OdometerKm, OdometerReading, ReadingKind,
    compare_with_gps,
};
use md_fuel::price::{PriceList, PriceVerdict};
use md_fuel::vehicles::Fleet;
use md_fuel::vehicles::{
    DriverId, Fence, FuelType, ReferencePhotos, ServiceEntry, Vehicle, VehicleId,
};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::Timestamp;

const T0: i64 = 1_700_000_000_000;
const MIN: i64 = 60_000;
/// PKR 300 per litre, in paisa.
const PRICE_PER_L: i64 = 30_000;
const STATION: (i32, i32) = (311_000_000, 743_000_000);

fn at(minutes: i64) -> Timestamp {
    Timestamp::from_unix_millis(T0 + minutes * MIN)
}

fn pt(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(
        Latitude::from_e7(lat_e7).unwrap(),
        Longitude::from_e7(lon_e7).unwrap(),
    )
}

fn photo(b: u8) -> CapturedPhoto {
    CapturedPhoto {
        hash: PhotoHash([b; 32]),
        source: PhotoSource::InAppCamera,
    }
}

const V1: VehicleId = VehicleId::from_u128(1);
const V2: VehicleId = VehicleId::from_u128(2);
const DRIVER_A: DriverId = DriverId::from_u128(10);
const DRIVER_B: DriverId = DriverId::from_u128(11);

fn rated(l_per_100: f64) -> LitresPer100Km {
    LitresPer100Km::new(l_per_100).unwrap()
}

fn vehicle(id: VehicleId, tank_l: u32, fuel: FuelType) -> Vehicle {
    let photos = ReferencePhotos {
        plate: PhotoHash([0xA1; 32]),
        dashboard: PhotoHash([0xA2; 32]),
    };
    Vehicle::new(
        id,
        Millilitres::from_litres(tank_l),
        fuel,
        rated(8.0),
        photos,
    )
    .unwrap()
}

/// A draft at the station, accurate, not mocked, petrol, PKR 300 per litre.
fn draft(n: u128, litres_ml: u32, full: bool, km: u32, minutes: i64) -> FuelEventDraft {
    FuelEventDraft {
        id: EventId::from_u128(n),
        vehicle: V1,
        driver: DRIVER_A,
        litres: Millilitres::new(litres_ml),
        amount: Money::from_minor(i64::from(litres_ml) * PRICE_PER_L / 1000),
        fuel_type: FuelType::Petrol,
        full,
        odometer_km: OdometerKm::new(km),
        odometer_photo: photo(1),
        pump_photo: photo(2),
        receipt_photo: Some(photo(3)),
        capture: CaptureStamp {
            elapsed: ElapsedMs(u64::try_from(minutes).unwrap() * 60_000),
            at: at(minutes),
            location: pt(STATION.0, STATION.1),
            accuracy: Metres::new(10),
            mock_location: false,
        },
    }
}

fn event(n: u128, litres_ml: u32, full: bool, km: u32, minutes: i64) -> FuelEvent {
    FuelEvent::record(draft(n, litres_ml, full, km, minutes)).unwrap()
}

fn interval(urban: UrbanBand, distance_km: u32, litres_ml: u32) -> FullInterval {
    FullInterval {
        stratum: Stratum {
            urban,
            season: Season::Hot,
        },
        distance_km,
        litres: Millilitres::new(litres_ml),
        amount: Money::from_minor(i64::from(litres_ml) * PRICE_PER_L / 1000),
        closed_at: at(0),
    }
}

const URBAN_HOT: Stratum = Stratum {
    urban: UrbanBand::Urban,
    season: Season::Hot,
};

/// Intervals of 100 km whose consumption is the given L/100 km values.
fn baseline_of(values: &[f64]) -> Baseline {
    let mut b = Baseline::new(rated(8.0));
    for v in values {
        b.add_interval(interval(UrbanBand::Urban, 100, (v * 1000.0) as u32));
    }
    b
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A stand-in chain hash (FNV-1a over four lanes); the core passes SHA-256.
struct TestHash;

impl ChainHash for TestHash {
    fn link(&self, prev: &ChainLink, entry: &[u8]) -> ChainLink {
        let mut out = [0u8; 32];
        for lane in 0..4u64 {
            let mut h = 0xcbf2_9ce4_8422_2325u64 ^ lane;
            for b in prev.iter().chain(entry) {
                h ^= u64::from(*b);
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
            out[lane as usize * 8..][..8].copy_from_slice(&h.to_be_bytes());
        }
        out
    }
}

/// The core records each fuel event with litres, amount, fuel type, full flag, odometer photo, pump-display
/// photo (receipt photo when issued), in-app camera only, hashed at capture. A saved fuel event holds all
/// listed fields and photo hashes; a gallery import is refused.
#[test]
fn fuel_001() {
    let e = event(1, 30_000, true, 1500, 0);
    assert_eq!(e.litres(), Millilitres::new(30_000));
    assert_eq!(e.amount(), Money::from_minor(900_000));
    assert_eq!(e.fuel_type(), FuelType::Petrol);
    assert!(e.is_full());
    assert_eq!(e.odometer().km, OdometerKm::new(1500));
    assert_eq!(e.odometer().photo, PhotoHash([1; 32]));
    assert_eq!(e.pump_photo(), PhotoHash([2; 32]));
    assert_eq!(e.receipt_photo(), Some(PhotoHash([3; 32])));
    assert_eq!(e.photo_hashes().len(), 3);

    let gallery = |b: u8| CapturedPhoto {
        hash: PhotoHash([b; 32]),
        source: PhotoSource::Gallery,
    };
    let mut d = draft(2, 30_000, true, 1500, 0);
    d.odometer_photo = gallery(1);
    assert_eq!(
        FuelEvent::record(d),
        Err(FuelError::GalleryPhoto(PhotoRole::Odometer))
    );
    let mut d = draft(2, 30_000, true, 1500, 0);
    d.pump_photo = gallery(2);
    assert_eq!(
        FuelEvent::record(d),
        Err(FuelError::GalleryPhoto(PhotoRole::PumpDisplay))
    );
    let mut d = draft(2, 30_000, true, 1500, 0);
    d.receipt_photo = Some(gallery(3));
    assert_eq!(
        FuelEvent::record(d),
        Err(FuelError::GalleryPhoto(PhotoRole::Receipt))
    );
    let mut d = draft(2, 30_000, true, 1500, 0);
    d.receipt_photo = None;
    assert_eq!(FuelEvent::record(d).unwrap().receipt_photo(), None);
    assert_eq!(
        FuelEvent::record(draft(3, 0, true, 1500, 0)),
        Err(FuelError::ZeroLitres)
    );
}

/// Each fuel event carries an elapsed-realtime stamp, a location, its accuracy radius and the mock-location flag.
/// A fuel event record contains stamp, location, accuracy radius and mock flag.
#[test]
fn fuel_002() {
    let mut d = draft(1, 30_000, true, 1500, 5);
    d.capture.mock_location = true;
    d.capture.accuracy = Metres::new(35);
    let e = FuelEvent::record(d).unwrap();
    let c = e.capture();
    assert_eq!(c.elapsed, ElapsedMs(5 * 60_000));
    assert_eq!(c.location, pt(STATION.0, STATION.1));
    assert_eq!(c.accuracy, Metres::new(35));
    assert!(c.mock_location);
}

/// The core records an odometer photo reading at each shift start, shift end and fuel event, and refuses a
/// reading lower than the previous one. A reading below the previous one is refused; readings are stored at
/// shift start, shift end and fuel events.
#[test]
fn fuel_003() {
    let reading = |km, kind, m| OdometerReading {
        km: OdometerKm::new(km),
        kind,
        at: at(m),
        photo: PhotoHash([9; 32]),
    };
    let mut h = OdometerHistory::default();
    h.record(reading(1000, ReadingKind::ShiftStart, 0)).unwrap();
    h.record(reading(1050, ReadingKind::FuelEvent, 30)).unwrap();
    h.record(reading(1100, ReadingKind::ShiftEnd, 60)).unwrap();
    assert_eq!(
        h.record(reading(1090, ReadingKind::ShiftStart, 90)),
        Err(FuelError::OdometerBackwards {
            previous: OdometerKm::new(1100),
            got: OdometerKm::new(1090)
        })
    );
    h.record(reading(1100, ReadingKind::ShiftStart, 90))
        .unwrap();
    let kinds: Vec<_> = h.readings().iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            ReadingKind::ShiftStart,
            ReadingKind::FuelEvent,
            ReadingKind::ShiftEnd,
            ReadingKind::ShiftStart
        ]
    );
}

/// The vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard reference photos.
/// A vehicle profile saves and returns all four items.
#[test]
fn fuel_004() {
    let photos = ReferencePhotos {
        plate: PhotoHash([7; 32]),
        dashboard: PhotoHash([8; 32]),
    };
    let v = Vehicle::new(
        V1,
        Millilitres::from_litres(45),
        FuelType::Diesel,
        rated(9.0),
        photos,
    )
    .unwrap();
    assert_eq!(v.tank_capacity(), Millilitres::new(45_000));
    assert_eq!(v.fuel_type(), FuelType::Diesel);
    assert!(close(v.rated_economy().get(), 9.0));
    assert_eq!(v.reference_photos(), photos);
    let zero = Vehicle::new(
        V1,
        Millilitres::new(0),
        FuelType::Diesel,
        rated(9.0),
        photos,
    );
    assert_eq!(zero, Err(FuelError::InvalidValue("tank capacity")));
}

/// For each interval the core compares odometer distance with GPS distance and flags a mismatch outside the
/// band as "phone not with car" or "odometer low". A fixture with odometer and GPS distance outside the band
/// raises the flag; inside the band raises none.
#[test]
fn fuel_006() {
    let gps = |metres, band_metres| GpsDistance {
        metres,
        band_metres,
        coverage_permille: 950,
    };
    assert_eq!(compare_with_gps(100, &gps(100_000, 2_000)), None);
    assert_eq!(compare_with_gps(100, &gps(102_500, 2_000)), None);
    assert_eq!(
        compare_with_gps(100, &gps(40_000, 2_000)),
        Some(OdometerGpsFlag::PhoneNotWithCar)
    );
    assert_eq!(
        compare_with_gps(100, &gps(130_000, 3_000)),
        Some(OdometerGpsFlag::OdometerLow)
    );
}

/// The core keeps a per-vehicle consumption baseline from full-to-full intervals (median, MAD), stratified by
/// urban share and season, with the rated figure and a wide band as the prior. Full-to-full fixtures produce a
/// median and MAD per stratum; with no intervals the rated figure and a wide band are used.
#[test]
fn fuel_007() {
    let b = baseline_of(&[7.0, 7.5, 8.0, 8.5, 9.0]);
    let est = b.estimate(URBAN_HOT);
    assert!(close(est.median.get(), 8.0) && close(est.mad, 0.5));
    assert_eq!(
        (est.n, est.source, est.provisional),
        (5, EstimateSource::Measured, false)
    );
    assert!(close(est.median.km_per_litre(), 12.5));
    assert!(est.lower < 8.0 && 8.0 < est.upper);

    // fewer than five intervals still give a median, labelled provisional
    assert!(
        baseline_of(&[7.0, 8.0, 9.0, 8.0])
            .estimate(URBAN_HOT)
            .provisional
    );

    // another stratum has no intervals: the rated figure with a wide band
    let other = b.estimate(Stratum {
        urban: UrbanBand::Highway,
        season: Season::Cold,
    });
    assert_eq!((other.n, other.source), (0, EstimateSource::RatedPrior));
    assert!(close(other.median.get(), 8.0));
    assert!(other.upper > 8.0 * 1.3 && other.lower < 8.0 * 0.7);
}

/// The core computes a fuel gap only between full fills, as the litres beyond the upper tolerance bound, in
/// litres and PKR at the litres' purchase price. A fixture with a partial fill gives no gap; a full-to-full
/// fixture gives litres and PKR at purchase price.
#[test]
fn fuel_008() {
    let est = Baseline::new(rated(6.0)).estimate(URBAN_HOT);
    let stratum = |_: &FuelEvent| URBAN_HOT;

    // a partial fill after the last full fill makes no interval, so no gap
    let open = [
        event(1, 40_000, true, 1000, 0),
        event(2, 20_000, false, 1300, 60),
    ];
    assert!(intervals_from_events(&open, stratum).unwrap().is_empty());

    // full 1000 km, partial 20 L at 1300 km, full 30 L at 1500 km: 50 L over 500 km
    let events = [
        event(1, 40_000, true, 1000, 0),
        event(2, 20_000, false, 1300, 60),
        event(3, 30_000, true, 1500, 120),
    ];
    let intervals = intervals_from_events(&events, stratum).unwrap();
    assert_eq!(intervals.len(), 1);
    let i = intervals[0];
    assert_eq!(
        (i.distance_km, i.litres, i.amount),
        (500, Millilitres::new(50_000), Money::from_minor(1_500_000))
    );

    let gap = fuel_gap(&i, &est).unwrap().unwrap();
    assert_eq!(gap.litres.get() + gap.expected_max.get(), 50_000);
    assert!(
        (7_990..=8_010).contains(&gap.litres.get()),
        "about 8 L beyond the 8.4 L/100 km bound: {gap:?}"
    );
    let want = (1_500_000 * i128::from(gap.litres.get()) * 2 + 50_000) / 100_000;
    assert_eq!(i128::from(gap.amount.minor()), want);

    // within tolerance: no gap
    let frugal = FullInterval {
        litres: Millilitres::new(40_000),
        ..i
    };
    assert_eq!(fuel_gap(&frugal, &est).unwrap(), None);
}

struct Case {
    vehicle: Vehicle,
    event: FuelEvent,
    previous_fill: Option<FuelEvent>,
    previous_odometer: Option<OdometerKm>,
    gps: Option<GpsDistance>,
    stations: Vec<StationPlace>,
    shift: Option<ShiftWindow>,
    notified: Option<Money>,
}

impl Case {
    /// A clean fill: 30 L at the station, odometer up 500 km, inside the shift, at the notified price.
    fn clean() -> Self {
        Self {
            vehicle: vehicle(V1, 50, FuelType::Petrol),
            event: event(10, 30_000, true, 1500, 60),
            previous_fill: None,
            previous_odometer: Some(OdometerKm::new(1000)),
            gps: Some(GpsDistance {
                metres: 500_000,
                band_metres: 5_000,
                coverage_permille: 980,
            }),
            stations: vec![StationPlace {
                centre: pt(STATION.0, STATION.1),
                radius: Metres::new(100),
            }],
            shift: Some(ShiftWindow {
                start: at(-60),
                end: at(480),
            }),
            notified: Some(Money::from_minor(31_000)),
        }
    }

    fn flags(&self) -> Vec<RuleFlag> {
        self.outcome().flags
    }

    fn outcome(&self) -> md_fuel::gaps::RuleOutcome {
        let params = RuleParams::default();
        rule_flags(&RuleContext {
            vehicle: &self.vehicle,
            event: &self.event,
            previous_fill: self.previous_fill.as_ref(),
            previous_odometer: self.previous_odometer,
            gps: self.gps,
            stations: &self.stations,
            shift: self.shift,
            notified_price: self.notified,
            params: &params,
        })
    }
}

/// The core raises the D6 rule flags: tank capacity, double fill, odometer not increasing, odometer-vs-GPS
/// band, location not at a station or poor/mocked fix, fuel type, price above notified price, off-shift fill.
/// Each of the eight conditions has a fixture that raises exactly its flag; with no station place in the
/// household the location-not-at-station check is skipped and the bundle says "no station source".
#[test]
fn fuel_009() {
    assert_eq!(Case::clean().flags(), []);

    let mut c = Case::clean();
    c.event = event(10, 55_000, true, 1500, 60);
    assert_eq!(c.flags(), [RuleFlag::OverTankCapacity]);

    let mut c = Case::clean();
    c.previous_fill = Some(event(9, 25_000, false, 1490, 50));
    c.event = event(10, 22_000, true, 1500, 60);
    assert_eq!(c.flags(), [RuleFlag::DoubleFill]);

    let mut c = Case::clean();
    c.previous_odometer = Some(OdometerKm::new(1600));
    assert_eq!(c.flags(), [RuleFlag::OdometerNotIncreasing]);

    let mut c = Case::clean();
    c.gps = Some(GpsDistance {
        metres: 100_000,
        band_metres: 2_000,
        coverage_permille: 900,
    });
    assert_eq!(
        c.flags(),
        [RuleFlag::OdometerGpsBand(OdometerGpsFlag::PhoneNotWithCar)]
    );

    let mut c = Case::clean();
    let mut d = draft(10, 30_000, true, 1500, 60);
    d.capture.mock_location = true;
    c.event = FuelEvent::record(d).unwrap();
    assert_eq!(c.flags(), [RuleFlag::LocationSuspect]);

    let mut c = Case::clean();
    let mut d = draft(10, 30_000, true, 1500, 60);
    d.fuel_type = FuelType::Diesel;
    c.event = FuelEvent::record(d).unwrap();
    assert_eq!(c.flags(), [RuleFlag::WrongFuelType]);

    let mut c = Case::clean();
    let mut d = draft(10, 30_000, true, 1500, 60);
    d.amount = Money::from_minor(35_000 * 30);
    c.event = FuelEvent::record(d).unwrap();
    assert_eq!(c.flags(), [RuleFlag::PriceAboveNotified]);

    let mut c = Case::clean();
    c.shift = None;
    assert_eq!(c.flags(), [RuleFlag::OffShift]);
    c.shift = Some(ShiftWindow {
        start: at(-600),
        end: at(-300),
    });
    assert_eq!(c.flags(), [RuleFlag::OffShift]);

    // no station place: the check is skipped, no location flag, and the bundle note says so
    let mut c = Case::clean();
    c.stations.clear();
    let out = c.outcome();
    assert_eq!(
        (out.flags.as_slice(), out.station_check),
        ([].as_slice(), StationCheck::Skipped)
    );
    assert!(
        notes_for(&out)
            .iter()
            .any(|n| n.en.contains("no station source"))
    );
}

/// The core raises statistical flags with a modified z-score per interval (label above 3.5) and a tabular
/// CUSUM on residuals, with configurable parameters. A fixture interval with modified z above 3.5 is flagged;
/// a CUSUM drift fixture is flagged; parameters are configurable.
#[test]
fn fuel_010() {
    let est = baseline_of(&[7.0, 7.5, 8.0, 8.5, 9.0]).estimate(URBAN_HOT);
    let series = |v: &[f64]| v.iter().map(|x| rated(*x)).collect::<Vec<_>>();
    let params = StatParams::default();

    let flags = statistical_flags(&series(&[8.0, 12.0, 9.5]), &est, &params);
    // the 12.0 interval is flagged by z; a jump that large also crosses the CUSUM limit in one step
    assert!(
        matches!(flags.as_slice(), [StatFlag::ModifiedZ { index: 1, z }, StatFlag::Cusum { index: 1, .. }] if *z > 3.5),
        "{flags:?}"
    );
    assert!(statistical_flags(&series(&[8.0, 9.5, 8.0]), &est, &params).is_empty());

    // eight intervals each 1 L/100 km high: z is 1.35 each, but the CUSUM crosses its limit at the sixth
    let drift = series(&[9.0; 8]);
    let flags = statistical_flags(&drift, &est, &params);
    assert!(
        matches!(flags.as_slice(), [StatFlag::Cusum { index: 5, .. }]),
        "{flags:?}"
    );

    // configurable: a lower z label also flags the drifting intervals; an unreachable limit silences the CUSUM
    let strict = StatParams {
        z_label: 1.0,
        cusum_h: 1_000.0,
        ..params
    };
    let flags = statistical_flags(&drift, &est, &strict);
    assert_eq!(flags.len(), 8);
    assert!(
        flags
            .iter()
            .all(|f| matches!(f, StatFlag::ModifiedZ { .. }))
    );
}

/// Statistical flags reach the employer with the confirm option from the first interval; until a vehicle has
/// about 5 full-to-full intervals in the stratum each such flag is labelled "baseline provisional" with its
/// interval count. With fewer than 5 intervals a statistical flag reaches the employer labelled provisional
/// with the count and offers confirm; no deduction posts without confirmation.
#[test]
fn fuel_011() {
    let amount = Money::from_minor(240_000);
    let flag = FlagKind::Stat(StatFlag::ModifiedZ { index: 0, z: 5.0 });
    let few = baseline_of(&[7.5, 8.0, 8.5]).estimate(URBAN_HOT);
    let pending = PendingFlag::new(EventId::from_u128(1), flag, &few, amount);
    assert_eq!(pending.provisional().map(|p| p.intervals), Some(3));
    assert!(pending.offers_confirm());
    // `PendingFlag` has no deduction accessor: the amount only exists on the confirmed flag
    assert_eq!(pending.confirm().deduction(), amount);

    let enough = baseline_of(&[7.0, 7.5, 8.0, 8.5, 9.0]).estimate(URBAN_HOT);
    assert_eq!(
        PendingFlag::new(EventId::from_u128(1), flag, &enough, amount).provisional(),
        None
    );
    // a rule flag is hard evidence and is never labelled provisional
    let rule = FlagKind::Rule(RuleFlag::OverTankCapacity);
    assert_eq!(
        PendingFlag::new(EventId::from_u128(2), rule, &few, amount).provisional(),
        None
    );
}

/// Each flag produces an immutable evidence bundle with readings, photos and hashes, trace summary and
/// coverage, baseline/band/stratum, arithmetic and rule text, in English and Urdu. A flag yields a bundle
/// with all listed parts in English and Urdu; editing it is refused.
#[test]
fn fuel_012() {
    let est = Baseline::new(rated(6.0)).estimate(URBAN_HOT);
    let events = [
        event(1, 40_000, true, 1000, 0),
        event(3, 50_000, true, 1500, 120),
    ];
    let i = intervals_from_events(&events, |_| URBAN_HOT).unwrap()[0];
    let gap = fuel_gap(&i, &est).unwrap().unwrap();
    let flag = RuleFlag::OverTankCapacity;
    let trace = GpsDistance {
        metres: 499_000,
        band_metres: 5_000,
        coverage_permille: 970,
    };
    let parts = BundleParts {
        event: events[1].id(),
        flag_code: flag.code(),
        readings: vec![OdometerKm::new(1000), OdometerKm::new(1500)],
        photos: events[1].photo_hashes(),
        trace: Some(trace),
        baseline: BaselineSummary::of(URBAN_HOT, &est),
        arithmetic: gap_arithmetic(&i, &est, &gap),
        rule_text: flag.rule_text(),
        notes: Vec::new(),
    };
    let bundle = EvidenceBundle::new(parts.clone());

    let p = bundle.parts();
    assert_eq!(p.readings.len(), 2);
    assert_eq!(p.photos.len(), 3);
    assert_eq!(p.trace.map(|t| t.coverage_permille), Some(970));
    assert_eq!(
        (p.baseline.stratum, p.baseline.source),
        (URBAN_HOT, EstimateSource::RatedPrior)
    );
    for text in [&p.arithmetic, &p.rule_text] {
        assert!(!text.en.is_empty() && !text.ur.is_empty() && text.en != text.ur);
        assert!(!text.ur.is_ascii(), "the Urdu text is Urdu script");
    }
    assert!(p.arithmetic.en.contains(&gap.litres.get().to_string()));
    assert!(p.arithmetic.ur.contains(&gap.litres.get().to_string()));

    let mut book = EvidenceBook::default();
    book.seal(bundle.clone()).unwrap();
    let edited = BundleParts {
        arithmetic: md_fuel::gaps::Bilingual {
            en: "edited".into(),
            ur: "edited".into(),
        },
        ..parts
    };
    assert_eq!(
        book.seal(EvidenceBundle::new(edited)),
        Err(FuelError::BundleSealed)
    );
    assert_eq!(book.get(events[1].id(), flag.code()), Some(&bundle));
}

/// The employer app (Android and iOS) can take an odometer spot-check photo at any time, recorded as an
/// independent reading. An employer spot-check photo is stored with kind = employer spot check.
#[test]
fn fuel_015() {
    let reading = |km, kind, m| OdometerReading {
        km: OdometerKm::new(km),
        kind,
        at: at(m),
        photo: PhotoHash([5; 32]),
    };
    let mut h = OdometerHistory::default();
    h.record(reading(2000, ReadingKind::ShiftStart, 0)).unwrap();
    h.record(reading(2010, ReadingKind::EmployerSpotCheck, 20))
        .unwrap();
    assert_eq!(
        h.last().map(|r| r.kind),
        Some(ReadingKind::EmployerSpotCheck)
    );
    assert_eq!(h.last().map(|r| r.photo), Some(PhotoHash([5; 32])));
    // the driver's next reading is checked against the spot check too
    assert!(h.record(reading(2005, ReadingKind::FuelEvent, 30)).is_err());
}

/// The fuel log is hash-chained and append-only and is replicated to the employer's phone. Changing any past
/// entry breaks the chain check; the employer replica equals the driver log.
#[test]
fn fuel_016() {
    let mut log = FuelLog::default();
    for (n, km) in [(1u128, 1000u32), (2, 1200), (3, 1400)] {
        log.append(event(n, 30_000, true, km, i64::from(km)), &TestHash);
    }
    assert_eq!(log.entries().len(), 3);
    let replica = FuelLog::from_entries(log.entries().to_vec(), &TestHash).unwrap();
    assert_eq!(replica, log);
    assert_eq!(replica.tip(), log.tip());

    // the same event id with one litre more, put where the original was: its own link and every later one fail
    for index in 0..3 {
        let mut entries = log.entries().to_vec();
        let old = &entries[index].event;
        let mut d = draft(
            old.id().as_u128(),
            31_000,
            true,
            old.odometer().km.get(),
            i64::from(old.odometer().km.get()),
        );
        d.vehicle = old.vehicle();
        entries[index].event = FuelEvent::record(d).unwrap();
        assert_eq!(
            FuelLog::from_entries(entries, &TestHash),
            Err(FuelError::ChainBroken { index })
        );
    }

    // dropping or reordering entries breaks the chain as well
    let mut entries = log.entries().to_vec();
    entries.remove(0);
    assert_eq!(
        FuelLog::from_entries(entries, &TestHash),
        Err(FuelError::ChainBroken { index: 0 })
    );
    let mut entries = log.entries().to_vec();
    entries.swap(1, 2);
    assert_eq!(
        FuelLog::from_entries(entries, &TestHash),
        Err(FuelError::ChainBroken { index: 1 })
    );
}

/// The price check uses an official notified fuel-price list that the employer or an operator updates, with
/// no third-party API. The price check reads the stored list; a network capture shows no price-API call.
#[test]
fn fuel_018() {
    // `PriceList::check` takes only the stored list and the event: the crate has no network dependency
    let mut list = PriceList::default();
    let e = event(1, 10_000, true, 1000, 60);
    assert_eq!(list.check(&e), PriceVerdict::NoList);

    list.update(FuelType::Petrol, at(-1000), Money::from_minor(30_000))
        .unwrap();
    assert_eq!(list.check(&e), PriceVerdict::Within);

    let mut d = draft(2, 10_000, true, 1100, 60);
    d.amount = Money::from_minor(31_000 * 10);
    let dear = FuelEvent::record(d).unwrap();
    assert_eq!(
        list.check(&dear),
        PriceVerdict::Above {
            notified: Money::from_minor(30_000)
        }
    );

    // the operator notifies a new price from a later moment: it applies from then, the old one before
    list.update(FuelType::Petrol, at(30), Money::from_minor(32_000))
        .unwrap();
    assert_eq!(list.check(&dear), PriceVerdict::Within);
    assert_eq!(
        list.notified_price(FuelType::Petrol, at(29)),
        Some(Money::from_minor(30_000))
    );
    assert_eq!(list.notified_price(FuelType::Diesel, at(60)), None);
    assert_eq!(
        list.update(FuelType::Petrol, at(0), Money::ZERO),
        Err(FuelError::NonPositiveAmount)
    );
}

/// The core holds several vehicles per household, the driver-to-vehicle assignment, and per-vehicle fences
/// (parking spot); maintenance reminders and documents are later. Two vehicles with different drivers and
/// parking fences are stored and returned independently.
#[test]
fn fuel_026() {
    let mut fleet = Fleet::default();
    fleet.add(vehicle(V1, 50, FuelType::Petrol)).unwrap();
    fleet.add(vehicle(V2, 60, FuelType::Diesel)).unwrap();
    assert_eq!(
        fleet.add(vehicle(V1, 40, FuelType::Cng)),
        Err(FuelError::DuplicateVehicle(V1))
    );
    fleet.assign_driver(V1, DRIVER_A).unwrap();
    fleet.assign_driver(V2, DRIVER_B).unwrap();
    let (home, office) = (
        Fence {
            centre: pt(311_000_000, 743_000_000),
            radius: Metres::new(30),
        },
        Fence {
            centre: pt(312_000_000, 744_000_000),
            radius: Metres::new(80),
        },
    );
    fleet.set_parking(V1, home).unwrap();
    fleet.set_parking(V2, office).unwrap();

    assert_eq!(
        (fleet.driver_of(V1), fleet.driver_of(V2)),
        (Some(DRIVER_A), Some(DRIVER_B))
    );
    assert_eq!(
        (fleet.vehicles_of(DRIVER_A), fleet.vehicles_of(DRIVER_B)),
        (vec![V1], vec![V2])
    );
    assert_eq!(
        (
            fleet.vehicle(V1).unwrap().parking(),
            fleet.vehicle(V2).unwrap().parking()
        ),
        (Some(home), Some(office))
    );
    assert_eq!(fleet.vehicle(V2).unwrap().fuel_type(), FuelType::Diesel);
    assert_eq!(
        fleet.assign_driver(VehicleId::from_u128(99), DRIVER_A),
        Err(FuelError::UnknownVehicle(VehicleId::from_u128(99)))
    );
}

/// The vehicle entity keeps its own odometer history, service history and fuel baseline. Two vehicles'
/// odometer histories, service histories and baselines do not mix.
#[test]
fn fuel_027() {
    let reading = |km, m| OdometerReading {
        km: OdometerKm::new(km),
        kind: ReadingKind::ShiftStart,
        at: at(m),
        photo: PhotoHash([4; 32]),
    };
    let mut fleet = Fleet::default();
    fleet.add(vehicle(V1, 50, FuelType::Petrol)).unwrap();
    fleet.add(vehicle(V2, 60, FuelType::Diesel)).unwrap();

    fleet.record_odometer(V1, reading(80_000, 0)).unwrap();
    fleet.record_odometer(V2, reading(12_000, 0)).unwrap(); // lower than V1's: not a backwards step, a different car
    fleet.record_odometer(V1, reading(80_100, 60)).unwrap();
    assert!(fleet.record_odometer(V2, reading(11_000, 60)).is_err());
    assert_eq!(fleet.odometer(V1).unwrap().readings().len(), 2);
    assert_eq!(fleet.odometer(V2).unwrap().readings().len(), 1);

    let service = |m, km, note: &str| ServiceEntry {
        at: at(m),
        odometer: OdometerKm::new(km),
        note: note.to_owned(),
    };
    fleet
        .record_service(V1, service(10, 80_050, "oil change"))
        .unwrap();
    fleet
        .record_service(V2, service(20, 12_000, "tyres"))
        .unwrap();
    fleet
        .record_service(V2, service(30, 12_500, "brake pads"))
        .unwrap();
    assert_eq!(fleet.service(V1).unwrap().len(), 1);
    assert_eq!(fleet.service(V2).unwrap()[1].note, "brake pads");

    for _ in 0..5 {
        fleet
            .record_interval(V1, interval(UrbanBand::Urban, 100, 7_000))
            .unwrap();
        fleet
            .record_interval(V2, interval(UrbanBand::Urban, 100, 12_000))
            .unwrap();
    }
    let (b1, b2) = (fleet.baseline(V1).unwrap(), fleet.baseline(V2).unwrap());
    assert!(close(b1.estimate(URBAN_HOT).median.get(), 7.0));
    assert!(close(b2.estimate(URBAN_HOT).median.get(), 12.0));
    assert_eq!((b1.intervals().len(), b2.intervals().len()), (5, 5));
}

/// A photo counts as evidence only after its stored bytes are checked: missing refused, oversized purged,
/// "store unavailable" never taken as present. A missing photo is refused, an oversized one is purged, and a
/// store-unavailable response is not counted as present.
#[test]
fn fuel_028() {
    assert_eq!(
        check_stored_photo(StoredPhoto::Missing),
        PhotoVerdict::Refused
    );
    assert_eq!(
        check_stored_photo(StoredPhoto::Present {
            len: PHOTO_MAX_BYTES + 1,
            hash_matches: true
        }),
        PhotoVerdict::Purge
    );
    assert_eq!(
        check_stored_photo(StoredPhoto::Unavailable),
        PhotoVerdict::Unverified
    );
    assert_ne!(
        check_stored_photo(StoredPhoto::Unavailable),
        PhotoVerdict::Evidence
    );
    assert_eq!(
        check_stored_photo(StoredPhoto::Present {
            len: PHOTO_MAX_BYTES,
            hash_matches: true
        }),
        PhotoVerdict::Evidence
    );
    assert_eq!(
        check_stored_photo(StoredPhoto::Present {
            len: 1000,
            hash_matches: false
        }),
        PhotoVerdict::Refused
    );
}

/// A fuel entry logged offline is held as pending and counted in the balance until it syncs, and an identical
/// pending entry raises a duplicate warning. An offline entry counts in the balance while pending; an
/// identical second entry raises a duplicate warning.
#[test]
fn fuel_029() {
    let mut book = FuelBook::default();
    let first = event(1, 30_000, true, 1500, 0);
    assert!(!book.log_offline(first.clone()).duplicate_warning);
    let b = book.balance().unwrap();
    assert_eq!(
        (b.litres, b.amount, b.pending),
        (Millilitres::new(30_000), Money::from_minor(900_000), 1)
    );

    // the same fill logged again under a new event id
    assert!(
        book.log_offline(event(2, 30_000, true, 1500, 1))
            .duplicate_warning
    );
    assert_eq!(book.balance().unwrap().pending, 2);
    // a different fill does not warn
    assert!(
        !book
            .log_offline(event(3, 20_000, true, 1700, 90))
            .duplicate_warning
    );
    // the same event id again is idempotent
    assert!(!book.log_offline(first).duplicate_warning);
    assert_eq!(book.entries().len(), 3);

    book.mark_synced(EventId::from_u128(1)).unwrap();
    let b = book.balance().unwrap();
    assert_eq!((b.pending, b.litres), (2, Millilitres::new(80_000)));
    assert_eq!(
        book.mark_synced(EventId::from_u128(77)),
        Err(FuelError::UnknownEvent(EventId::from_u128(77)))
    );
}

/// The employer can mark a named place (MOV-017) as a fuel station, and FUEL-009's station check uses those
/// places. A fill inside a station place raises no location flag, a fill outside every station place raises
/// it, and with no station place the check is skipped and recorded in the bundle.
#[test]
fn fuel_038() {
    let mut c = Case::clean();
    let out = c.outcome();
    assert_eq!(
        (out.flags.as_slice(), out.station_check),
        ([].as_slice(), StationCheck::AtStation)
    );
    assert!(notes_for(&out).is_empty());

    // about 5.5 km north of the only station place
    let mut d = draft(10, 30_000, true, 1500, 60);
    d.capture.location = pt(STATION.0 + 500_000, STATION.1);
    c.event = FuelEvent::record(d).unwrap();
    let out = c.outcome();
    assert_eq!(
        (out.flags.as_slice(), out.station_check),
        (
            [RuleFlag::LocationSuspect].as_slice(),
            StationCheck::NotAtStation
        )
    );

    // a second station place covers it
    c.stations.push(StationPlace {
        centre: pt(STATION.0 + 500_000, STATION.1 + 1_000),
        radius: Metres::new(100),
    });
    assert_eq!(c.outcome().station_check, StationCheck::AtStation);

    // no station place at all: skipped, no location flag, and the bundle note says why
    c.stations.clear();
    let out = c.outcome();
    assert_eq!(
        (out.flags.as_slice(), out.station_check),
        ([].as_slice(), StationCheck::Skipped)
    );
    assert!(
        notes_for(&out)
            .iter()
            .any(|n| n.en.contains("no station source") && !n.ur.is_empty())
    );
}
