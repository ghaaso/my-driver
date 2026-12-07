//! Owner unit: md-maps-match. R1 tests MOV-012, MOV-013, FUEL-005, FUEL-019, FUEL-023, FUEL-024, FIND-001,
//! FIND-004, FIND-005, FIND-006: matcher, bounded A*, distance, bearing, speed limits and the parked fix.

use md_maps::geometry::{Exclusion, TraceFix, geodesic, haversine_m, path_sum};
use md_maps::matcher::{MatchStatus, Matcher, trip_distance};
use md_maps::parked::{GuidanceMode, ParkedFix, Reading, guide, parked_fix};
use md_maps::road_pack::RoadTile;
use md_maps::route::{EdgePos, RoadGraph};
use md_maps::speed_limit::{LimitKind, excess_kmh, limit_at};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use sha2::{Digest, Sha256};

fn pt(lat: f64, lon: f64) -> LatLon {
    LatLon::new(Latitude::from_e7((lat * 1e7).round() as i32).unwrap(), Longitude::from_e7((lon * 1e7).round() as i32).unwrap())
}

/// One edge of a fixture tile.
struct E {
    way: u64,
    oneway: u8,
    speed: u16,
    conf: u8,
    pts: Vec<(f64, f64)>,
}

fn tile_bytes(edges: &[E]) -> Vec<u8> {
    let mut p = Vec::new();
    for e in edges {
        let len: f64 = e.pts.windows(2).map(|w| haversine_m(pt(w[0].0, w[0].1), pt(w[1].0, w[1].1))).sum();
        p.extend(e.way.to_le_bytes());
        p.extend([5, e.oneway]);
        p.extend(e.speed.to_le_bytes());
        p.push(e.conf);
        p.extend((len.round() as u32).to_le_bytes());
        p.extend(0u16.to_le_bytes());
        p.extend((e.pts.len() as u16).to_le_bytes());
        for (lat, lon) in &e.pts {
            p.extend(((lat * 1e7).round() as i32).to_le_bytes());
            p.extend(((lon * 1e7).round() as i32).to_le_bytes());
        }
    }
    let mut out = b"MDRP".to_vec();
    out.extend(1u16.to_le_bytes());
    out.extend([2, 0]);
    out.extend(7u32.to_le_bytes());
    out.extend((edges.len() as u32).to_le_bytes());
    out.extend((p.len() as u32).to_le_bytes());
    out.extend(Sha256::digest(&p));
    out.extend(p);
    out
}

/// Roads (about 949 m per 0.01 degree of longitude at 31.5 N): 1001 A-B, 1002 B-C, 1003 B-D north,
/// 1004 a parallel decoy 22 m north of 1001, 1005 a one-way road F-G far away.
fn fixture() -> RoadTile {
    let e = |way, oneway, speed, conf, pts: &[(f64, f64)]| E { way, oneway, speed, conf, pts: pts.to_vec() };
    RoadTile::from_bytes(&tile_bytes(&[
        e(1001, 0, 60, 2, &[(31.5, 74.300), (31.5, 74.310)]),
        e(1002, 0, 40, 0, &[(31.5, 74.310), (31.5, 74.320)]),
        e(1003, 0, 0, 0, &[(31.5, 74.310), (31.51, 74.310)]),
        e(1004, 0, 50, 2, &[(31.5002, 74.300), (31.5002, 74.310)]),
        e(1005, 1, 30, 1, &[(31.6, 74.300), (31.6, 74.310)]),
    ]))
    .unwrap()
}

fn fix(lat: f64, lon: f64, t_s: i64) -> TraceFix {
    TraceFix { pos: pt(lat, lon), accuracy: Metres::new(5), elapsed_ms: t_s * 1000, speed_mps: None, mock: false }
}

/// Along road 1001 then 1002 at 5 s per fix, 0.0005 degrees (47 m) apart, ends exactly on the nodes.
fn along_main() -> Vec<TraceFix> {
    (0..=40).map(|i| fix(31.5, 74.3 + 0.0005 * f64::from(i), i64::from(i) * 5)).collect()
}

/// Metres east of a point (flat approximation, good to 0.1 % at these ranges).
fn east(lat: f64, lon: f64, metres: f64) -> f64 {
    lon + metres / (111_319.49 * lat.to_radians().cos())
}

fn within(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn edge_len(tile: &RoadTile, way: u64) -> f64 {
    f64::from(tile.edges().iter().find(|e| e.way_id() == way).unwrap().length().get())
}

/// MOV-012: Trip distance is the sum of matched road-edge lengths, partial edges included (FUEL-019); stretches the
/// matcher leaves unmatched are measured by a haversine path-sum that drops mock fixes, fixes over 50 m accuracy,
/// segments under 10 m and segments over 35 m/s, and needs 5 samples or more; each trip records the share of its
/// distance from each method.
#[test]
fn mov_012() {
    let tile = fixture();
    let m = Matcher::new(&tile);
    // Fully matched: the sum of the two edge lengths.
    let trace = along_main();
    let trip = m.match_trace(&trace);
    assert!(trip.fixes.iter().all(|f| f.status == MatchStatus::Matched));
    let d = trip_distance(&trace, &trip, 5_000);
    let want = edge_len(&tile, 1001) + edge_len(&tile, 1002);
    assert!(within(d.total_m.unwrap(), want, 0.01), "{:?} vs {want}", d.total_m);
    assert!(within(d.matched_share, 1.0, 1e-9) && d.haversine_share == 0.0);

    // An unmatched stretch far from every road: the bad segments are excluded.
    let (lat, lon0) = (31.7, 74.3);
    let mut off = vec![fix(lat, lon0, 0), fix(lat, east(lat, lon0, 100.0), 10)];
    off.push(TraceFix { mock: true, ..fix(lat, east(lat, lon0, 200.0), 20) });
    off.push(TraceFix { accuracy: Metres::new(60), ..fix(lat, east(lat, lon0, 300.0), 30) });
    off.push(fix(lat, east(lat, lon0, 405.0), 40));
    off.push(fix(lat, east(lat, lon0, 410.0), 50)); // 5 m segment
    off.push(fix(lat, east(lat, lon0, 450.0), 51)); // 40 m in 1 s = 40 m/s
    off.push(fix(lat, east(lat, lon0, 550.0), 61)); // 100 m
    let trip = m.match_trace(&off);
    assert!(trip.fixes.iter().all(|f| f.status == MatchStatus::Unmatched));
    let d = trip_distance(&off, &trip, 10_000);
    // Trusted chain: 0 -> 100 (100 m), 100 -> 405 (305 m), 405 -> 410 (too short), 410 -> 450 (teleport), 450 -> 550 (100 m).
    let want = 100.0 + 305.0 + 100.0;
    assert!(within(d.total_m.unwrap(), want, want * 0.005), "{:?} vs {want}", d.total_m);
    assert!(d.matched_m == 0.0 && within(d.haversine_share, 1.0, 1e-9));

    // Under 5 trusted samples: no distance.
    let few = &off[..4];
    let trip = m.match_trace(few);
    assert_eq!(trip_distance(few, &trip, 10_000).total_m, None);

    // Matched part plus an unmatched tail: both shares recorded.
    let mut mixed = along_main();
    for k in 1..=4 {
        mixed.push(fix(31.5, east(31.5, 74.32, 250.0 * f64::from(k)), 200 + i64::from(k) * 20));
    }
    let trip = m.match_trace(&mixed);
    let d = trip_distance(&mixed, &trip, 60_000);
    assert!(d.matched_share > 0.5 && d.haversine_share > 0.3);
    assert!(within(d.matched_share + d.haversine_share, 1.0, 1e-9));
}

/// MOV-013: A trip with a sampling gap over 2x cadence has its distance marked partial and the gap flagged.
#[test]
fn mov_013() {
    let tile = fixture();
    let m = Matcher::new(&tile);
    let mut trace = along_main();
    let trip = m.match_trace(&trace);
    let d = trip_distance(&trace, &trip, 5_000);
    assert!(!d.partial && d.gap_flags == 0);
    // Drop fixes 10..20: one 55 s gap against a 5 s cadence.
    trace.drain(10..20);
    let trip = m.match_trace(&trace);
    let d = trip_distance(&trace, &trip, 5_000);
    assert!(d.partial);
    assert_eq!(d.gap_flags, 1);
}

/// FUEL-005: The core computes phone trip distance from fixes passing an accuracy gate, a Doppler stationary gate and
/// elapsed-realtime ordering, with an uncertainty band and a coverage share.
#[test]
fn fuel_005() {
    let (lat, lon) = (31.5, 74.3);
    let mut t = vec![fix(lat, lon, 0)];
    t.push(fix(lat, east(lat, lon, 100.0), 10));
    t.push(TraceFix { accuracy: Metres::new(80), ..fix(lat, east(lat, lon, 150.0), 15) });
    t.push(fix(lat, east(lat, lon, 190.0), 5)); // elapsed goes backwards
    t.push(TraceFix { speed_mps: Some(0.1), ..fix(lat, east(lat, lon, 199.0), 20) }); // stationary
    t.push(fix(lat, east(lat, lon, 300.0), 30));
    t.push(fix(lat, east(lat, lon, 400.0), 40));
    t.push(fix(lat, east(lat, lon, 500.0), 50));
    let s = path_sum(&t, 5);
    let reasons: Vec<_> = s.excluded.iter().map(|e| e.1).collect();
    assert!(reasons.contains(&Exclusion::Inaccurate) && reasons.contains(&Exclusion::OutOfOrder) && reasons.contains(&Exclusion::Stationary));
    // 0-100, 100-199 stationary (nothing), 199-300 (101), 300-400, 400-500.
    assert!(within(s.metres.unwrap(), 100.0 + 101.0 + 100.0 + 100.0, 3.0), "{:?}", s.metres);
    assert!(s.band_m > 0.0 && s.band_m < s.metres.unwrap());
    assert!(s.coverage > 0.9 && s.coverage <= 1.0);
}

/// FUEL-019: The core map-matches traces on the driver's phone (HMM/Viterbi) over the offline road pack; per fix it
/// stores matched, interpolated or unmatched, the edge and a match confidence; a trip is stored as an edge-id sequence
/// with the road-pack version. On the labelled reference traces every fix carries a label, an edge where matched and a
/// confidence, and at least 95 % of matched fixes lie on the true edge; matching runs with the network off.
#[test]
fn fuel_019() {
    let tile = fixture();
    let m = Matcher::new(&tile);
    // Labelled trace: along 1001 and 1002 with up to 4 m of noise (the decoy 1004 is 22 m away), then north on 1003.
    let noise = [0.00003, -0.00003, 0.00002, -0.00001, 0.0];
    let mut trace = Vec::new();
    let mut truth = Vec::new();
    for i in 0..40 {
        let lon = 74.3 + 0.0005 * f64::from(i);
        trace.push(fix(31.5 + noise[i as usize % 5], lon, i64::from(i) * 5));
        truth.push(if lon < 74.310 - 1e-9 { 1001 } else { 1002 });
    }
    for i in 1..=10 {
        trace.push(fix(31.5 + 0.0009 * f64::from(i), 74.31 + noise[i as usize % 5] * 0.5, 200 + i64::from(i) * 5));
        truth.push(1003);
    }
    // A fix 3 m after the previous one is interpolated; a fix far from every road is unmatched.
    trace.push(fix(31.5 + 0.0009 * 10.0 + 0.00003, 74.31, 255));
    truth.push(0);
    trace.push(fix(31.9, 74.9, 260));
    truth.push(0);
    let trip = m.match_trace(&trace);
    assert_eq!(trip.fixes.len(), trace.len());
    assert_eq!(trip.pack_version, 7);
    let matched: Vec<_> = trip.fixes.iter().zip(&truth).filter(|(f, _)| f.status == MatchStatus::Matched).collect();
    let on_truth = matched.iter().filter(|(f, t)| f.way_id == Some(**t)).count();
    assert!(on_truth * 100 >= matched.len() * 95, "{on_truth} of {}", matched.len());
    for f in &trip.fixes {
        match f.status {
            MatchStatus::Matched => assert!(f.edge.is_some() && f.confidence > 0.0 && f.confidence <= 1.0),
            MatchStatus::Interpolated => assert!(f.edge.is_some()),
            MatchStatus::Unmatched => assert!(f.edge.is_none() && f.confidence == 0.0),
        }
    }
    assert_eq!(trip.fixes[trace.len() - 2].status, MatchStatus::Interpolated);
    assert_eq!(trip.fixes[trace.len() - 1].status, MatchStatus::Unmatched);
    assert_eq!(trip.edge_ids, vec![1001, 1002, 1003]);
}

/// FUEL-023: The core computes trace distance in-house, as matched edge lengths plus a haversine path-sum for unmatched
/// stretches (MOV-012), with no routing or snap-to-road API. A fixture trace's distance equals its matched edge lengths
/// plus the haversine sum of its unmatched stretches; no routing call appears in a capture.
#[test]
fn fuel_023() {
    let tile = fixture();
    let m = Matcher::new(&tile);
    let mut trace = along_main();
    // Continue 250 m steps east past the end of road 1002 (no road there).
    let tail: Vec<_> = (1..=5).map(|k| fix(31.5, east(31.5, 74.32, 250.0 * f64::from(k)), 200 + i64::from(k) * 20)).collect();
    trace.extend(&tail);
    let trip = m.match_trace(&trace);
    let d = trip_distance(&trace, &trip, 60_000);
    let mut want_hav = haversine_m(trace[40].pos, tail[0].pos);
    want_hav += tail.windows(2).map(|w| haversine_m(w[0].pos, w[1].pos)).sum::<f64>();
    let want_matched = edge_len(&tile, 1001) + edge_len(&tile, 1002);
    assert!(within(d.matched_m, want_matched, 0.01), "{} vs {want_matched}", d.matched_m);
    assert!(within(d.haversine_m, want_hav, 0.01), "{} vs {want_hav}", d.haversine_m);
    assert!(within(d.total_m.unwrap(), want_matched + want_hav, 0.02));
    // No routing API: the crate's manifest holds no network or HTTP client crate.
    let manifest = include_str!("../../Cargo.toml");
    for banned in ["reqwest", "hyper", "tokio", "ureq", "axum"] {
        assert!(!manifest.contains(banned), "{banned} in md-maps manifest");
    }
}

/// FUEL-024: The path-sum needs 5 trusted samples and excludes mock fixes, fixes over 50 m accuracy, segments under
/// 10 m and segments over 35 m/s (all still recorded as evidence). A fixture with those four cases excludes them from
/// distance but keeps them in the evidence; fewer than 5 samples gives no distance.
#[test]
fn fuel_024() {
    let (lat, lon) = (31.5, 74.3);
    let t = vec![
        fix(lat, lon, 0),
        TraceFix { mock: true, ..fix(lat, east(lat, lon, 500.0), 5) },
        TraceFix { accuracy: Metres::new(51), ..fix(lat, east(lat, lon, 500.0), 6) },
        fix(lat, east(lat, lon, 100.0), 10),
        fix(lat, east(lat, lon, 105.0), 15), // 5 m: under 10 m
        fix(lat, east(lat, lon, 405.0), 16), // 300 m in 1 s: over 35 m/s
        fix(lat, east(lat, lon, 505.0), 26), // 100 m
    ];
    let s = path_sum(&t, 5);
    assert_eq!(s.trusted_samples, 5);
    assert!(within(s.metres.unwrap(), 200.0, 1.0), "{:?}", s.metres);
    assert_eq!(s.excluded, vec![(1, Exclusion::Mock), (2, Exclusion::Inaccurate), (4, Exclusion::TooShort), (5, Exclusion::Teleport)]);
    assert_eq!(t.len(), 7, "the excluded fixes stay in the trace as evidence");
    assert_eq!(path_sum(&t[..4], 5).metres, None);
    assert_eq!(path_sum(&t[..4], 5).trusted_samples, 2);
}

/// FIND-001: On or off duty, the employer can open "find my driver" and is guided to the driver: the direction relative
/// to where the employer's phone points and the distance, shown as a range from both accuracy radii, updated live, with
/// both points on the offline basemap (MOV-038). For fixture position pairs the central distance is within 1 m and the
/// bearing within 1 degree of the geodesic values, and the range is the distance minus and plus the sum of both radii
/// (not below 0). The live-update rate on the reference phones and the basemap are device evidence (Ev); the logic is
/// tested here.
#[test]
fn find_001() {
    // Vincenty's published test line: Flinders Peak to Buninyong, 54 972.271 m, azimuth 306 deg 52' 05.37".
    let a = pt(-(37.0 + 57.0 / 60.0 + 3.7203 / 3600.0), 144.0 + 25.0 / 60.0 + 29.5244 / 3600.0);
    let b = pt(-(37.0 + 39.0 / 60.0 + 10.1561 / 3600.0), 143.0 + 55.0 / 60.0 + 35.3839 / 3600.0);
    let g = geodesic(a, b);
    assert!(within(g.distance_m, 54_972.271, 1.0), "{}", g.distance_m);
    assert!(within(g.bearing_deg, 306.0 + 52.0 / 60.0 + 5.37 / 3600.0, 0.01), "{}", g.bearing_deg);

    // Employer at 31.5, 74.3; driver 1 km east: bearing 90 degrees, phone pointing east-north-east (60): driver on the right.
    let employer = Reading { pos: pt(31.5, 74.3), accuracy: Metres::new(8) };
    let driver = Reading { pos: pt(31.5, 74.3105), accuracy: Metres::new(12) };
    let gd = guide(employer, 60.0, Some(driver), None).unwrap();
    let want = geodesic(employer.pos, driver.pos);
    assert!(within(gd.distance_m, want.distance_m, 1.0) && within(gd.bearing_deg, want.bearing_deg, 1.0));
    assert!(within(gd.bearing_deg, 90.0, 0.5) && within(gd.relative_deg, 30.0, 0.5), "{gd:?}");
    assert!(within(gd.range_m.0, gd.distance_m - 20.0, 1e-9) && within(gd.range_m.1, gd.distance_m + 20.0, 1e-9));
    assert_eq!(gd.mode, GuidanceMode::Far);
    // Behind the phone: relative bearing wraps to the left half.
    assert!(guide(employer, 180.0, Some(driver), None).unwrap().relative_deg < 0.0);
    // A range never goes below zero.
    let near = Reading { pos: pt(31.5, 74.3001), accuracy: Metres::new(20) };
    assert_eq!(guide(employer, 0.0, Some(near), None).unwrap().range_m.0, 0.0);
    // Off duty with no live fix: the parked fix guides.
    let parked = ParkedFix { pos: driver.pos, accuracy: Metres::new(6), photo: None };
    assert!(guide(employer, 0.0, None, Some(&parked)).unwrap().used_parked);
    assert!(guide(employer, 0.0, None, None).is_none());
}

/// FIND-004: Direction and distance are computed on the phones from the phones' own location and compass (allowed by
/// UR-1); a map, where shown, uses the self-hosted or bundled tiles (MOV-038); the employer app asks for its own
/// location permission when find-my-driver is first opened. A network capture during a find shows no Google Maps or
/// other third-party host. The capture and the permission prompt are device evidence (Ev); here the guidance is shown
/// to be a pure function of the two phones' readings and the compass, and the crate holds no network client.
#[test]
fn find_004() {
    let employer = Reading { pos: pt(31.5, 74.3), accuracy: Metres::new(5) };
    let driver = Reading { pos: pt(31.52, 74.32), accuracy: Metres::new(5) };
    assert_eq!(guide(employer, 45.0, Some(driver), None), guide(employer, 45.0, Some(driver), None));
    let manifest = include_str!("../../Cargo.toml");
    for banned in ["reqwest", "hyper", "tokio", "ureq", "axum", "google"] {
        assert!(!manifest.contains(banned), "{banned} in md-maps manifest");
    }
}

/// FIND-005: Within about 50 m, or when the two accuracy radii overlap, the guidance switches to "close": it shows the
/// parked fix (FIND-006) and offers the one-tap call and WhatsApp (PROF-004); the parked fix is used whenever the live
/// fix's accuracy is worse than the parked fix's; when either accuracy is worse than 30 m the guidance says so. A
/// fixture pair 40 m apart, or with overlapping radii, shows close mode with the parked fix; with a live fix at 45 m
/// accuracy and a parked fix at 8 m the parked fix is used and the low-accuracy notice shows. (Call and WhatsApp
/// buttons belong to the screen.)
#[test]
fn find_005() {
    let (lat, lon) = (31.5, 74.3);
    let employer = Reading { pos: pt(lat, lon), accuracy: Metres::new(5) };
    let parked = ParkedFix { pos: pt(lat, east(lat, lon, 42.0)), accuracy: Metres::new(8), photo: None };
    let live40 = Reading { pos: pt(lat, east(lat, lon, 40.0)), accuracy: Metres::new(5) };
    let g = guide(employer, 0.0, Some(live40), Some(&parked)).unwrap();
    assert_eq!(g.mode, GuidanceMode::Close);
    assert!(g.show_parked && !g.used_parked && !g.low_accuracy_notice);

    // 100 m apart but radii 60 + 50 overlap: close.
    let wide_e = Reading { pos: employer.pos, accuracy: Metres::new(60) };
    let wide_d = Reading { pos: pt(lat, east(lat, lon, 100.0)), accuracy: Metres::new(50) };
    let g = guide(wide_e, 0.0, Some(wide_d), Some(&parked)).unwrap();
    assert_eq!(g.mode, GuidanceMode::Close);
    assert!(g.low_accuracy_notice);

    // Live fix at 45 m accuracy, parked fix at 8 m: the parked fix is used and the notice shows.
    let live45 = Reading { pos: pt(lat, east(lat, lon, 400.0)), accuracy: Metres::new(45) };
    let g = guide(employer, 0.0, Some(live45), Some(&parked)).unwrap();
    assert!(g.used_parked && g.low_accuracy_notice);
    assert!(within(g.distance_m, 42.0, 1.0));

    // A live fix better than the parked one wins; far apart is not close and the parked fix is not shown.
    let live4 = Reading { pos: pt(lat, east(lat, lon, 400.0)), accuracy: Metres::new(4) };
    let g = guide(employer, 0.0, Some(live4), Some(&parked)).unwrap();
    assert!(!g.used_parked && g.mode == GuidanceMode::Far && !g.show_parked && !g.low_accuracy_notice);
}

/// FIND-006: At a trip's last stop the driver's phone saves the parked fix automatically, the best-accuracy fix of the
/// stop's first 3 minutes (D-46); the driver may add one photo of the level or pillar sign with one tap; both are shown
/// in a find session. A fixture last stop with fixes at 25 m, 6 m and 40 m in its first 3 minutes saves the 6 m fix; a
/// photo is attached with one tap and shown in a find; nothing is required of the driver.
#[test]
fn find_006() {
    let at = |acc: u32, t_s: i64, lon: f64| TraceFix { accuracy: Metres::new(acc), ..fix(31.5, lon, t_s) };
    let stop = vec![at(25, 10, 74.3001), at(6, 60, 74.3002), at(40, 120, 74.3003), at(2, 200, 74.3004)];
    let p = parked_fix(&stop, 0).unwrap();
    assert_eq!((p.accuracy, p.pos), (Metres::new(6), pt(31.5, 74.3002)), "the 2 m fix came after 3 minutes");
    assert_eq!(p.photo, None, "nothing is required of the driver");
    let with = p.clone().with_photo("photo-1");
    assert_eq!(with.photo.as_deref(), Some("photo-1"));
    // Shown in a find session.
    let employer = Reading { pos: pt(31.5, 74.3), accuracy: Metres::new(5) };
    assert_eq!(guide(employer, 0.0, None, Some(&with)).unwrap().show_parked, with.photo.is_some() && guide(employer, 0.0, None, Some(&with)).unwrap().distance_m < 50.0);
    // A mock fix is never the parked fix; a stop with no fixes saves none.
    let mock = vec![TraceFix { mock: true, ..at(1, 5, 74.3) }];
    assert_eq!(parked_fix(&mock, 0), None);
    assert_eq!(parked_fix(&[], 0), None);
}

/// The bounded A* respects one-way roads and its search limit; speed limits carry their label.
#[test]
fn route_and_limits() {
    let tile = fixture();
    let g = RoadGraph::new(tile.edges());
    let idx = |way| tile.edges().iter().position(|e| e.way_id() == way).unwrap();
    // 1001 offset 0 to 1003 offset 100: around the junction, within the limit.
    let r = g.route_distance(EdgePos { edge: idx(1001), offset_m: 0.0 }, EdgePos { edge: idx(1003), offset_m: 100.0 }, 5_000.0).unwrap();
    assert!(within(r, edge_len(&tile, 1001) + 100.0, 1.0));
    assert_eq!(g.route_distance(EdgePos { edge: idx(1001), offset_m: 0.0 }, EdgePos { edge: idx(1003), offset_m: 100.0 }, 500.0), None);
    // A one-way edge cannot be driven backwards; roads 1001 and 1005 are not connected.
    let one = EdgePos { edge: idx(1005), offset_m: 400.0 };
    assert_eq!(g.route_distance(one, EdgePos { edge: idx(1005), offset_m: 100.0 }, 5_000.0), None);
    assert!(g.route_distance(EdgePos { edge: idx(1005), offset_m: 100.0 }, one, 5_000.0).is_some());
    assert_eq!(g.route_distance(EdgePos { edge: idx(1001), offset_m: 0.0 }, one, 50_000.0), None);

    let m = Matcher::new(&tile);
    let trip = m.match_trace(&[fix(31.5, 74.302, 0), fix(31.5, 74.3025, 5)]);
    let lim = limit_at(&trip.fixes[0], tile.edges()).unwrap();
    assert_eq!((lim.kmh, lim.kind), (60, LimitKind::Posted));
    assert!(excess_kmh(20.0, lim, 0.9, 0.8).is_some_and(|(over, _)| within(over, 12.0, 1e-9)));
    assert_eq!(excess_kmh(20.0, lim, 0.5, 0.8), None);
    let inferred = limit_at(&m.match_trace(&[fix(31.5, 74.315, 0), fix(31.5, 74.3155, 5)]).fixes[0], tile.edges()).unwrap();
    assert_eq!(inferred.kind, LimitKind::Inferred);
}
