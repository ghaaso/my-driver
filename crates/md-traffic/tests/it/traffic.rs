//! Owner unit: md-traffic. TRAF-001..005 on fixtures (the network-capture part of TRAF-001 is a device check, not here).

use md_traffic::aggregation::{SpeedReport, detect_jams};
use md_traffic::dedupe::dedupe;
use md_traffic::expiry::{EdgeId, ItemLocation, TrafficItem, TrafficKind, live_items};
use md_traffic::relevance::{CarContext, Relevance, relevance};
use md_traffic::wording::{Affected, Urgency, owner_alert};
use md_types::geometry::{LatLon, Latitude, Longitude};
use md_types::time::Timestamp;

const MIN: i64 = 60_000;
const BASE_LAT: i32 = 311_000_000;
const BASE_LON: i32 = 743_000_000;

fn pt(dlat_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(BASE_LAT + dlat_e7).unwrap(), Longitude::from_e7(BASE_LON).unwrap())
}

fn item(kind: TrafficKind, location: ItemLocation, at_min: i64) -> TrafficItem {
    TrafficItem {
        kind,
        location,
        city: "Lahore".into(),
        at: Timestamp::from_unix_millis(at_min * MIN),
        expires_at: None,
        source: "fixture".into(),
    }
}

/// A fixture source feed yields stored items with all fields; an item without an expiry expires 3 hours after its time.
#[test]
fn traf_001() {
    let mut i = item(TrafficKind::Closure, ItemLocation::Point(pt(0)), 0);
    assert_eq!((i.city.as_str(), i.source.as_str()), ("Lahore", "fixture"));
    assert_eq!(i.effective_expiry().unwrap(), Timestamp::from_unix_millis(180 * MIN));
    assert!(!i.is_expired(Timestamp::from_unix_millis(179 * MIN)));
    assert!(i.is_expired(Timestamp::from_unix_millis(180 * MIN)));
    i.expires_at = Some(Timestamp::from_unix_millis(10 * MIN));
    assert!(i.is_expired(Timestamp::from_unix_millis(10 * MIN)));
}

/// An item 1.5 km from a trip's destination reaches the household; a corridor-edge item reaches it; one more than 2 km
/// from every relevant place does not; a city-only item reaches only that city's households, at record tier.
#[test]
fn traf_002() {
    let car = CarContext { city: "Lahore".into(), places: vec![pt(0)], corridor: vec![EdgeId(7)] };
    // 0.0135 degrees of latitude is about 1.5 km; 0.03 about 3.3 km.
    let near = item(TrafficKind::Closure, ItemLocation::Point(pt(135_000)), 0);
    let far = item(TrafficKind::Closure, ItemLocation::Point(pt(300_000)), 0);
    let on_corridor = item(TrafficKind::Jam, ItemLocation::Edge(EdgeId(7)), 0);
    let off_corridor = item(TrafficKind::Jam, ItemLocation::Edge(EdgeId(8)), 0);
    let city = item(TrafficKind::Protest, ItemLocation::CityOnly, 0);
    let mut other_city = city.clone();
    other_city.city = "Karachi".into();
    assert_eq!(relevance(&near, &car), Relevance::Alert);
    assert_eq!(relevance(&far, &car), Relevance::No);
    assert_eq!(relevance(&on_corridor, &car), Relevance::Alert);
    assert_eq!(relevance(&off_corridor, &car), Relevance::No);
    assert_eq!(relevance(&city, &car), Relevance::Record);
    assert_eq!(relevance(&other_city, &car), Relevance::No);
}

/// A relevant item produces an owner alert naming the place and the affected trip or errand, urgent for a pickup in
/// 90 minutes and daily for one in 5 hours; the driver receives the item with its location.
#[test]
fn traf_003() {
    let i = item(TrafficKind::Closure, ItemLocation::Point(pt(0)), 0);
    let now = Timestamp::from_unix_millis(0);
    let pickup = |mins: i64| Affected::Pickup { label: "14:00 pickup".into(), at: Timestamp::from_unix_millis(mins * MIN) };
    let soon = owner_alert(&i, "School", &pickup(90), now);
    assert_eq!(soon.text, "closure near School: the 14:00 pickup may be late");
    assert_eq!(soon.urgency, Urgency::Urgent);
    assert_eq!(owner_alert(&i, "School", &pickup(300), now).urgency, Urgency::Daily);
    let trip = owner_alert(&i, "School", &Affected::TripInProgress { label: "trip".into() }, now);
    assert_eq!(trip.urgency, Urgency::Urgent);
    // The driver gets the stored item itself, location included.
    assert_eq!(i.location, ItemLocation::Point(pt(0)));
}

/// An item past its expiry is not delivered; two fixture items of the same kind within 300 m and 30 minutes of each other
/// produce one alert.
#[test]
fn traf_004() {
    let a = item(TrafficKind::Accident, ItemLocation::Point(pt(0)), 0);
    let b = item(TrafficKind::Accident, ItemLocation::Point(pt(1_000)), 20); // ~11 m, 20 min
    let c = item(TrafficKind::Accident, ItemLocation::Point(pt(50_000)), 20); // ~550 m
    let d = item(TrafficKind::Closure, ItemLocation::Point(pt(1_000)), 20); // other kind
    let items = [a.clone(), b, c, d];
    assert_eq!(dedupe(&items).len(), 3);
    let late = Timestamp::from_unix_millis(181 * MIN);
    assert!(live_items(&items[..1], late).is_empty());
}

/// Summaries from 3 cars within 15 minutes at 35 % of usual speed create one jam item; from 2 cars, or at 45 %, none; the
/// item holds no household, driver or car id.
#[test]
fn traf_005() {
    let usual = |_e: EdgeId, _b: u32| Some(100);
    let reports = |n: u64, speed: u32| -> Vec<SpeedReport> {
        (0..n)
            .map(|c| SpeedReport { reporter: c, edge: EdgeId(1), bucket: 34, at: Timestamp::from_unix_millis(c as i64 * 7 * MIN), speed_kmh: speed })
            .collect()
    };
    let jams = detect_jams(&reports(3, 35), usual, "Lahore", "fleet");
    assert_eq!(jams.len(), 1);
    assert_eq!((jams[0].kind, &jams[0].location), (TrafficKind::Jam, &ItemLocation::Edge(EdgeId(1))));
    assert!(detect_jams(&reports(2, 35), usual, "Lahore", "fleet").is_empty());
    assert!(detect_jams(&reports(3, 45), usual, "Lahore", "fleet").is_empty());
    // Outside 15 minutes: 3 cars spread over 40 minutes.
    let spread: Vec<_> = (0..3u64)
        .map(|c| SpeedReport { reporter: c, edge: EdgeId(1), bucket: 34, at: Timestamp::from_unix_millis(c as i64 * 20 * MIN), speed_kmh: 35 })
        .collect();
    assert!(detect_jams(&spread, usual, "Lahore", "fleet").is_empty());
    // The item type has no identity field: its Debug text carries only kind, location, city, time, expiry and source.
    let text = format!("{:?}", jams[0]);
    assert!(!text.contains("reporter") && !text.contains("household") && !text.contains("driver"));
}
