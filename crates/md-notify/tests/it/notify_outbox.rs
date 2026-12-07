use md_notify::message::{Bundle, Duty, MessageError, Notice};
use md_notify::outbox::{meets_urgent_target, p95_millis, urgent_delay_millis, Outbox, URGENT_TARGET_MILLIS};
use md_types::ids::{DeviceId, Seq};
use md_types::time::Timestamp;

fn at(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

/// A notification fires at shift start; no arrival prompt fires with duty off.
#[test]
fn mov_041() {
    let driver = DeviceId::from_u128(1);
    let mut outbox = Outbox::default();
    outbox.enqueue(driver, Notice::shift_start(), at(0)).unwrap();
    assert_eq!(outbox.since(driver, None)[0].notice.render().title, "Shift start");
    assert_eq!(Notice::arrival_prompt(Duty::Off), None);
    assert_eq!(Notice::arrival_prompt(Duty::On), Some(Notice::ArrivalPrompt));
}

/// After confirmation the driver receives the bundle; no reply or explanation field exists.
#[test]
fn fuel_014() {
    let bundle = Bundle::new("odometer 100 -> 180 km", "Fuel use was above the band.", "ایندھن کا استعمال حد سے زیادہ تھا۔").unwrap();
    let driver = DeviceId::from_u128(1);
    let mut outbox = Outbox::default();
    outbox.enqueue(driver, Notice::deduction_confirmed(bundle.clone()), at(5)).unwrap();
    let row = &outbox.since(driver, None)[0];
    assert_eq!(row.notice, Notice::DeductionConfirmed(bundle.clone()));
    let body = row.notice.render().body;
    assert!(body.contains(bundle.evidence()) && body.contains(bundle.explanation_en()) && body.contains(bundle.explanation_ur()));
    assert_eq!(Bundle::new("e", "", "ur"), Err(MessageError::MissingExplanation("English")));
    assert_eq!(Bundle::new("e", "en", " "), Err(MessageError::MissingExplanation("Urdu")));
}

/// The delay from the triggering record's arrival to the push is computed for every urgent item, with the 95th percentile against 2 minutes (logic on fixtures; the field measurement is an evidence row).
#[test]
fn watch_006() {
    assert_eq!(urgent_delay_millis(at(1_000), at(61_000)), Some(60_000));
    assert_eq!(urgent_delay_millis(at(2_000), at(1_000)), None);
    let ok: Vec<u64> = (1..=20).map(|i| i * 5_000).collect(); // p95 = 95 s
    assert_eq!(p95_millis(&ok), Some(95_000));
    assert!(meets_urgent_target(&ok));
    let mut slow = vec![10_000_u64; 18];
    slow.extend([URGENT_TARGET_MILLIS + 1; 2]); // 2 of 20 over target: p95 over target
    assert!(!meets_urgent_target(&slow));
    assert!(!meets_urgent_target(&[]));
}

/// Outbox rows get sequence 1, 2, 3 per recipient; "since acked" returns only later rows, so a lost push costs latency, never a notice.
#[test]
fn outbox_sequence_and_cursor() {
    let (a, b) = (DeviceId::from_u128(1), DeviceId::from_u128(2));
    let mut o = Outbox::default();
    for i in 0..3 {
        assert_eq!(o.enqueue(a, Notice::urgent(at(i)), at(i)).unwrap().get(), (i + 1) as u64);
    }
    assert_eq!(o.enqueue(b, Notice::shift_start(), at(9)).unwrap(), Seq::FIRST);
    assert_eq!(o.since(a, None).len(), 3);
    assert_eq!(o.since(a, Some(Seq::new(2))).len(), 1);
    assert!(o.since(a, Some(Seq::new(3))).is_empty());
    assert!(o.since(DeviceId::from_u128(7), None).is_empty());
}
