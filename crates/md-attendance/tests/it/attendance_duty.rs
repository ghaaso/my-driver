//! Owner unit: md-attendance-duty. Tests of duty, presence, geofence, stops, trips and places.

use std::cell::{Cell, RefCell};

use md_attendance::duty::{
    Cadence, Coverage, DEFAULT_SHIFT_CAP, DutyError, DutyKind, DutySession, Interval, Sample, SamplerState, Tap, duty_intervals, sampler_state,
};
use md_attendance::geofence::{ARRIVAL_GATE_M, Bssid, Fix, RegistrationEvent, Registrar, Verdict, arrival_check, distance_m, judge};
use md_attendance::places::{PlaceBook, PlaceError, PlaceId, PlaceKind, PlaceRadius, Polygon};
use md_attendance::ports::{Clock, ClockError, Fence, GeofenceEvent, GeofenceSource, GeofenceSourceError};
use md_attendance::presence::{
    Alignment, OsCrossing, PresenceEngine, PresenceEvent, PresenceKind, Prompt, PromptGate, Punch, PunchKind, RECHECK_AFTER_SECS, Step, variance,
};
use md_attendance::stops::{DriverState, Stop, StopDetector, driver_state};
use md_attendance::trips::{CommandId, Destination, Purpose, Started, TripAuthority, TripError, unaccounted_away};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::{Minutes, Timestamp};

const BASE_MS: i64 = 1_700_000_000_000;
const LAT0: i32 = 315_000_000;
const LON0: i32 = 743_000_000;

fn ts(secs: i64) -> Timestamp {
    Timestamp::from_unix_millis(BASE_MS + secs * 1_000)
}

fn origin() -> LatLon {
    LatLon::new(Latitude::from_e7(LAT0).expect("lat"), Longitude::from_e7(LON0).expect("lon"))
}

/// A point `north` and `east` metres from `base` (flat approximation, fine at these distances).
fn off(base: LatLon, north: f64, east: f64) -> LatLon {
    let dlat = north / 111_319.49 * 1e7;
    let dlon = east / (111_319.49 * (f64::from(LAT0) / 1e7).to_radians().cos()) * 1e7;
    LatLon::new(
        Latitude::from_e7(base.lat().e7() + dlat.round() as i32).expect("lat"),
        Longitude::from_e7(base.lon().e7() + dlon.round() as i32).expect("lon"),
    )
}

fn fix_at(secs: i64, pos: LatLon, accuracy: u32) -> Fix {
    Fix { at: ts(secs), pos, accuracy: Some(Metres::new(accuracy)), is_mock: false, bssid: None }
}

struct TestClock(Cell<i64>);

impl TestClock {
    fn new(secs: i64) -> Self {
        Self(Cell::new(BASE_MS + secs * 1_000))
    }
    fn advance_secs(&self, secs: i64) {
        self.0.set(self.0.get() + secs * 1_000);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(Timestamp::from_unix_millis(self.0.get()))
    }
}

#[derive(Default)]
struct TestSource(RefCell<Vec<Fence>>);

impl GeofenceSource for TestSource {
    fn register(&self, fence: Fence) -> Result<(), GeofenceSourceError> {
        self.0.borrow_mut().push(fence);
        Ok(())
    }
    fn poll(&self) -> Result<Option<GeofenceEvent>, GeofenceSourceError> {
        Ok(None)
    }
}

/// A book with one circle place (default radius) at the origin and its id.
fn one_place(kind: PlaceKind) -> (PlaceBook, PlaceId) {
    let mut book = PlaceBook::default();
    let id = book.add_circle("Place", kind, origin(), None).expect("place");
    (book, id)
}

fn presence_event(kind: PresenceKind, secs: i64, confirmed: bool) -> PresenceEvent {
    let fix = fix_at(secs, origin(), 10);
    PresenceEvent {
        place: PlaceId::new(1),
        kind,
        verdict: if confirmed { Verdict::Inside } else { Verdict::Unknown },
        confirmed,
        fix_time: fix.at,
        confirming_fix: fix,
        earlier_fix: None,
        alert_time: ts(secs),
    }
}

/// Duty starts and stops only by the driver's tap, and each start or stop records a fix, its accuracy, isMock, the connected BSSID and the time.
#[test]
fn mov_001() {
    let clock = TestClock::new(0);
    let mut duty = DutySession::default();
    assert!(duty.records().is_empty(), "no record without a tap");
    let bssid = Bssid::parse("AA:BB:CC:00:11:22").expect("bssid");
    let fix = Fix { bssid: Some(bssid.clone()), ..fix_at(0, origin(), 12) };

    let started = duty.start(Tap::now(&clock).expect("tap"), fix.clone(), None).expect("start");
    assert_eq!(started.record.kind, DutyKind::Start);
    assert_eq!(started.record.at, ts(0));
    assert_eq!(started.record.fix.accuracy, Some(Metres::new(12)));
    assert!(!started.record.fix.is_mock);
    assert_eq!(started.record.fix.bssid, Some(bssid));

    clock.advance_secs(3_600);
    let stopped = duty.stop(Tap::now(&clock).expect("tap"), fix).expect("stop");
    assert_eq!((stopped.kind, stopped.at), (DutyKind::Stop, ts(3_600)));
    assert_eq!(duty.records().len(), 2);

    // A stop with no duty open is refused and leaves no record.
    assert_eq!(duty.stop(Tap::now(&clock).expect("tap"), fix_at(0, origin(), 5)), Err(DutyError::NotOn));
    assert_eq!(duty.records().len(), 2);
}

/// With duty off and no find session, zero fixes are stored over a test day; no code path requests a position on demand except a find session.
#[test]
fn mov_002() {
    let mut duty = DutySession::default();
    for hour in 0..24 {
        assert_eq!(duty.accept_fix(fix_at(hour * 3_600, origin(), 10)), Err(DutyError::NotOnDuty));
    }
    assert!(duty.fixes().is_empty());
    assert!(!duty.sampling_allowed());

    duty.begin_find_session();
    assert!(duty.sampling_allowed());
    assert_eq!(duty.accept_fix(fix_at(100, origin(), 10)), Ok(()));
    duty.end_find_session();
    assert!(!duty.sampling_allowed());
    assert_eq!(duty.fixes().len(), 1);
}

/// A duty left open past the shift cap (default 14 h) stays open, sampler_state = expired, and one flag is raised.
#[test]
fn mov_003() {
    let clock = TestClock::new(0);
    let mut duty = DutySession::default();
    assert_eq!(DEFAULT_SHIFT_CAP, Minutes::new(840));
    duty.start(Tap::now(&clock).expect("tap"), fix_at(0, origin(), 10), None).expect("start");
    let cadence = Cadence::from_secs(300);

    clock.advance_secs(14 * 3_600);
    assert_eq!(duty.check_cap(&clock), Ok(None), "exactly at the cap is not past it");
    clock.advance_secs(60);
    let flag = duty.check_cap(&clock).expect("clock").expect("one flag");
    assert_eq!((flag.duty_started, flag.cap_at), (ts(0), ts(14 * 3_600)));
    assert_eq!(duty.check_cap(&clock), Ok(None), "the flag is raised once");

    assert_eq!(duty.open_since(), Some(ts(0)), "never auto-closed");
    let now = clock.now().expect("now");
    assert_eq!(sampler_state(&duty, now, true, &[], cadence), Ok(SamplerState::Expired));
}

/// Staying within 100 m for 5 minutes writes one stop record; leaving at 4 minutes writes none.
#[test]
fn mov_009() {
    let here = origin();
    let mut det = StopDetector::default();
    let stops: Vec<Stop> = (0..=7).filter_map(|m| det.observe(&fix_at(m * 60, off(here, 20.0, 0.0), 10), None)).collect();
    assert_eq!(stops.len(), 1, "one record per stay");
    assert_eq!(stops[0].started_at, ts(0));

    let mut det = StopDetector::default();
    let early: Vec<Stop> = (0..=4).filter_map(|m| det.observe(&fix_at(m * 60, here, 10), None)).collect();
    assert!(early.is_empty());
    assert!(det.observe(&fix_at(5 * 60 - 1, off(here, 500.0, 0.0), 10), None).is_none(), "left after 4 min 59 s");
    assert!(det.observe(&fix_at(6 * 60, off(here, 500.0, 0.0), 10), None).is_none(), "the timer restarts at the new place");

    // STILL for the stop timer also makes a stop, timed from when the activity went still.
    let mut det = StopDetector::default();
    assert!(det.observe(&fix_at(0, here, 10), Some(ts(0))).is_none());
    let still = det.observe(&fix_at(5 * 60, off(here, 150.0, 0.0), 10), Some(ts(0))).expect("still stop");
    assert_eq!(still.started_at, ts(0));
}

/// A finished trip's record contains all six fields.
#[test]
fn mov_010() {
    let mut trips = TripAuthority::default();
    let from = origin();
    let to = off(from, 3_000.0, 0.0);
    assert!(matches!(trips.start(CommandId::new(1), ts(0), from, Destination::Unnamed), Started::New(_)));
    let open = trips.open_mut().expect("open");
    open.add_waypoint(off(from, 1_000.0, 0.0));
    open.set_purpose(Purpose::Errand("school run".to_owned()));
    open.set_passengers(2);
    open.add_waiting(Minutes::new(12)).expect("waiting");
    trips.on_stop(&Stop { started_at: ts(900), fix: fix_at(900, to, 10) });
    let trip = trips.finish().expect("finish");
    assert_eq!((trip.start.at, trip.start.pos), (ts(0), from));
    assert_eq!((trip.stop.at, trip.stop.pos), (ts(900), to));
    assert_eq!(trip.waypoints.len(), 1);
    assert_eq!(trip.purpose, Purpose::Errand("school run".to_owned()));
    assert_eq!(trip.passengers, 2);
    assert_eq!(trip.waiting, Minutes::new(12));
}

/// A stop outside the home place on duty sets waiting; a stop inside home does not.
#[test]
fn mov_011() {
    let (book, id) = one_place(PlaceKind::Home);
    let home = book.get(id).expect("home");
    let stop_at = |pos| Stop { started_at: ts(0), fix: fix_at(0, pos, 10) };
    assert_eq!(driver_state(true, Some(&stop_at(off(origin(), 2_000.0, 0.0))), home), DriverState::Waiting);
    assert_eq!(driver_state(true, Some(&stop_at(origin())), home), DriverState::Stopped);
    assert_eq!(driver_state(true, Some(&stop_at(off(origin(), 155.0, 0.0))), home), DriverState::Stopped, "unknown is not waiting");
    assert_eq!(driver_state(false, Some(&stop_at(off(origin(), 2_000.0, 0.0))), home), DriverState::OffDuty);
    assert_eq!(driver_state(true, None, home), DriverState::Moving);
}

/// Two start commands in a row (online and offline) yield one trip.
#[test]
fn mov_014() {
    let mut trips = TripAuthority::default();
    let first = trips.start(CommandId::new(1), ts(0), origin(), Destination::Unnamed);
    let Started::New(id) = first else { panic!("first start opens a trip: {first:?}") };
    assert_eq!(trips.start(CommandId::new(2), ts(1), origin(), Destination::Unnamed), Started::AlreadyOpen(id));
    assert_eq!(trips.start(CommandId::new(1), ts(2), origin(), Destination::Unnamed), Started::Replayed);
    trips.on_stop(&Stop { started_at: ts(600), fix: fix_at(600, origin(), 10) });
    trips.finish().expect("finish");
    // The offline copy arriving after the trip finished does not start another.
    assert_eq!(trips.start(CommandId::new(2), ts(700), origin(), Destination::Unnamed), Started::Replayed);
    assert_eq!(trips.finished().len(), 1);
    assert_eq!(trips.finish(), Err(TripError::NoOpenTrip));
}

/// Arrival equals the first confirmed inside fix time and does not change after a later event on the fixture.
#[test]
fn mov_015() {
    let (book, id) = one_place(PlaceKind::Parking);
    let place = book.get(id).expect("place");
    let mut engine = PresenceEngine::default();
    let mut trips = TripAuthority::default();
    trips.start(CommandId::new(1), ts(0), off(origin(), 5_000.0, 0.0), Destination::Place(id));

    let crossing = |alert| OsCrossing { place: id, kind: PresenceKind::Arrive, alert_at: ts(alert) };
    let far = |secs| fix_at(secs, off(origin(), 900.0, 0.0), 10);
    // A contradicted arrival does not anchor the trip.
    let Step::Recheck(p) = engine.on_crossing(place, crossing(0), far(0)) else { panic!("expected a re-check") };
    trips.on_presence(&engine.on_recheck(place, p, far(20)));
    assert_eq!(trips.open_mut().expect("open").arrival(), None);

    let Step::Stored(first) = engine.on_crossing(place, crossing(400), fix_at(300, origin(), 10)) else { panic!("confirmed at once") };
    trips.on_presence(&first);
    let Step::Stored(later) = engine.on_crossing(place, crossing(1_000), fix_at(950, origin(), 10)) else { panic!("confirmed at once") };
    trips.on_presence(&later);
    assert_eq!(trips.open_mut().expect("open").arrival().map(|a| a.at), Some(ts(300)));
    assert_eq!(trips.finish().expect("finish").stop.at, ts(300));
}

/// A departure on duty fires one local notification; a second within 1 h does not; a home entry within 10 min of a prior one does not.
#[test]
fn mov_016() {
    let mut gate = PromptGate::default();
    let depart = |secs, confirmed| presence_event(PresenceKind::Depart, secs, confirmed);
    assert_eq!(gate.on_event(&depart(0, true), PlaceKind::Office, false), None, "off duty");
    assert_eq!(gate.on_event(&depart(0, false), PlaceKind::Office, true), None, "contradicted: no notification");
    assert_eq!(gate.on_event(&depart(0, true), PlaceKind::Office, true), Some(Prompt::StartTrip));
    assert_eq!(gate.on_event(&depart(30 * 60, true), PlaceKind::Office, true), None);
    assert_eq!(gate.on_event(&depart(61 * 60, true), PlaceKind::Office, true), Some(Prompt::StartTrip));

    let enter = |secs| presence_event(PresenceKind::Arrive, secs, true);
    assert_eq!(gate.on_event(&enter(0), PlaceKind::Home, true), Some(Prompt::Return));
    assert_eq!(gate.on_event(&enter(5 * 60), PlaceKind::Home, true), None);
    assert_eq!(gate.on_event(&enter(11 * 60), PlaceKind::Home, true), Some(Prompt::Return));
    assert_eq!(gate.on_event(&enter(30 * 60), PlaceKind::Office, true), None, "only home prompts a return");
}

/// An employer creates at least 5 named places of different kinds and each is stored and returned.
#[test]
fn mov_017() {
    let mut book = PlaceBook::default();
    let kinds = [PlaceKind::Home, PlaceKind::Parking, PlaceKind::Office, PlaceKind::School, PlaceKind::Frequent];
    let ids: Vec<PlaceId> = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| book.add_circle(&format!("place {i}"), *kind, off(origin(), 1_000.0 * i as f64, 0.0), None).expect("add"))
        .collect();
    assert_eq!(book.list().len(), 5);
    for (i, id) in ids.iter().enumerate() {
        let p = book.get(*id).expect("returned");
        assert_eq!((p.name(), p.kind()), (format!("place {i}").as_str(), kinds[i]));
    }
    assert_eq!(book.add_circle("  ", PlaceKind::Home, origin(), None), Err(PlaceError::EmptyName));
}

/// A self-intersecting polygon is refused at entry; fixes give inside when inside and farther from the boundary than their accuracy, outside when outside and farther, unknown otherwise; a fix inside a hole is outside.
#[test]
fn mov_018() {
    let corner = |n, e| off(origin(), n, e);
    let bowtie = vec![corner(-200.0, -200.0), corner(200.0, 200.0), corner(200.0, -200.0), corner(-200.0, 200.0)];
    assert_eq!(Polygon::new(bowtie, vec![]), Err(PlaceError::SelfIntersecting));
    let square = || vec![corner(-200.0, -200.0), corner(-200.0, 200.0), corner(200.0, 200.0), corner(200.0, -200.0)];
    let hole = vec![corner(-50.0, -50.0), corner(-50.0, 50.0), corner(50.0, 50.0), corner(50.0, -50.0)];
    let stray = vec![corner(1_000.0, 1_000.0), corner(1_000.0, 1_100.0), corner(1_100.0, 1_100.0)];
    assert_eq!(Polygon::new(square(), vec![stray]), Err(PlaceError::BadHole));

    let mut book = PlaceBook::default();
    let id = book.add_polygon("yard", PlaceKind::Parking, Polygon::new(square(), vec![hole]).expect("valid")).expect("add");
    let place = book.get(id).expect("place");
    let verdict = |n, e, acc| judge(place, &fix_at(0, corner(n, e), acc), false);
    assert_eq!(verdict(120.0, 120.0, 10), Verdict::Inside);
    assert_eq!(verdict(500.0, 0.0, 10), Verdict::Outside);
    assert_eq!(verdict(195.0, 0.0, 10), Verdict::Unknown, "5 m inside the edge with 10 m accuracy");
    assert_eq!(verdict(205.0, 0.0, 10), Verdict::Unknown, "5 m outside the edge with 10 m accuracy");
    assert_eq!(verdict(0.0, 0.0, 10), Verdict::Outside, "inside the hole");
    assert_eq!(verdict(0.0, 0.0, 0), Verdict::Unknown, "no usable accuracy");
    assert_eq!(verdict(0.0, 0.0, 101), Verdict::Unknown, "accuracy over 100 m");
    assert!(distance_m(origin(), corner(100.0, 0.0)) > 99.0);
}

/// No place is registered while off duty; each of the four re-registration events triggers registration in a test.
#[test]
fn mov_019() {
    let mut book = PlaceBook::default();
    book.add_circle("home", PlaceKind::Home, origin(), None).expect("add");
    book.add_circle("office", PlaceKind::Office, off(origin(), 5_000.0, 0.0), None).expect("add");
    let src = TestSource::default();
    let mut registrar = Registrar::default();
    for off_duty_event in [RegistrationEvent::Reboot, RegistrationEvent::DataClear, RegistrationEvent::GeofenceNotAvailable] {
        assert_eq!(registrar.on_event(off_duty_event, book.list(), &src), Ok(0));
    }
    assert!(src.0.borrow().is_empty(), "nothing registered off duty");

    let mut expected = 0;
    for event in [
        RegistrationEvent::DutyStart,
        RegistrationEvent::Reboot,
        RegistrationEvent::DataClear,
        RegistrationEvent::GeofenceNotAvailable,
    ] {
        assert_eq!(registrar.on_event(event, book.list(), &src), Ok(2), "{event:?}");
        expected += 2;
        assert_eq!(src.0.borrow().len(), expected);
    }
    assert_eq!(registrar.on_event(RegistrationEvent::DutyStop, book.list(), &src), Ok(0));
    assert_eq!(registrar.on_event(RegistrationEvent::Reboot, book.list(), &src), Ok(0));
    assert_eq!(src.0.borrow().len(), expected);
}

/// Departure below the threshold is not a departure; repeats within 3 min collapse; a contradicted crossing is stored confirmed=false.
#[test]
fn mov_022() {
    assert_eq!(RECHECK_AFTER_SECS, 20);
    let (book, id) = one_place(PlaceKind::Home); // radius 150: departure needs beyond 225 m
    let place = book.get(id).expect("place");
    let mut engine = PresenceEngine::default();
    let depart = |alert| OsCrossing { place: id, kind: PresenceKind::Depart, alert_at: ts(alert) };
    let at = |secs, north| fix_at(secs, off(origin(), north, 0.0), 10);

    let Step::Recheck(pending) = engine.on_crossing(place, depart(0), at(0, 200.0)) else { panic!("200 m is below the threshold") };
    let stored = engine.on_recheck(place, pending, at(20, 200.0));
    assert!(!stored.confirmed, "contradicted crossings are kept with confirmed=false");
    assert_eq!(stored.verdict, Verdict::Outside);
    assert!(stored.earlier_fix.is_some());

    assert_eq!(engine.on_crossing(place, depart(120), at(120, 400.0)), Step::Debounced, "repeat inside 3 min");
    let Step::Stored(real) = engine.on_crossing(place, depart(200), at(200, 400.0)) else { panic!("400 m is a departure") };
    assert!(real.confirmed);

    // A re-check that confirms turns the crossing into a confirmed one.
    let arrive = |alert| OsCrossing { place: id, kind: PresenceKind::Arrive, alert_at: ts(alert) };
    let Step::Recheck(pending) = engine.on_crossing(place, arrive(1_000), at(1_000, 1_000.0)) else { panic!("outside is not an arrival") };
    assert!(engine.on_recheck(place, pending, fix_at(1_020, origin(), 10)).confirmed);
    assert_eq!(engine.log().len(), 3);
}

/// The stored event time equals the confirming fix time on a delayed-alert fixture.
#[test]
fn mov_023() {
    let (book, id) = one_place(PlaceKind::Home);
    let mut engine = PresenceEngine::default();
    let crossing = OsCrossing { place: id, kind: PresenceKind::Arrive, alert_at: ts(240) };
    let Step::Stored(ev) = engine.on_crossing(book.get(id).expect("place"), crossing, fix_at(10, origin(), 10)) else { panic!("confirmed") };
    assert_eq!(ev.fix_time, ts(10));
    assert_eq!(ev.alert_time, ts(240));
}

/// A new place without a radius is stored with 150 m.
#[test]
fn mov_024() {
    let (book, id) = one_place(PlaceKind::Home);
    let fence = book.get(id).expect("place").fence();
    assert_eq!(fence.radius, Metres::new(150));
    assert_eq!(PlaceRadius::default().get(), Metres::new(150));
}

/// A failed arrival check shows a warning and the driver's action completes.
#[test]
fn mov_025() {
    let (book, id) = one_place(PlaceKind::Office);
    let place = book.get(id).expect("place");
    let clock = TestClock::new(0);
    let mut duty = DutySession::default();
    let far = fix_at(0, off(origin(), 1_000.0, 0.0), 10);
    let started = duty.start(Tap::now(&clock).expect("tap"), far, Some(place)).expect("the punch completes");
    assert!(started.warning.is_some());
    assert_eq!(duty.records().len(), 1);
}

/// The ported duty_intervals and sampler_state cases pass. Fixtures follow the design's rules (LOCATION-PRESENCE section 5); EMS's own case list is not in this repository.
#[test]
fn mov_031() {
    let cadence = Cadence::from_secs(300); // gaps over 600 s are no data
    let s = |secs, v| Sample { at: ts(secs), verdict: v };
    let iv = |from, to, state| Interval { from: ts(from), to: ts(to), state };

    let samples = [s(0, Some(Verdict::Inside)), s(300, None), s(600, Some(Verdict::Unknown)), s(2_000, Some(Verdict::Outside))];
    assert_eq!(
        duty_intervals(ts(0), ts(2_600), &samples, cadence),
        vec![
            iv(0, 600, Coverage::Inside),     // an unjudged sample inherits while the verdict is within 2x cadence
            iv(600, 1_200, Coverage::Unknown),
            iv(1_200, 2_000, Coverage::NoData), // a gap over 2x cadence
            iv(2_000, 2_600, Coverage::Outside),
        ]
    );
    // An unjudged sample whose last verdict is older than 2x cadence is unknown, not inherited.
    let stale = [s(0, Some(Verdict::Inside)), s(700, None)];
    assert_eq!(duty_intervals(ts(0), ts(800), &stale, cadence)[2], iv(700, 800, Coverage::Unknown));

    let clock = TestClock::new(0);
    let mut duty = DutySession::default();
    let now = |secs| ts(secs);
    assert_eq!(sampler_state(&duty, now(0), true, &[], cadence), Ok(SamplerState::NotExpected));
    duty.start(Tap::now(&clock).expect("tap"), fix_at(0, origin(), 10), None).expect("start");
    assert_eq!(sampler_state(&duty, now(100), false, &[], cadence), Ok(SamplerState::UnknownFence));
    assert_eq!(sampler_state(&duty, now(100), true, &[], cadence), Ok(SamplerState::Pending));
    assert_eq!(sampler_state(&duty, now(700), true, &[], cadence), Ok(SamplerState::Silent));
    let judged = [s(100, Some(Verdict::Inside))];
    assert_eq!(sampler_state(&duty, now(200), true, &judged, cadence), Ok(SamplerState::Ok));
    assert_eq!(sampler_state(&duty, now(900), true, &judged, cadence), Ok(SamplerState::Stale));
    let unjudged = [s(100, None), s(150, Some(Verdict::Unknown))];
    assert_eq!(sampler_state(&duty, now(200), true, &unjudged, cadence), Ok(SamplerState::Pending), "never ok without positive evidence");
    assert_eq!(sampler_state(&duty, now(15 * 3_600), true, &judged, cadence), Ok(SamplerState::Expired));
}

/// Time outside home that is covered by a trip raises no away flag.
#[test]
fn mov_032() {
    let mut trips = TripAuthority::default();
    trips.start(CommandId::new(1), ts(3_600), origin(), Destination::Unnamed);
    trips.on_stop(&Stop { started_at: ts(7_200), fix: fix_at(7_200, origin(), 10) });
    trips.finish().expect("finish");
    let outside = [Interval { from: ts(3_600), to: ts(10_800), state: Coverage::Outside }, Interval { from: ts(0), to: ts(3_600), state: Coverage::Inside }];
    assert_eq!(unaccounted_away(&outside, trips.finished()), vec![(ts(7_200), ts(10_800))], "only the uncovered hour is away");
    let covered = [Interval { from: ts(4_000), to: ts(7_000), state: Coverage::Outside }];
    assert!(unaccounted_away(&covered, trips.finished()).is_empty());
}

/// A stored presence event has kind arrive or depart and a confirmed boolean.
#[test]
fn mov_043() {
    let (book, id) = one_place(PlaceKind::Home);
    let place = book.get(id).expect("place");
    let mut engine = PresenceEngine::default();
    let crossing = OsCrossing::from(GeofenceEvent { at: ts(0), fence_id: id.get(), entered: true });
    assert_eq!(crossing.kind, PresenceKind::Arrive);
    let Step::Stored(ev) = engine.on_crossing(place, crossing, fix_at(0, origin(), 10)) else { panic!("confirmed") };
    assert_eq!((ev.kind, ev.confirmed), (PresenceKind::Arrive, true));
    assert_eq!(OsCrossing::from(GeofenceEvent { at: ts(0), fence_id: 1, entered: false }).kind, PresenceKind::Depart);
}

/// Saving a 99 m radius is refused and 100 m is accepted.
#[test]
fn mov_047() {
    assert!(matches!(PlaceRadius::new(Metres::new(99)), Err(PlaceError::RadiusTooSmall { .. })));
    assert_eq!(PlaceRadius::new(Metres::new(100)).map(PlaceRadius::get), Ok(Metres::new(100)));
}

/// A crossing with no punch is logged and appears in the variance result.
#[test]
fn int_25() {
    let (book, id) = one_place(PlaceKind::Office);
    let place = book.get(id).expect("place");
    let mut engine = PresenceEngine::default();
    let cross = |kind, alert| OsCrossing { place: id, kind, alert_at: ts(alert) };
    engine.on_crossing(place, cross(PresenceKind::Arrive, 0), fix_at(0, origin(), 10));
    engine.on_crossing(place, cross(PresenceKind::Depart, 3_600), fix_at(3_600, off(origin(), 500.0, 0.0), 10));
    assert_eq!(engine.log().len(), 2, "logged without any punch");

    let punches = [Punch { at: ts(60), kind: PunchKind::Start }];
    let rows = variance(engine.log(), &punches, Minutes::new(10));
    assert_eq!(rows.len(), 2);
    assert!(matches!(rows[0].alignment, Alignment::Punched { offset_ms: 60_000, .. }));
    assert_eq!(rows[1].alignment, Alignment::NoPunch);
    assert_eq!(rows[1].event.kind, PresenceKind::Depart);
}

/// A fix is stored only between duty start and duty end, or during a find session; none otherwise; no pause control exists on duty.
#[test]
fn prv_007() {
    let clock = TestClock::new(0);
    let mut duty = DutySession::default();
    assert_eq!(duty.accept_fix(fix_at(-10, origin(), 10)), Err(DutyError::NotOnDuty));
    duty.start(Tap::now(&clock).expect("tap"), fix_at(0, origin(), 10), None).expect("start");
    assert_eq!(duty.accept_fix(fix_at(-10, origin(), 10)), Err(DutyError::BeforeDutyStart));
    assert_eq!(duty.accept_fix(fix_at(60, origin(), 10)), Ok(()));
    clock.advance_secs(120);
    duty.stop(Tap::now(&clock).expect("tap"), fix_at(120, origin(), 10)).expect("stop");
    assert_eq!(duty.accept_fix(fix_at(180, origin(), 10)), Err(DutyError::NotOnDuty));
    assert_eq!(duty.fixes().len(), 1);
    // There is no pause: `DutySession` has no method that suspends sampling while the duty is open (structural, by the API).
    duty.begin_find_session();
    assert_eq!(duty.accept_fix(fix_at(200, origin(), 10)), Ok(()));
    assert_eq!(duty.fixes().len(), 2);
}

/// The arrival check warns with a distance and does not block the punch.
#[test]
fn g_40() {
    let (book, id) = one_place(PlaceKind::Office);
    let place = book.get(id).expect("place");
    let at = |north, acc| fix_at(0, off(origin(), north, 0.0), acc);
    let warning = arrival_check(place, &at(400.0, 10)).expect("over 250 m warns");
    assert!((399..=401).contains(&warning.distance.get()), "distance {:?}", warning.distance);
    assert_eq!(warning.radius, Metres::new(ARRIVAL_GATE_M), "radius widened to the gate");
    assert_eq!(arrival_check(place, &at(200.0, 10)), None, "inside the widened radius");
    assert_eq!(arrival_check(place, &at(400.0, 500)), None, "an unconfident fix gives no warning");
    assert_eq!(arrival_check(place, &Fix { is_mock: true, ..at(400.0, 10) }), None);

    let mut duty = DutySession::default();
    let clock = TestClock::new(0);
    let started = duty.start(Tap::now(&clock).expect("tap"), at(400.0, 10), Some(place)).expect("never blocked");
    assert!(started.warning.is_some() && duty.open_since().is_some());

    // An offline-queued punch replays ungated.
    let mut queued = DutySession::default();
    let replayed = queued.start(Tap::replay(ts(5)), at(400.0, 10), Some(place)).expect("replay");
    assert_eq!(replayed.warning, None);
    assert_eq!(replayed.record.at, ts(5));
}
