//! R1 tests of md-relay: MOV-035, FIND-003.

use md_relay::channel::{Fix, Relay, RelayError};
use md_relay::duty::{Caller, FIND_SESSION_MS, FindError};
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

const CAR: HouseholdId = HouseholdId::from_u128(1);

fn t(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

fn fix(n: i32, at: i64) -> Fix {
    Fix { lat_microdeg: n, lon_microdeg: n, accuracy_m: 5, at: t(at) }
}

/// The relay forwards a position only while duty is on or a find session is open; none after duty stops or the session ends.
#[test]
fn mov_035() {
    let relay = Relay::new();
    assert_eq!(relay.publish(CAR, fix(1, 0), t(0)), Err(RelayError::Closed));
    let mut rx = relay.subscribe(CAR, t(0));
    assert_eq!(*rx.borrow(), None);

    relay.start_duty(CAR);
    relay.publish(CAR, fix(2, 10), t(10)).unwrap();
    relay.publish(CAR, fix(3, 20), t(20)).unwrap();
    // latest value wins: one value, no history
    assert!(rx.has_changed().unwrap());
    assert_eq!(*rx.borrow_and_update(), Some(fix(3, 20)));
    assert!(!rx.has_changed().unwrap());

    relay.stop_duty(CAR, t(30));
    assert_eq!(relay.latest(CAR, t(30)), None);
    assert_eq!(*rx.borrow_and_update(), None);
    assert_eq!(relay.publish(CAR, fix(4, 40), t(40)), Err(RelayError::Closed));
    assert_eq!(relay.latest(CAR, t(40)), None);
}

/// A session started off duty yields fixes only while open and none after close or 15 minutes; the driver's own app cannot start one.
#[test]
fn find_003() {
    let relay = Relay::new();
    assert_eq!(relay.start_find(CAR, Caller::Driver, t(0)), Err(FindError::NotEmployer));
    assert_eq!(relay.publish(CAR, fix(1, 0), t(0)), Err(RelayError::Closed));

    relay.start_find(CAR, Caller::Employer, t(1_000)).unwrap();
    relay.publish(CAR, fix(2, 1_001), t(1_001)).unwrap();
    assert_eq!(relay.latest(CAR, t(2_000)), Some(fix(2, 1_001)));

    // closed by the employer
    relay.close_find(CAR, t(3_000));
    assert_eq!(relay.latest(CAR, t(3_000)), None);
    assert_eq!(relay.publish(CAR, fix(3, 3_001), t(3_001)), Err(RelayError::Closed));

    // 15 minutes: last open instant, then closed; expire clears the held fix
    relay.start_find(CAR, Caller::Employer, t(0)).unwrap();
    relay.publish(CAR, fix(4, 1), t(FIND_SESSION_MS - 1)).unwrap();
    let rx = relay.subscribe(CAR, t(FIND_SESSION_MS - 1));
    assert_eq!(*rx.borrow(), Some(fix(4, 1)));
    relay.expire(t(FIND_SESSION_MS));
    assert_eq!(*rx.borrow(), None);
    assert_eq!(relay.publish(CAR, fix(5, 2), t(FIND_SESSION_MS)), Err(RelayError::Closed));

    // duty keeps the channel open past an expired find session
    relay.start_duty(CAR);
    relay.publish(CAR, fix(6, 3), t(FIND_SESSION_MS + 1)).unwrap();
    relay.expire(t(FIND_SESSION_MS + 2));
    assert_eq!(relay.latest(CAR, t(FIND_SESSION_MS + 2)), Some(fix(6, 3)));
}
