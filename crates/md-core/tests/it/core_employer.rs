//! Owner unit: md-core-employer. R1 tests MOV-026, MOV-042, PROF-004 and the owner-only checks (employer_inv_001).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::error::Error;

use jiff::civil::{Date, Weekday, date};
use jiff::tz::TimeZone;
use md_attendance::hours::{DayOff, Session};
use md_attendance::places::{DEFAULT_RADIUS_M, PlaceError, PlaceKind};
use md_attendance::geofence::Fix;
use md_attendance::rules::{MinuteOfDay, RuleBook, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::stops::Stop;
use md_attendance::trips::{CommandId, Destination, Started, TripAuthority};
use md_core::employer::{
    EmployerData, EmployerError, EmployerPlaces, PhoneNumber, Provenance, call, driving_score, whatsapp_link,
};
use md_core::ports::{Clock, ClockError, Telephony, TelephonyError};
use md_identity::roles::{Install, Role, RoleError};
use md_sensing::score::WeeklyScore;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::{Minutes, Timestamp};

type R = Result<(), Box<dyn Error>>;

const ZONE: &str = "Asia/Karachi";

fn owner() -> Install {
    Install::new(Role::Owner)
}

fn pos(lat_e7: i32, lon_e7: i32) -> Result<LatLon, Box<dyn Error>> {
    Ok(LatLon::new(Latitude::from_e7(lat_e7)?, Longitude::from_e7(lon_e7)?))
}

fn at(d: Date, h: i8, m: i8) -> Timestamp {
    let ts = TimeZone::get(ZONE).and_then(|tz| tz.to_timestamp(d.at(h, m, 0, 0))).expect("fixture time");
    Timestamp::from_unix_millis(ts.as_millisecond())
}

struct FixedClock(Timestamp);

impl Clock for FixedClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(self.0)
    }
}

/// The employer creates a place at a map point (default radius when none is given), edits it, and the old version is gone.
#[test]
fn mov_026() -> R {
    let (home, school) = (pos(311_000_000, 743_000_000)?, pos(311_100_000, 743_100_000)?);
    let mut places = EmployerPlaces::new();
    let id = places.create(&owner(), "Home", PlaceKind::Home, home, None)?;
    assert_eq!(places.fences().len(), 1);
    assert_eq!(places.fences()[0].radius, Metres::new(DEFAULT_RADIUS_M));

    // a radius under the minimum is refused and nothing is added
    assert!(matches!(
        places.create(&owner(), "Tiny", PlaceKind::Frequent, home, Some(50)),
        Err(EmployerError::Place(PlaceError::RadiusTooSmall { .. }))
    ));
    assert_eq!(places.live().count(), 1);

    let new = places.edit(&owner(), id, "School", PlaceKind::School, school, 200)?;
    assert_ne!(new, id);
    let live: Vec<_> = places.live().collect();
    assert_eq!(live.len(), 1);
    assert_eq!((live[0].name(), live[0].kind(), live[0].fence().centre, live[0].fence().radius), ("School", PlaceKind::School, school, Metres::new(200)));
    assert!(places.shape(id).is_none(), "the retired id is not live");
    assert_eq!(places.edit(&owner(), id, "Again", PlaceKind::Home, home, 200), Err(EmployerError::Place(PlaceError::UnknownPlace(id.get()))));
    Ok(())
}

fn rules() -> Result<RuleBook, Box<dyn Error>> {
    use Weekday::*;
    let seg = Segment::new(MinuteOfDay::from_hm(8, 0)?, MinuteOfDay::from_hm(16, 0)?)?;
    let set = RuleSet::new(
        date(2026, 12, 1),
        WeekMask::from_days(&[Monday, Tuesday, Wednesday, Thursday, Friday, Saturday])?,
        vec![seg],
        ZoneId::new(ZONE)?,
        Monday,
    )?;
    let mut book = RuleBook::default();
    book.add(set)?;
    Ok(book)
}

/// Today, the monthly grid, a day detail and a trip detail each return data with a provenance field.
#[test]
fn mov_042() -> R {
    let d = date(2026, 12, 7); // a Monday
    let book = rules()?;
    let sessions = [Session::new(at(d, 8, 0), Some(at(d, 16, 0)))];
    let mut authority = TripAuthority::default();
    let from = pos(311_000_000, 743_000_000)?;
    let fix = |t, p| Fix { at: t, pos: p, accuracy: Some(Metres::new(10)), is_mock: false, bssid: None };
    let Started::New(with_fixes) = authority.start(CommandId::new(1), at(d, 9, 0), from, Destination::Unnamed) else {
        panic!("first start is new")
    };
    authority.open_mut().expect("open").add_waypoint(pos(311_010_000, 743_000_000)?);
    authority.on_stop(&Stop { started_at: at(d, 9, 30), fix: fix(at(d, 9, 30), from) });
    authority.finish()?;
    let Started::New(bare) = authority.start(CommandId::new(2), at(d, 11, 0), from, Destination::Unnamed) else {
        panic!("second start is new")
    };
    authority.on_stop(&Stop { started_at: at(d, 11, 20), fix: fix(at(d, 11, 20), from) });
    authority.finish()?;

    let off = BTreeMap::from([(date(2026, 12, 8), DayOff { holiday: true, leave: false })]);
    let data = EmployerData { rules: &book, sessions: &sessions, trips: authority.finished(), off: &off };

    let day = data.day(&owner(), d)?;
    assert_eq!(day.hours.worked, Minutes::new(8 * 60));
    assert_eq!((day.provenance, day.trips.len()), (Provenance::Punches, 2));

    let today = data.today(&owner(), &FixedClock(at(d, 12, 0)))?;
    assert_eq!(today, day, "today is the day the injected clock names");

    let month = data.month(&owner(), d)?;
    assert_eq!(month.len(), 31);
    assert_eq!(month[0].day, date(2026, 12, 1));
    assert_eq!(month[30].day, date(2026, 12, 31));
    assert_eq!(month[6], day);
    assert_eq!(month[7].trips.len(), 0);

    assert_eq!(data.trip(&owner(), with_fixes)?.provenance, Provenance::Breadcrumbs { samples: 1 });
    assert_eq!(data.trip(&owner(), bare)?.provenance, Provenance::Estimate);
    // a trip id that is not in the data is an error, not an empty view
    let none = TripAuthority::default();
    let empty = EmployerData { trips: none.finished(), ..data };
    assert_eq!(empty.trip(&owner(), bare), Err(EmployerError::UnknownTrip(bare.get())));
    Ok(())
}

#[derive(Default)]
struct Dialler(RefCell<Vec<String>>);

impl Telephony for Dialler {
    fn dial(&self, number: &str) -> Result<(), TelephonyError> {
        self.0.borrow_mut().push(number.to_owned());
        Ok(())
    }
}

/// A call tap dials the stored number through the phone's dialler; a WhatsApp link is offered only where WhatsApp is installed;
/// the functions take no network or contacts port, so nothing else can be touched.
#[test]
fn prof_004() -> R {
    let n = PhoneNumber::new("+923001234567")?;
    let phone = Dialler::default();
    call(&phone, &n)?;
    assert_eq!(*phone.0.borrow(), ["+923001234567"]);
    assert_eq!(whatsapp_link(&n, true).as_deref(), Some("https://wa.me/923001234567"));
    assert_eq!(whatsapp_link(&n, false), None);
    for bad in ["", "+", "12345", "+92 300 1234567", "0300-1234567", "+9230012345678901", "tel:123456789"] {
        assert_eq!(PhoneNumber::new(bad), Err(EmployerError::BadNumber), "{bad:?}");
    }
    Ok(())
}

/// A driver install reaches none of the employer use cases, including the weekly score.
#[test]
fn employer_inv_001() -> R {
    let driver = Install::new(Role::Driver);
    let denied: Result<(), EmployerError> = Err(EmployerError::Role(RoleError::Unreachable));
    assert_eq!(driving_score(&driver, &[]).map(drop), denied);
    assert_eq!(driving_score(&owner(), &[]), Ok(WeeklyScore::NotEnoughDriving));
    let mut places = EmployerPlaces::new();
    assert_eq!(places.create(&driver, "Home", PlaceKind::Home, pos(311_000_000, 743_000_000)?, None).err(), denied.clone().err());
    assert_eq!(places.live().count(), 0);
    let book = rules()?;
    let off = BTreeMap::new();
    let data = EmployerData { rules: &book, sessions: &[], trips: &[], off: &off };
    assert_eq!(data.month(&driver, date(2026, 12, 1)).err(), denied.err());
    Ok(())
}
