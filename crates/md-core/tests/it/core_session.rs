//! Owner unit: md-core-session. Invariant tests session_inv_001..006 (MODULE-MAP section 5).

use std::cell::Cell;

use md_core::effects::Effect;
use md_core::ports::{Clock, ClockError};
use md_core::session::{Core, SessionError};
use md_core::store::HouseholdStore;
use md_core::transaction::Transaction;
use md_records::cbor::{Reader, Writer};
use md_records::chain::{GENESIS, Hash};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::testkit::FakeStore;
use md_sync::cursor::{Cursor, Page, PulledItem};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

struct Note(u64);
record_kind!(Note, owner: TagOwner::Records, offset: 0, version: 1, requires_place: false,
    encode: |n: &Note, w: &mut Writer| w.array(1)?.u64(n.0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(1)?; Ok(Note(r.u64()?)) });

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const D1: DeviceId = DeviceId::from_u128(0xD1);

fn key() -> SigningKey {
    SigningKey::from_slice(&[7u8; 32]).unwrap()
}

thread_local! {
    /// How often the core asked this test's clock for the time (each test runs on its own thread).
    static CALLS: Cell<u32> = const { Cell::new(0) };
}

struct CountingClock {
    fail: bool,
}

impl Clock for CountingClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        CALLS.set(CALLS.get() + 1);
        if self.fail { Err(ClockError::Unavailable) } else { Ok(Timestamp::from_unix_millis(1_700_000_000_000)) }
    }
}

/// A store whose every call fails.
struct DownStore;

impl Store for DownStore {
    fn append(&self, _: RecordId, _: &[u8]) -> Result<Appended, StoreError> {
        Err(StoreError::Unavailable)
    }
    fn get(&self, _: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Err(StoreError::Unavailable)
    }
    fn last_seq(&self, _: DeviceId) -> Result<Option<Seq>, StoreError> {
        Err(StoreError::Unavailable)
    }
}

fn record(seq: u64, prev: Hash, x: u64, signed: bool) -> Envelope {
    let times = TimeFields {
        elapsed_realtime_ms: 1_000 * seq,
        boot_id: 0xB007,
        wall: Timestamp::from_unix_millis(1_700_000_000_000),
        gnss: None,
        last_anchor: None,
    };
    let mut e = Envelope::new(
        RecordId::new(D1, Seq::new(seq)),
        seq,
        prev,
        HOUSE,
        AuthorId(0xA1),
        KeyId(1),
        1,
        times,
        None,
        None,
        &Note(x),
    )
    .unwrap();
    if signed {
        let sig: Signature = key().sign(&e.signing_bytes().unwrap());
        e.signature = sig.to_bytes().to_vec();
    }
    e
}

/// `n` chained signed records of D1, encoded.
fn chain(n: u64) -> Vec<Vec<u8>> {
    let (mut prev, mut out) = (GENESIS, Vec::new());
    for seq in 1..=n {
        let e = record(seq, prev, seq, true);
        prev = e.hash().unwrap();
        out.push(e.encode().unwrap());
    }
    out
}

fn core_with<S: Store>(store: S, fail_clock: bool) -> Core<CountingClock, S> {
    let mut hs = HouseholdStore::new(store, HOUSE);
    hs.register_device(D1, *key().verifying_key());
    Core::new(CountingClock { fail: fail_clock }, hs)
}

fn stored(core: &Core<CountingClock, FakeStore>, seq: u64) -> Option<Vec<u8>> {
    core.store().store().get(RecordId::new(D1, Seq::new(seq))).unwrap()
}

/// `Core`, `Session` and `Store` objects can be driven to completion on one thread with fake ports and no async runtime
#[test]
fn session_inv_001() {
    let recs = chain(3);
    let mut core = core_with(FakeStore::default(), false);
    let mut s = core.session();
    for r in &recs[..2] {
        assert_eq!(s.apply(r), Ok(Appended::New));
    }
    let effects = s.finish();
    assert_eq!(effects.len(), 2);
    // a pulled page (the real signature and chain check runs inside md-sync's closure)
    let page = Page { items: vec![PulledItem { id: RecordId::new(D1, Seq::new(3)), bytes: recs[2].clone() }], next: 1 };
    let mut s = core.session();
    assert_eq!(s.pull(Cursor::new(0), page).map(Cursor::get), Ok(1));
    assert!(s.finish().is_empty());
    assert_eq!(core.store().store().last_seq(D1), Ok(Some(Seq::new(3))));
    assert_eq!(core.corrections().len(), 3);
}

/// A transaction applies all its records or none: a failing step leaves the `Store` fake unchanged
#[test]
fn session_inv_002() {
    let good = chain(2);
    let bad = record(3, GENESIS, 3, true).encode().unwrap(); // wrong chain link
    let unsigned = record(3, record(2, GENESIS, 2, true).hash().unwrap(), 3, false).encode().unwrap();
    let core = core_with(FakeStore::default(), false);
    for third in [bad, unsigned] {
        let mut tx = Transaction::new();
        good.iter().chain([&third]).for_each(|b| tx.push(b.clone()));
        let err = tx.commit(core.store()).unwrap_err();
        assert!(matches!(err, SessionError::Rejected { index: 2, .. }), "{err:?}");
        assert_eq!(core.store().store().last_seq(D1), Ok(None));
    }
    // the same records without the bad step all land
    let mut tx = Transaction::new();
    good.iter().for_each(|b| tx.push(b.clone()));
    assert_eq!(tx.commit(core.store()).unwrap().len(), 2);
    assert_eq!(core.store().store().last_seq(D1), Ok(Some(Seq::new(2))));
    // a pulled page with one bad item writes nothing and the cursor does not move
    let mut core = core_with(FakeStore::default(), false);
    let items = [(1, good[0].clone()), (2, record(2, GENESIS, 2, true).encode().unwrap())]
        .map(|(seq, bytes)| PulledItem { id: RecordId::new(D1, Seq::new(seq)), bytes });
    let err = core.session().pull(Cursor::new(0), Page { items: items.to_vec(), next: 2 }).unwrap_err();
    assert!(matches!(err, SessionError::Pull(_)), "{err:?}");
    assert_eq!(core.store().store().last_seq(D1), Ok(None));
}

/// Effects are returned to the shell as values; the core performs none itself
#[test]
fn session_inv_003() {
    let recs = chain(1);
    let mut core = core_with(FakeStore::default(), false);
    let mut s = core.session();
    s.apply(&recs[0]).unwrap();
    let effects = s.finish();
    let queued_at = Timestamp::from_unix_millis(1_700_000_000_000);
    assert_eq!(effects, vec![Effect::Upload { id: RecordId::new(D1, Seq::FIRST), bytes: recs[0].clone(), queued_at }]);
}

/// Applying the same `(device_id, seq)` twice through a `Session` changes nothing the second time
#[test]
fn session_inv_004() {
    let recs = chain(1);
    let mut core = core_with(FakeStore::default(), false);
    let mut s = core.session();
    assert_eq!(s.apply(&recs[0]), Ok(Appended::New));
    assert_eq!(s.apply(&recs[0]), Ok(Appended::Duplicate));
    assert_eq!(s.finish().len(), 1);
    assert_eq!(core.corrections().len(), 1);
    assert_eq!(stored(&core, 1), Some(recs[0].clone()));
    // same id, other bytes: refused, the first stays
    let other = record(1, GENESIS, 99, true).encode().unwrap();
    let err = core.session().apply(&other).unwrap_err();
    assert!(matches!(err, SessionError::Rejected { index: 0, .. }), "{err:?}");
    assert_eq!(stored(&core, 1), Some(recs[0].clone()));
}

/// Replaying records produces no effects and no port calls
#[test]
fn session_inv_005() {
    let recs = chain(3);
    let mut core = core_with(FakeStore::default(), false);
    let mut s = core.session();
    assert_eq!(s.replay(&recs), Ok(3));
    assert_eq!(s.replay(&recs), Ok(0));
    assert!(s.finish().is_empty());
    assert_eq!(CALLS.get(), 0);
    assert_eq!(core.store().store().last_seq(D1), Ok(None));
}

/// A port that returns an error yields an `Err` of the operation's own error type, never a panic
#[test]
fn session_inv_006() {
    let recs = chain(1);
    let mut core = core_with(FakeStore::default(), true);
    assert_eq!(core.session().apply(&recs[0]), Err(SessionError::Clock(ClockError::Unavailable)));
    assert_eq!(core.store().store().last_seq(D1), Ok(None));
    let mut core = core_with(DownStore, false);
    let err = core.session().apply(&recs[0]).unwrap_err();
    assert!(matches!(err, SessionError::Rejected { index: 0, .. }), "{err:?}");
    let page = Page { items: vec![PulledItem { id: RecordId::new(D1, Seq::new(1)), bytes: recs[0].clone() }], next: 1 };
    assert!(matches!(core.session().pull(Cursor::new(0), page), Err(SessionError::Pull(_))));
}
