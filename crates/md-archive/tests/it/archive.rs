//! Owner unit: md-archive (clock and hash-checked ids: md-x-archive). R1 ids MOV-036, FUEL-017, PAY-025, RWD-18, PRV-027, on the in-memory storage host.

use md_archive::objects::{
    Ack, Archive, ArchiveError, BackendError, KeyProvider, MemoryBackend, ObjectBackend, ObjectId, ObjectKind, StaticKeys, StoredObject,
};
use md_archive::retention::{deadline, phone_may_drop, sweep, PHONE_DAYS};
use md_core::testkit::FakeClock;
use md_types::ids::HouseholdId;
use md_types::time::{Minutes, Timestamp};

const DAY: i64 = 86_400_000;
const T0: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

fn at(days: i64) -> Timestamp {
    Timestamp::from_unix_millis(T0.unix_millis() + days * DAY)
}

fn home(n: u128) -> HouseholdId {
    HouseholdId::from_u128(n)
}

fn oid(n: u8) -> ObjectId {
    ObjectId([n; 32])
}

fn keys() -> StaticKeys {
    StaticKeys([(1, [7u8; 32]), (2, [9u8; 32])].into_iter().collect())
}

fn archive() -> Archive<MemoryBackend, StaticKeys, FakeClock> {
    Archive::new(MemoryBackend::default(), keys(), FakeClock::new(T0))
}

/// The name `bytes` must carry.
fn id_of(bytes: &[u8]) -> ObjectId {
    ObjectId::of(bytes)
}

/// Moves the archive's clock to `t` (forward only).
fn set_clock<B: ObjectBackend, K: KeyProvider>(a: &Archive<B, K, FakeClock>, t: Timestamp) {
    let now = md_core::ports::Clock::now(a.clock()).unwrap();
    a.clock().advance_millis(t.unix_millis() - now.unix_millis());
}

/// A storage host that acknowledges a write and keeps nothing.
struct Lossy;

impl ObjectBackend for Lossy {
    async fn put(&self, _: HouseholdId, _: ObjectId, _: StoredObject) -> Result<(), BackendError> {
        Ok(())
    }
    async fn get(&self, _: HouseholdId, _: ObjectId) -> Result<Option<StoredObject>, BackendError> {
        Ok(None)
    }
    async fn expired(&self, _: Timestamp) -> Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError> {
        Ok(Vec::new())
    }
    async fn delete(&self, _: HouseholdId, _: ObjectId) -> Result<(), BackendError> {
        Ok(())
    }
}

/// Contract of an `ObjectBackend`: what is put comes back, and an unknown name is absent.
async fn contract_object_backend<B: ObjectBackend>(b: &B) {
    let o = StoredObject { kind: ObjectKind::Document, created: T0, delete_after: None, sealed: vec![1, 2, 3] };
    assert_eq!(b.get(home(1), oid(1)).await, Ok(None));
    assert_eq!(b.put(home(1), oid(1), o.clone()).await, Ok(()));
    assert_eq!(b.get(home(1), oid(1)).await, Ok(Some(o)));
    assert_eq!(b.get(home(2), oid(1)).await, Ok(None));
}

#[tokio::test]
async fn memory_backend_meets_the_backend_contract() {
    contract_object_backend(&MemoryBackend::default()).await;
}

/// MOV-036: A 91-day-old trail day leaves the phone only after the archive acknowledges its hash, and an employer fetch returns it from the archive byte-identical.
#[tokio::test]
async fn mov_036() {
    let a = archive();
    let day = b"compact trail day".to_vec();
    let (id, created) = (id_of(&day), T0);
    let now = at(91);
    assert!(!phone_may_drop(created, now, id, None), "no acknowledgement yet");

    let ack = a.put(home(1), id, ObjectKind::TrailDay, None, &day).await.unwrap();
    assert!(phone_may_drop(created, now, id, Some(&ack)));
    assert!(!phone_may_drop(created, now, id_of(b"other"), Some(&ack)), "an acknowledgement of another hash does not count");
    assert_eq!(a.get(home(1), id).await.unwrap(), Some(day));

    // A host that loses the write gives no acknowledgement, so the phone keeps the day.
    let lossy = Archive::new(Lossy, keys(), FakeClock::new(T0));
    let r = lossy.put(home(1), id_of(b"x"), ObjectKind::TrailDay, None, b"x").await;
    assert_eq!(r, Err(ArchiveError::Unconfirmed));
}

/// FUEL-017: No job deletes a fuel record, trace or photo; a phone drops a photo only after the archive confirms its hash.
#[tokio::test]
async fn fuel_017() {
    let a = archive();
    let kinds = [ObjectKind::FuelRecord, ObjectKind::FuelTrace, ObjectKind::FuelPhoto];
    let mut acks: Vec<Ack> = Vec::new();
    for (i, k) in kinds.into_iter().enumerate() {
        let id = id_of(&[i as u8; 64]);
        acks.push(a.put(home(1), id, k, None, &[i as u8; 64]).await.unwrap());
        assert_eq!(a.put(home(1), id, k, Some(at(1)), &[i as u8; 64]).await, Err(ArchiveError::DeadlineNotAllowed));
    }
    set_clock(&a, at(10_000));
    assert!(sweep(&a).await.unwrap().is_empty(), "the deletion job finds nothing to delete");
    for (i, ack) in acks.iter().enumerate() {
        assert_eq!(a.get(home(1), ack.id).await.unwrap(), Some(vec![i as u8; 64]));
    }
    let photo = &acks[2];
    assert!(!phone_may_drop(T0, at(91), photo.id, None));
    assert!(phone_may_drop(T0, at(91), photo.id, Some(photo)));
}

/// PAY-025: Every closed period is in the archive and fetchable, and no job deletes archive records.
#[tokio::test]
async fn pay_025() {
    let a = archive();
    for period in 0..3u8 {
        set_clock(&a, at(30 * i64::from(period)));
        a.put(home(1), id_of(&[period; 32]), ObjectKind::PayRecord, None, &[period; 32]).await.unwrap();
    }
    let pay = |period: u8| id_of(&[period; 32]);
    // Even an object whose stored deadline was corrupted survives the job.
    let b = a.backend();
    let mut o = b.get(home(1), pay(0)).await.unwrap().unwrap();
    o.delete_after = Some(at(1));
    b.put(home(1), pay(0), o).await.unwrap();
    set_clock(&a, at(10_000));
    assert!(sweep(&a).await.unwrap().is_empty());
    for period in 0..3u8 {
        assert!(b.get(home(1), pay(period)).await.unwrap().is_some());
    }
}

/// RWD-18: At 90 days a reward record leaves the phone only after the server confirms it.
#[tokio::test]
async fn rwd_18() {
    let a = archive();
    let id = id_of(b"reward");
    let ack = a.put(home(1), id, ObjectKind::RewardRecord, None, b"reward").await.unwrap();
    assert!(!phone_may_drop(T0, at(i64::from(PHONE_DAYS) - 1), id, Some(&ack)), "not before 90 days");
    assert!(!phone_may_drop(T0, at(i64::from(PHONE_DAYS)), id, None), "not without confirmation");
    assert!(phone_may_drop(T0, at(i64::from(PHONE_DAYS)), id, Some(&ack)));
}

/// PRV-027: Each record type that leaves a phone is fetchable from the archive by the household's roles and by no other household.
#[tokio::test]
async fn prv_027() {
    let a = archive();
    let all = [
        ObjectKind::TrailDay,
        ObjectKind::FuelRecord,
        ObjectKind::FuelTrace,
        ObjectKind::FuelPhoto,
        ObjectKind::PayRecord,
        ObjectKind::RewardRecord,
        ObjectKind::Selfie,
        ObjectKind::Document,
        ObjectKind::FaceCheckPhoto,
    ];
    for (i, k) in all.into_iter().enumerate() {
        let secret = format!("household one {i}").into_bytes();
        let id = id_of(&secret);
        let dl = deadline(k, T0).unwrap();
        a.put(home(1), id, k, dl, &secret).await.unwrap();
        assert_eq!(a.get(home(1), id).await.unwrap(), Some(secret.clone()));
        assert_eq!(a.get(home(2), id).await.unwrap(), None, "another household sees nothing");
        // Encrypted at rest.
        let stored = a.backend().get(home(1), id).await.unwrap().unwrap();
        assert!(!stored.sealed.windows(secret.len()).any(|w| w == secret.as_slice()));
        // A copy moved into the other household's space does not open, even under its own key.
        a.backend().put(home(2), id, stored).await.unwrap();
        assert_eq!(a.get(home(2), id).await, Err(ArchiveError::Crypto(md_archive::encryption::CryptoError::Open)));
    }
    assert_eq!(a.get(home(3), id_of(b"household one 0")).await, Err(ArchiveError::NoKey), "a household without a key gets nothing");
    assert!(keys().key(home(3)).is_none());
}

#[tokio::test]
async fn same_bytes_twice_acknowledge_and_other_bytes_conflict() {
    let a = archive();
    let id = id_of(b"nic");
    let first = a.put(home(1), id, ObjectKind::Document, None, b"nic").await.unwrap();
    assert_eq!(a.put(home(1), id, ObjectKind::Document, None, b"nic").await, Ok(first));
    // Other bytes under the same name can only come from a corrupted store (the name is the hash): the stored object wins.
    let other = id_of(b"other");
    a.backend().put(home(1), other, a.backend().get(home(1), id).await.unwrap().unwrap()).await.unwrap();
    assert_eq!(a.put(home(1), other, ObjectKind::Document, None, b"other").await, Err(ArchiveError::Conflict));
}

/// RL-17 / UR-4: the face-check photo is the one deletion, 30 days after its flag closes, and each deletion is logged.
#[tokio::test]
async fn face_check_photo_is_deleted_at_its_deadline_and_logged() {
    let a = archive();
    let closed = at(5);
    let dl = deadline(ObjectKind::FaceCheckPhoto, closed).unwrap();
    assert_eq!(dl, Some(closed.checked_add(Minutes::new(30 * 24 * 60)).unwrap()));
    let id = id_of(b"face");
    a.put(home(1), id, ObjectKind::FaceCheckPhoto, dl, b"face").await.unwrap();
    set_clock(&a, at(34));
    assert!(sweep(&a).await.unwrap().is_empty());
    set_clock(&a, at(35));
    let log = sweep(&a).await.unwrap();
    assert_eq!((log.len(), log[0].id, log[0].kind), (1, id, ObjectKind::FaceCheckPhoto));
    assert_eq!(a.get(home(1), id).await.unwrap(), None);
}
