//! Owner unit: md-location
//! One test per R1 id of the md-location row (MODULE-MAP section 4); the doc comment is the criterion sentence.

use md_location::chunks::{CHUNK_MAX_SAMPLES, ChunkBuilder, ChunkError};
use md_location::clean::{Fix, Gnss, Provider, clean, distance_m};
use md_location::compress::{CompressError, decode, encode};
use md_location::sampler::{
    Activity, Context, Priority, Sampler, SamplerRequest, SamplerState, ShiftTrace,
};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::Timestamp;

const LAT0: i32 = 311_000_000;
const LON0: i32 = 743_000_000;

fn pos(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).unwrap(), Longitude::from_e7(lon_e7).unwrap())
}

fn fix(elapsed_ms: u64, lat_e7: i32) -> Fix {
    let at = i64::try_from(elapsed_ms).unwrap();
    Fix {
        captured_at: Timestamp::from_unix_millis(1_700_000_000_000 + at),
        received_at: Timestamp::from_unix_millis(1_700_000_000_050 + at),
        elapsed_ms,
        position: pos(lat_e7, LON0),
        accuracy: Metres::new(8),
        provider: Provider::Gps,
        speed_cm_s: Some(1_200),
        speed_accuracy_cm_s: Some(50),
        is_mock: false,
        age_ms: 20,
        clock_discontinuities: 0,
        gnss: None,
        integrity_level: None,
    }
}

const ON_DUTY: Context = Context { on_duty: true, employer_watching_live: false, find_open_since_ms: None };

/// In the moving state the sampler requests HIGH priority every 1 s (OA-11; the stored trail keeps a fix about every 5 s), with batching allowed when no employer is watching live.
#[test]
fn mov_006() {
    let s = Sampler::new(SamplerState::Moving);
    let high = |batching_allowed| Some(SamplerRequest { priority: Priority::High, interval_ms: 1_000, batching_allowed });
    assert_eq!(s.request(ON_DUTY, 0), high(true));
    let live = Context { employer_watching_live: true, ..ON_DUTY };
    assert_eq!(s.request(live, 0), high(false));
}

/// In the stopped and waiting states the sampler requests BALANCED priority every 5 minutes.
#[test]
fn mov_007() {
    for state in [SamplerState::Stopped, SamplerState::Waiting] {
        let r = Sampler::new(state).request(ON_DUTY, 0).unwrap();
        assert_eq!((r.priority, r.interval_ms), (Priority::Balanced, 300_000));
    }
}

/// Moving/stopped transitions use the Activity Recognition Transition API, a 5-minute stop timer and a ~200 m exit check.
#[test]
fn mov_008() {
    let mut s = Sampler::new(SamplerState::Moving);
    s.on_fix(&fix(0, LAT0));
    s.on_activity(Activity::Still, 1_000);
    s.tick(300_999);
    assert_eq!(s.state(), SamplerState::Moving, "timer not yet run out");
    s.tick(301_000);
    assert_eq!(s.state(), SamplerState::Stopped);
    s.mark_waiting();
    assert_eq!(s.state(), SamplerState::Waiting);
    // 150 m away (1 m is about 90 units of 1e-7 degree): inside the exit check.
    s.on_fix(&fix(400_000, LAT0 + 13_500));
    assert_eq!(s.state(), SamplerState::Waiting);
    s.on_fix(&fix(410_000, LAT0 + 22_500));
    assert_eq!(s.state(), SamplerState::Moving);
    // The activity transition alone also restarts movement.
    s.on_activity(Activity::Still, 500_000);
    s.tick(800_000);
    assert_eq!(s.state(), SamplerState::Stopped);
    s.on_activity(Activity::InVehicle, 810_000);
    assert_eq!(s.state(), SamplerState::Moving);
}

/// Each ping stores `captured_at` and `received_at` and is ordered by monotonic elapsed time.
#[test]
fn mov_037() {
    let (mut a, mut b, c) = (fix(10_000, LAT0), fix(20_000, LAT0), fix(30_000, LAT0));
    // The wall clock jumps back between a and b; the monotonic clock does not.
    b.captured_at = Timestamp::from_unix_millis(a.captured_at.unix_millis() - 3_600_000);
    a.received_at = Timestamp::from_unix_millis(a.captured_at.unix_millis() + 7);
    let dup = Fix { accuracy: Metres::new(99), ..b };
    let out = clean(vec![c, dup, a, b]);
    assert_eq!(out, vec![a, dup, c], "ordered by elapsed_ms, a repeated elapsed time dropped");
    assert_ne!(out[0].captured_at, out[0].received_at);
}

/// Each fix captures the raw signals of section 2.7, with GNSS measurements where the chipset supports them, and no on-phone verdict.
#[test]
fn int_11() {
    let gnss = Gnss { satellites: 24, constellations: 0b101, cn0_spread_dbhz_x10: 90, agc_db_x10: -35, multipath_permille: 12 };
    let f = Fix { gnss: Some(gnss), integrity_level: Some(2), is_mock: true, ..fix(1, LAT0) };
    // Listing every field with no `..` makes a new (verdict) field a compile error here.
    let Fix {
        captured_at: _,
        received_at: _,
        elapsed_ms: _,
        position: _,
        accuracy: _,
        provider,
        speed_cm_s,
        speed_accuracy_cm_s,
        is_mock,
        age_ms,
        clock_discontinuities,
        gnss: g,
        integrity_level,
    } = f;
    assert_eq!(provider, Provider::Gps);
    assert!(speed_cm_s.is_some() && speed_accuracy_cm_s.is_some() && is_mock && integrity_level == Some(2));
    assert_eq!((age_ms, clock_discontinuities, g), (20, 0, Some(gnss)));
    // The signals survive storage.
    assert_eq!(decode(&encode(&[f])), Ok(vec![f]));
}

/// A 10-hour test shift is sampled throughout and its distance reaches the cross-check.
#[test]
fn fuel_025() {
    let step_ms = 5_000;
    let n = 10 * 3_600_000 / step_ms;
    let s = Sampler::new(SamplerState::Moving);
    let (mut builder, mut trace, mut stored) = (ChunkBuilder::default(), ShiftTrace::default(), 0usize);
    for i in 0..n {
        let t = i * step_ms;
        assert!(s.request(ON_DUTY, t).is_some(), "still sampling at {t} ms");
        // 900 units of 1e-7 degree of latitude is about 10 m.
        let f = fix(t, LAT0 + i32::try_from(i).unwrap() * 900);
        trace.add(&f);
        stored += builder.push(f).unwrap().map_or(0, |c| c.fixes().unwrap().len());
    }
    stored += builder.seal().map_or(0, |c| c.len());
    assert_eq!(stored as u64, n);
    assert_eq!(trace.samples(), n);
    assert_eq!(trace.distance_m(), (n - 1) * 10);
}

/// With a session open on a waiting driver, fixes arrive about every 5 s; after close, or after 15 minutes, the cadence is MOV-007's on duty and no fix is taken off duty.
#[test]
fn find_002() {
    let waiting = Sampler::new(SamplerState::Waiting);
    let fast = Some(SamplerRequest { priority: Priority::High, interval_ms: 5_000, batching_allowed: false });
    for on_duty in [true, false] {
        let open = Context { on_duty, employer_watching_live: true, find_open_since_ms: Some(1_000) };
        assert_eq!(waiting.request(open, 1_000), fast);
        assert_eq!(waiting.request(open, 1_000 + 899_999), fast);
    }
    let expired = Context { on_duty: true, find_open_since_ms: Some(1_000), ..ON_DUTY };
    let slow = waiting.request(Context { find_open_since_ms: None, ..ON_DUTY }, 0);
    assert_eq!(waiting.request(expired, 1_000 + 900_000), slow);
    assert_eq!(slow.unwrap().interval_ms, 300_000);
    let off_closed = Context { on_duty: false, ..ON_DUTY };
    assert_eq!(waiting.request(off_closed, 0), None);
    let off_expired = Context { on_duty: false, ..expired };
    assert_eq!(waiting.request(off_expired, 1_000 + 900_000), None);
}

#[test]
fn chunk_seals_at_300_samples_or_5_minutes_and_is_immutable() {
    let mut b = ChunkBuilder::default();
    let mut sealed = None;
    for i in 0..CHUNK_MAX_SAMPLES as u64 {
        assert!(sealed.is_none());
        sealed = b.push(fix(i * 100, LAT0)).unwrap();
    }
    assert_eq!(sealed.as_ref().map(md_location::chunks::SealedChunk::len), Some(300));
    let mut b = ChunkBuilder::default();
    assert!(b.push(fix(0, LAT0)).unwrap().is_none());
    assert!(b.push(fix(299_999, LAT0)).unwrap().is_none());
    let c = b.push(fix(300_000, LAT0)).unwrap().unwrap();
    assert_eq!((c.len(), c.first_elapsed_ms(), c.last_elapsed_ms()), (3, 0, 300_000));
    assert!(b.seal().is_none());
    assert_eq!(b.push(fix(5, LAT0)).map(|_| ()), Ok(()));
    assert_eq!(b.push(fix(5, LAT0)), Err(ChunkError::OutOfOrder { got: 5, last: 5 }));
}

#[test]
fn compression_round_trips_and_is_compact() {
    let gnss = Gnss { satellites: 9, constellations: 3, cn0_spread_dbhz_x10: 40, agc_db_x10: -12, multipath_permille: 0 };
    let mut v: Vec<Fix> = (0..100).map(|i| fix(i * 5_000, LAT0 + i32::try_from(i).unwrap() * 900)).collect();
    v[3] = Fix { gnss: Some(gnss), provider: Provider::Network, is_mock: true, ..v[3] };
    v[4] = Fix { speed_cm_s: None, speed_accuracy_cm_s: None, integrity_level: Some(4), ..v[4] };
    let bytes = encode(&v);
    assert_eq!(decode(&bytes), Ok(v.clone()));
    assert!(bytes.len() < v.len() * 30, "{} bytes", bytes.len());
    assert_eq!(decode(&[]), Err(CompressError::Truncated));
    assert_eq!(decode(&[9]), Err(CompressError::BadVersion(9)));
    assert_eq!(decode(&bytes[..bytes.len() - 1]), Err(CompressError::Truncated));
    // A count far larger than the input must fail, not allocate.
    assert!(decode(&[1, 0xff, 0xff, 0xff, 0xff, 0x0f]).is_err());
}

#[test]
fn distance_is_great_circle_metres() {
    assert_eq!(distance_m(pos(LAT0, LON0), pos(LAT0, LON0)), Metres::new(0));
    // One degree of latitude is about 111.2 km.
    let d = distance_m(pos(LAT0, LON0), pos(LAT0 + 10_000_000, LON0)).get();
    assert!((111_000..111_400).contains(&d), "{d}");
}
