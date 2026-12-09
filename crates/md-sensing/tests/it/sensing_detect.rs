use md_sensing::align::{AlignError, Alignment, CarMotion};
use md_sensing::harsh::{CaptureGate, HarshConfig, HarshDetector, HarshKind, HarshLevel};
use md_sensing::ports::{MotionSample, MotionSensorSource, MotionSensorSourceError};
use md_sensing::speeding::{Kmh, LimitSource, RoadLimit, SpeedingConfig, SpeedingDetector};
use md_types::time::Timestamp;
use std::cell::Cell;

fn ts(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

/// A phone lying flat, turned so the car's forward is (0.6, 0.8, 0) in phone axes; left is (-0.8, 0.6, 0).
fn phone(at: i64, long: f64, lat: f64) -> MotionSample {
    let r = |x: f64| x.round() as i32;
    MotionSample {
        at: ts(at),
        x_mg: r(0.6 * long - 0.8 * lat),
        y_mg: r(0.8 * long + 0.6 * lat),
        z_mg: 1000,
    }
}

fn alignment() -> Alignment {
    let still: Vec<_> = (0..20).map(|i| phone(i * 20, 0.0, 0.0)).collect();
    let accel: Vec<_> = (0..20).map(|i| phone(1000 + i * 20, 300.0, 0.0)).collect();
    Alignment::estimate(&still, &accel).expect("fixture aligns")
}

/// DRIVE-001: harsh acceleration, braking and cornering are each detected with recall and precision of at least 80 % on a labelled drive, and carry kind, time, peak and duration.
#[test]
fn drive_001() {
    let al = alignment();
    // 50 Hz drive of 60 s: mild noise, three events of each kind (1 s each), plus bumps and gentle moves that must not count.
    let mut truth: Vec<(HarshKind, i64)> = Vec::new();
    let mut det = HarshDetector::new(HarshConfig::default());
    let mut found = Vec::new();
    for i in 0..3000_i64 {
        let t = i * 20;
        let sec = t / 1000;
        let (mut long, mut lat) = (f64::from(((i * 7) % 11) as i32 - 5) * 8.0, f64::from(((i * 5) % 9) as i32 - 4) * 8.0);
        match sec {
            5 | 25 | 45 => long = 420.0,
            10 | 30 | 50 => long = -480.0,
            15 | 35 | 55 => lat = -450.0,
            20 => long = -900.0 * f64::from(u8::from(t % 1000 < 100)), // 100 ms bump: not an event
            40 => long = 220.0,                                          // gentle: not an event
            _ => {}
        }
        if t % 1000 == 0 {
            match sec {
                5 | 25 | 45 => truth.push((HarshKind::Acceleration, t)),
                10 | 30 | 50 => truth.push((HarshKind::Braking, t)),
                15 | 35 | 55 => truth.push((HarshKind::Cornering, t)),
                _ => {}
            }
        }
        let c = al.project(&phone(t, long, lat));
        found.extend(det.feed(c).expect("in order"));
    }
    found.extend(det.finish());
    let hits = truth.iter().filter(|(k, t)| found.iter().any(|e| e.kind == *k && e.start == ts(*t))).count();
    let recall = hits as f64 / truth.len() as f64;
    let precision = hits as f64 / found.len() as f64;
    assert!(recall >= 0.8 && precision >= 0.8, "recall {recall} precision {precision}");
    let e = found.iter().find(|e| e.kind == HarshKind::Braking).expect("a braking event");
    assert_eq!((e.duration_ms, e.peak_mg), (1000, 480));
    assert_eq!(e.level, HarshLevel::Harsh);
}

/// DRIVE-001 (device part): recall and precision of at least 80 % on the labelled reference drive set recorded on the reference phones.
#[test]
#[ignore = "fixture: reference-drive-set pending (evidence row)"]
fn drive_001_reference_set() {}

/// DRIVE-002: with a 60 km/h limit 75 km/h for 12 s is one event, 68 km/h for 60 s none, 75 km/h for 8 s none; labels follow the limit; with no limit held 115 km/h for 12 s is one event labelled employer maximum.
#[test]
fn drive_002() {
    let run = |speed: u32, secs: i64, limit: Option<RoadLimit>| {
        let mut d = SpeedingDetector::new(SpeedingConfig::default());
        let mut out = Vec::new();
        for s in 0..secs {
            out.extend(d.feed(ts(s * 1000), Kmh(speed), limit).expect("in order"));
        }
        // the first fix back under the limit closes the episode
        out.extend(d.feed(ts(secs * 1000), Kmh(40), limit).expect("in order"));
        out.extend(d.finish());
        out
    };
    let posted = Some(RoadLimit { kmh: Kmh(60), source: LimitSource::Posted });
    let inferred = Some(RoadLimit { kmh: Kmh(60), source: LimitSource::Inferred });
    let e = run(75, 12, posted);
    assert_eq!(e.len(), 1);
    assert_eq!((e[0].source, e[0].limit, e[0].peak, e[0].duration_ms), (LimitSource::Posted, Kmh(60), Kmh(75), 12_000));
    assert!(run(68, 60, posted).is_empty());
    assert!(run(75, 8, posted).is_empty());
    assert_eq!(run(75, 12, inferred)[0].source, LimitSource::Inferred);
    let e = run(115, 12, None);
    assert_eq!(e.len(), 1);
    assert_eq!((e[0].source, e[0].limit), (LimitSource::EmployerMax, Kmh(100)));
    // an episode still open at the end of the trip ends at its last fix
    let mut d = SpeedingDetector::new(SpeedingConfig::default());
    for s in 0..=12 {
        assert_eq!(d.feed(ts(s * 1000), Kmh(75), posted), Ok(None));
    }
    assert_eq!(d.finish().map(|e| e.duration_ms), Some(12_000));
    // out-of-order fixes are an error, not silently accepted
    assert!(d.feed(ts(5), Kmh(75), posted).is_err());
}

/// DRIVE-004: a speeding episode 25 km/h over raises a flag, 15 km/h over none; a severe harsh event raises a flag, a harsh one is a metric only.
#[test]
fn drive_004() {
    let cfg = SpeedingConfig::default();
    let limit = Some(RoadLimit { kmh: Kmh(60), source: LimitSource::Posted });
    let episode = |speed: u32| {
        let mut d = SpeedingDetector::new(cfg);
        for s in 0..12 {
            d.feed(ts(s * 1000), Kmh(speed), limit).expect("in order");
        }
        d.feed(ts(12_000), Kmh(40), limit).expect("in order").expect("one episode")
    };
    assert!(episode(85).raises_flag(&cfg));
    assert!(!episode(75).raises_flag(&cfg));
    assert!(!episode(80).raises_flag(&cfg)); // exactly the margin is not more than it

    let brake = |peak: i32| {
        let mut d = HarshDetector::new(HarshConfig::default());
        let mut out = Vec::new();
        for i in 0..40 {
            let long = if (10..20).contains(&i) { -peak } else { 0 };
            out.extend(d.feed(CarMotion { at: ts(i * 50), longitudinal_mg: long, lateral_mg: 0 }).expect("in order"));
        }
        out
    };
    let severe = brake(700);
    assert_eq!((severe.len(), severe[0].level, severe[0].raises_flag()), (1, HarshLevel::Severe, true));
    let harsh = brake(450);
    assert_eq!((harsh.len(), harsh[0].level, harsh[0].raises_flag()), (1, HarshLevel::Harsh, false));
}

struct CountingSensor(Cell<u32>);

impl MotionSensorSource for CountingSensor {
    fn poll(&self) -> Result<Option<MotionSample>, MotionSensorSourceError> {
        self.0.set(self.0.get() + 1);
        Ok(Some(phone(0, 0.0, 0.0)))
    }
}

/// DRIVE-005: no motion sensor is read with duty off or while the stop state holds; capture runs only on duty while moving.
#[test]
fn drive_005() {
    let sensor = CountingSensor(Cell::new(0));
    for gate in [
        CaptureGate { on_duty: false, moving: true, stop_state: false },
        CaptureGate { on_duty: true, moving: false, stop_state: false },
        CaptureGate { on_duty: true, moving: true, stop_state: true },
    ] {
        assert_eq!(gate.poll(&sensor), Ok(None));
    }
    assert_eq!(sensor.0.get(), 0);
    let open = CaptureGate { on_duty: true, moving: true, stop_state: false };
    assert!(open.poll(&sensor).expect("reads").is_some());
    assert_eq!(sensor.0.get(), 1);
}

/// DRIVE-005 (device part): the extra battery use of an 8-hour duty day with capture on against off, measured on the reference phone against 5 percentage points.
#[test]
#[ignore = "fixture: reference-phone-battery-report pending (evidence row)"]
fn drive_005_battery() {}

/// Alignment refuses unusable input rather than guessing.
#[test]
fn align_rejects_bad_input() {
    let s = |z| MotionSample { at: ts(0), x_mg: 0, y_mg: 0, z_mg: z };
    assert_eq!(Alignment::estimate(&[], &[s(1000)]), Err(AlignError::NoSamples));
    assert_eq!(Alignment::estimate(&[s(300)], &[s(1000)]), Err(AlignError::NotStill));
    assert_eq!(Alignment::estimate(&[s(1000)], &[s(1000)]), Err(AlignError::NoForward));
    let p = alignment().project(&phone(0, 300.0, -200.0));
    assert_eq!((p.longitudinal_mg, p.lateral_mg), (300, -200));
}
