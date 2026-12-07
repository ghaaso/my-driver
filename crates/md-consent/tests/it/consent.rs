use md_consent::exports::*;
use md_consent::log::*;
use md_consent::minors::*;
use md_consent::monitoring::*;
use md_consent::notices::*;
use md_consent::retention::*;
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

fn t(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

/// Before enrolment the driver gives separate, explicit, recorded consent; withdrawal deletes the template and switches to manual check-in.
#[test]
fn face_02() {
    let mut log = ConsentLog::new();
    assert!(may_enrol_face(&log).is_err());
    log.append(Purpose::FaceCheck, Decision::Given, t(1), 1).unwrap();
    assert!(may_enrol_face(&log).is_ok());
    let w = withdraw_face_check(&mut log, t(2), 2).unwrap();
    assert!(w.delete_template && w.manual_checkin && !w.penalty);
    assert!(may_enrol_face(&log).is_err());
}

/// Each runtime permission request is preceded by the notice, whose version and hash match the stored text, in English and Urdu.
#[test]
fn prv_004() {
    for p in Purpose::ALL {
        let n = Notice::current(p);
        assert!(!n.text(Lang::English).is_empty() && !n.text(Lang::Urdu).is_empty());
        assert_ne!(n.english, n.urdu);
        let shown = NoticeShown::of(&n);
        assert!(shown.matches_stored());
        assert!(request_permission(p, Some(&shown)).is_ok());
        assert!(request_permission(p, None).is_err());
        let stale = NoticeShown { version: shown.version + 1, ..shown };
        assert!(request_permission(p, Some(&stale)).is_err());
        let forged = NoticeShown { hash: [0; 32], ..shown };
        assert!(request_permission(p, Some(&forged)).is_err());
    }
    assert_ne!(Notice::current(Purpose::Location).hash(), Notice::current(Purpose::Motion).hash());
}

/// A consent entry cannot be edited; the chain verifies; both phones hold the log.
#[test]
fn prv_005() {
    let mut log = ConsentLog::new();
    log.append(Purpose::Location, Decision::Given, t(1), 1).unwrap();
    log.append(Purpose::Camera, Decision::Given, t(2), 1).unwrap();
    log.append(Purpose::Location, Decision::Withdrawn, t(3), 2).unwrap();
    assert_eq!(log.verify(), Ok(()));
    let other_phone = log.replicate();
    assert_eq!(other_phone.head(), log.head());
    assert_eq!(other_phone.verify(), Ok(()));
    assert_eq!(log.entries().len(), 3);
    // Granular: withdrawing location leaves camera granted.
    assert_eq!(log.state(Purpose::Camera), ConsentState::Granted);
    assert_eq!(log.state(Purpose::Location), ConsentState::NotGranted);
    // Never assumed: an untouched purpose is not granted.
    assert_eq!(log.state(Purpose::Phone), ConsentState::NotGranted);
}

/// A withdrawal writes a log entry and an employer flag, capture continues until that duty ends, and the next duty start is refused until consent is given again.
#[test]
fn prv_006() {
    let mut log = ConsentLog::new();
    let contract = ContractRecord { clause_version: CLAUSE_VERSION, accepted_at: t(1) };
    assert_eq!(may_start_duty(Some(&contract), &log, t(2)), Err(DutyRefusal::NoConsent));
    log.append(Purpose::Monitoring, Decision::Given, t(1), 1).unwrap();
    assert_eq!(may_start_duty(Some(&contract), &log, t(2)), Ok(()));
    let w = withdraw_monitoring(&mut log, t(3), 2, true).unwrap();
    assert_eq!(w.flag.purpose, Purpose::Monitoring);
    assert!(w.capture_until_duty_end);
    assert_eq!(log.entries().last().unwrap().decision(), Decision::Withdrawn);
    assert_eq!(may_start_duty(Some(&contract), &log, t(4)), Err(DutyRefusal::NoConsent));
    log.append(Purpose::Monitoring, Decision::Given, t(5), 3).unwrap();
    assert_eq!(may_start_duty(Some(&contract), &log, t(6)), Ok(()));
}

fn rec(h: u128, kind: &str, v: &str) -> ExportRecord {
    ExportRecord { household: HouseholdId::from_u128(h), kind: kind.into(), at: t(10), fields: vec![("note".into(), v.into())] }
}

/// A driver export request produces JSON, CSV and a summary without any employer action.
#[test]
fn prv_017() {
    let e = driver_export(&[rec(1, "trip", "a \"b\""), rec(1, "pay", "=SUM(1)")]);
    assert!(e.json.starts_with('[') && e.json.contains("\\\"b\\\""));
    assert!(e.csv.starts_with("household,kind,at,fields\n") && e.csv.contains("'=SUM(1)"));
    assert_eq!(e.summary, "2 records");
}

/// An employer export contains that household's records and no other household's.
#[test]
fn prv_018() {
    let all = [rec(1, "trip", "mine"), rec(2, "trip", "theirs")];
    let e = household_export(HouseholdId::from_u128(1), &all);
    assert!(e.json.contains("mine") && !e.json.contains("theirs"));
    assert!(!e.csv.contains("theirs"));
    assert_eq!(e.summary, "1 records");
}

/// A simulated breach produces notices within 72 hours and a stored breach record.
#[test]
fn prv_019() {
    let mut b = BreachRecord::open(t(0)).unwrap();
    assert_eq!(b.notify_by, t(72 * 3_600_000));
    assert!(!b.notified_in_time());
    assert!(b.overdue(t(72 * 3_600_000 + 1)));
    b.record_notice(t(72 * 3_600_000));
    assert!(b.notified_in_time() && !b.overdue(t(i64::MAX / 2)));
    let mut late = BreachRecord::open(t(0)).unwrap();
    late.record_notice(t(72 * 3_600_000 + 1));
    assert!(!late.notified_in_time());
}

/// The release checklist shows all five items present.
#[test]
fn prv_021() {
    let none = PlayPackage::default();
    assert_eq!(none.missing().len(), 5);
    let mut p = PlayPackage { flag: true, listing: true, disclosure: true, declaration_with_video: true, data_safety: false };
    assert_eq!(p.missing(), vec!["Data safety"]);
    p.data_safety = true;
    assert!(p.is_complete());
}

/// The contract record has the clause with version and acceptance time before duty start, and the clause text states flags and face checks are evidence, never an automatic decision.
#[test]
fn prv_024() {
    assert!(CLAUSE_TEXT.contains("evidence, never an automatic decision"));
    let mut log = ConsentLog::new();
    log.append(Purpose::Monitoring, Decision::Given, t(1), 1).unwrap();
    assert_eq!(may_start_duty(None, &log, t(5)), Err(DutyRefusal::NoContract));
    let old = ContractRecord { clause_version: 0, accepted_at: t(1) };
    assert_eq!(may_start_duty(Some(&old), &log, t(5)), Err(DutyRefusal::OldClause));
    let late = ContractRecord { clause_version: CLAUSE_VERSION, accepted_at: t(9) };
    assert_eq!(may_start_duty(Some(&late), &log, t(5)), Err(DutyRefusal::AcceptedLate));
    let ok = ContractRecord { clause_version: CLAUSE_VERSION, accepted_at: t(2) };
    assert_eq!(may_start_duty(Some(&ok), &log, t(5)), Ok(()));
}

/// A driver with a date of birth under 18 is refused or limited.
#[test]
fn prv_025() {
    let d = |y, m, dd| Date::new(y, m, dd).unwrap();
    let today = d(2026, 12, 7);
    assert_eq!(admit_driver(d(2008, 12, 8), today), Err(DriverAgeError::Under18));
    assert_eq!(admit_driver(d(2008, 12, 7), today), Ok(()));
    assert_eq!(admit_driver(d(1990, 1, 1), today), Ok(()));
    assert_eq!(admit_driver(d(2027, 1, 1), today), Err(DriverAgeError::BornInFuture));
    assert_eq!(admit_driver(d(2008, 2, 29), d(2026, 2, 28)), Err(DriverAgeError::Under18));
    assert_eq!(Date::new(2025, 2, 29), Err(DriverAgeError::BadDate));
}

/// A replayed old "given" after a withdrawal leaves consent withdrawn.
#[test]
fn prv_029() {
    let mut log = ConsentLog::new();
    log.append(Purpose::Location, Decision::Given, t(1), 1).unwrap();
    log.append(Purpose::Location, Decision::Withdrawn, t(2), 2).unwrap();
    assert_eq!(log.append(Purpose::Location, Decision::Given, t(1), 1), Err(ConsentError::Stale { event_no: 1, latest: 2 }));
    assert_eq!(log.append(Purpose::Location, Decision::Given, t(9), 2), Err(ConsentError::Stale { event_no: 2, latest: 2 }));
    assert_eq!(log.state(Purpose::Location), ConsentState::NotGranted);
    assert_eq!(log.entries().len(), 2);
}
