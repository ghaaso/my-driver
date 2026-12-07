use md_sensing::harsh::{HarshEvent, HarshKind, HarshLevel};
use md_sensing::score::{counts_in_score, previous_average, week_metrics, weekly_score, Band, Score, WeeklyScore};
use md_sensing::speeding::{Kmh, LimitSource, SpeedingConfig, SpeedingEpisode};
use md_sensing::summary::TripDrivingSummary;
use md_types::time::Timestamp;

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

fn event(kind: HarshKind, level: HarshLevel) -> HarshEvent {
    HarshEvent { kind, level, start: Timestamp::from_unix_millis(0), duration_ms: 500, peak_mg: 400 }
}

fn episode(over: u32) -> SpeedingEpisode {
    SpeedingEpisode { start: Timestamp::from_unix_millis(0), duration_ms: 1000, peak: Kmh(50 + over), limit: Kmh(50), source: LimitSource::Posted }
}

fn trip(distance_m: u32, moving_s: u32, over_pct: f64, flags: u32, harsh: u32, severe: u32) -> TripDrivingSummary {
    TripDrivingSummary {
        distance_m,
        duration_s: 1800,
        moving_s,
        top_speed: Kmh(80),
        over_limit_pct: over_pct,
        speeding_episodes: flags,
        speeding_flags: flags,
        harsh_acceleration: harsh,
        harsh_braking: 0,
        harsh_cornering: 0,
        severe_events: severe,
        speed_variation: 10.0,
    }
}

/// DRIVE-003: for every trip and every week the metrics (distance, moving time, top speed, share over the limit, speeding episodes, harsh counts per 100 km, speed variation) equal the values computed by hand from the fixture, with the 4-week average beside them.
#[test]
fn drive_003() {
    // Fixes 0,10,20,30,40,0: moving = 4 s; 3 s medians 10,20,30,30 -> top 30; moving mean 25, variance 125.
    let speeds: Vec<Kmh> = [0, 10, 20, 30, 40, 0].map(Kmh).to_vec();
    let events = [event(HarshKind::Braking, HarshLevel::Harsh), event(HarshKind::Braking, HarshLevel::Harsh), event(HarshKind::Acceleration, HarshLevel::Severe)];
    let episodes = [episode(25), episode(15)];
    let t = TripDrivingSummary::compute(&speeds, 1000, &episodes, &events, &SpeedingConfig::default());
    assert_eq!((t.distance_m, t.duration_s, t.moving_s, t.top_speed), (1000, 5, 4, Kmh(30)));
    near(t.over_limit_pct, 50.0); // 2 s of 4 moving s
    assert_eq!((t.speeding_episodes, t.speeding_flags), (2, 1)); // 25 over flags, 15 over is a metric
    assert_eq!((t.harsh_acceleration, t.harsh_braking, t.harsh_cornering, t.severe_events), (1, 2, 0, 1));
    near(t.per_100km(t.harsh_braking), 200.0);
    near(t.speed_variation, 125f64.sqrt());

    // One bad fix cannot set the top speed.
    let spike: Vec<Kmh> = [60, 60, 200, 60, 60].map(Kmh).to_vec();
    assert_eq!(TripDrivingSummary::compute(&spike, 0, &[], &[], &SpeedingConfig::default()).top_speed, Kmh(60));

    // Week: distance-weighted from the trips, beside the average of previous weeks.
    let w = week_metrics(&[trip(40_000, 1000, 10.0, 1, 3, 1), trip(20_000, 1000, 0.0, 0, 1, 0)]);
    assert_eq!((w.distance_m, w.moving_s, w.top_speed_kmh, w.speeding_episodes), (60_000, 2000, 80, 1));
    near(w.over_limit_pct, 5.0);
    near(w.harsh_acceleration_per_100km, 4.0 * 100_000.0 / 60_000.0);
    near(w.speed_variation, 10.0);
    let prev = previous_average(&[w, week_metrics(&[trip(20_000, 1000, 0.0, 0, 0, 0)])]).expect("two weeks");
    assert_eq!(prev.distance_m, 40_000);
    near(prev.over_limit_pct, 2.5);
    assert!(previous_average(&[]).is_none());
}

/// DRIVE-007: a fixture week gives the score ADR-008 D6's formula gives by hand, between 0 and 100, with the band; short trips and thin weeks do not score; the function is pure over summaries (no pay, reward or goal input).
#[test]
fn drive_007() {
    // Scored trips: 60 km; over-limit 5 % (moving-time weighted); 1 flag -> 1.6667/100 km; 4 harsh -> 6.6667; 1 severe -> 1.6667.
    // S = 100 - 20 - 16.667 = 63.333; H = 100 - 33.333 - 25 = 41.667; score = round(38 + 16.667) = 55.
    let short = TripDrivingSummary { duration_s: 600, distance_m: 1000, ..trip(1000, 100, 100.0, 5, 9, 9) };
    assert!(!counts_in_score(&short));
    let week = [trip(40_000, 1000, 10.0, 1, 3, 1), trip(20_000, 1000, 0.0, 0, 1, 0), short];
    let WeeklyScore::Scored(s) = weekly_score(&week) else { panic!("enough driving") };
    assert_eq!(s.get(), 55);
    assert_eq!(s.band(), Band::High);

    // Clean driving scores 100; terrible driving floors both parts at 0.
    assert_eq!(weekly_score(&[trip(60_000, 1000, 0.0, 0, 0, 0)]), WeeklyScore::Scored(Score::new(100).expect("in range")));
    assert_eq!(weekly_score(&[trip(60_000, 1000, 100.0, 50, 50, 50)]), WeeklyScore::Scored(Score::new(0).expect("in range")));
    // Under 50 km of scored driving: no score.
    assert_eq!(weekly_score(&[trip(49_999, 1000, 0.0, 0, 0, 0)]), WeeklyScore::NotEnoughDriving);
    // Bands (90-100 low, 75-90 mild, 60-75 medium, 0-60 high).
    let band = |v| Score::new(v).expect("in range").band();
    assert_eq!((band(100), band(90), band(89), band(75), band(74), band(60), band(59)), (Band::Low, Band::Low, Band::Mild, Band::Mild, Band::Medium, Band::Medium, Band::High));
    assert!(Score::new(101).is_none());
}
