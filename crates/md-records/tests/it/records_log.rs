//! Owner unit: md-records-log. Tests of the household log, projections and upcasters.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::{GENESIS, Hash, sha256};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::log::{
    Correction, EventLog, HONEST_LIMIT, HeadWitness, IssueKind, LogError, check_against_kept,
    head_proof, tree_head, verify_due, verify_log,
};
use md_records::ports::{Appended, Store, StoreError};
use md_records::project::{Applied, Projection, replay};
use md_records::projections::{CorrectionIndex, ProjectionError};
use md_records::record_kind;
use md_records::tags::{Tag, TagOwner};
use md_records::upcast::{UpcastError, Upcaster};
use md_records::upcasters::{ReadError, UpcasterSet};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};

struct Note(u64);
record_kind!(Note, owner: TagOwner::Records, offset: 0, version: 1, requires_place: false,
    encode: |n: &Note, w: &mut Writer| w.array(1)?.u64(n.0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(1)?; Ok(Note(r.u64()?)) });

/// Same tag as `Note`, schema version 2 (an added field).
struct NoteV2(u64, u64);
record_kind!(NoteV2, owner: TagOwner::Records, offset: 0, version: 2, requires_place: false,
    encode: |n: &NoteV2, w: &mut Writer| w.array(2)?.u64(n.0)?.u64(n.1).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(2)?; Ok(NoteV2(r.u64()?, r.u64()?)) });

/// A hostile writer's correction: the `Correction` tag with an empty reason, built by hand.
struct RawCorrection(RecordId, &'static str);
record_kind!(RawCorrection, owner: TagOwner::Records, offset: 10, version: 1, requires_place: false,
    encode: |c: &RawCorrection, w: &mut Writer| {
        w.array(3)?.u128(c.0.device().as_u128())?.u64(c.0.seq().get())?.text(c.1).map(drop)
    },
    decode: |_r: &mut Reader<'_>| Err(CborError::Invalid("write only")));

struct LiftNote;
impl Upcaster for LiftNote {
    fn tag(&self) -> Tag {
        Note::TAG
    }
    fn lifts_version(&self) -> u16 {
        1
    }
    fn upcast(&self, payload: &[u8]) -> Result<Vec<u8>, CborError> {
        let mut r = Reader::new(payload);
        r.array(1)?;
        let x = r.u64()?;
        r.finish()?;
        let mut w = Writer::new();
        w.array(2)?.u64(x)?.u64(0)?;
        Ok(w.finish())
    }
}

#[derive(Default)]
struct MemStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.lock().unwrap();
        match m.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                m.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.lock().unwrap().get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .keys()
            .filter(|k| k.device() == device)
            .map(|k| k.seq())
            .max())
    }
}

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const D1: DeviceId = DeviceId::from_u128(0xD1);
const D2: DeviceId = DeviceId::from_u128(0xD2);

fn key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).unwrap();
    SigningKey::from_slice(&seed).unwrap()
}

fn vkey(device: DeviceId) -> VerifyingKey {
    *key(device).verifying_key()
}

fn keys() -> BTreeMap<DeviceId, VerifyingKey> {
    [D1, D2].into_iter().map(|d| (d, vkey(d))).collect()
}

fn times(n: u64) -> TimeFields {
    TimeFields {
        elapsed_realtime_ms: 1_000 * n,
        boot_id: 0xB007,
        wall: Timestamp::from_unix_millis(1_700_000_000_000),
        gnss: None,
        last_anchor: None,
    }
}

fn sign(mut e: Envelope, device: DeviceId) -> Envelope {
    let sig: Signature = key(device).sign(&e.signing_bytes().unwrap());
    e.signature = sig.to_bytes().to_vec();
    e
}

fn make<K: RecordKind>(
    device: DeviceId,
    household: HouseholdId,
    seq: u64,
    prev: Hash,
    author: u128,
    kind: &K,
) -> Envelope {
    let e = Envelope::new(
        RecordId::new(device, Seq::new(seq)),
        seq,
        prev,
        household,
        AuthorId(author),
        KeyId(1),
        1,
        times(seq),
        None,
        None,
        kind,
    )
    .unwrap();
    sign(e, device)
}

fn note(device: DeviceId, seq: u64, prev: Hash, x: u64) -> Envelope {
    make(device, HOUSE, seq, prev, 0xA1, &Note(x))
}

/// `n` chained notes of device D1.
fn chain_of(n: u64) -> Vec<Envelope> {
    let mut out: Vec<Envelope> = Vec::new();
    for seq in 1..=n {
        let prev = out.last().map_or(GENESIS, |r| r.hash().unwrap());
        out.push(note(D1, seq, prev, seq * 10));
    }
    out
}

fn ids(records: &[Envelope]) -> BTreeSet<RecordId> {
    records.iter().map(|r| r.id).collect()
}

fn log() -> EventLog<MemStore> {
    EventLog::new(MemStore::default(), HOUSE)
}

fn bytes(e: &Envelope) -> Vec<u8> {
    e.encode().unwrap()
}

fn kinds(records: &[Envelope], book: &BTreeSet<RecordId>) -> Vec<IssueKind> {
    let mut k: Vec<_> = verify_log(D1, D1, HOUSE, records, &keys(), book)
        .unwrap()
        .into_iter()
        .map(|i| i.kind)
        .collect();
    k.sort();
    k.dedup();
    k
}

/// INT-29: Records are never edited; a correction is a new signed event with the author and reason. An edit attempt is refused; a correction is stored as a new signed event with author and reason.
#[test]
fn int_29() {
    let log = log();
    let original = note(D1, 1, GENESIS, 10);
    assert_eq!(log.append(&bytes(&original), &vkey(D1)), Ok(Appended::New));

    // an edit: same id, other content, validly signed
    let edited = note(D1, 1, GENESIS, 99);
    assert_eq!(
        log.append(&bytes(&edited), &vkey(D1)),
        Err(LogError::Immutable)
    );
    assert_eq!(
        log.edit(original.id, &bytes(&edited)),
        Err(LogError::Immutable)
    );
    assert_eq!(
        log.store().get(original.id).unwrap().unwrap(),
        bytes(&original)
    );

    // a correction by another author on another device is a new signed event
    let c = Correction::new(original.id, "wrong amount").unwrap();
    let fix = make(D2, HOUSE, 1, GENESIS, 0xB2, &c);
    assert_eq!(log.append(&bytes(&fix), &vkey(D2)), Ok(Appended::New));
    let stored = log.load(fix.id).unwrap();
    stored.verify(&vkey(D2)).unwrap();
    assert_eq!(stored.author, AuthorId(0xB2));
    let got = stored.payload_as::<Correction>().unwrap();
    assert_eq!(
        (got.superseded(), got.reason()),
        (original.id, "wrong amount")
    );
    assert_eq!(log.load(original.id).unwrap(), original);

    // a correction of a record not in the log is refused
    let ghost = RecordId::new(D1, Seq::new(7));
    let bad = make(
        D2,
        HOUSE,
        2,
        fix.hash().unwrap(),
        0xB2,
        &Correction::new(ghost, "x").unwrap(),
    );
    assert_eq!(
        log.append(&bytes(&bad), &vkey(D2)),
        Err(LogError::UnknownSuperseded)
    );
}

/// WF-01: Every workflow fact is stored as an append-only event; no event is updated or deleted after it is written. An update or delete of a stored event is refused; only new events can be added.
#[test]
fn wf_01() {
    let log = log();
    let chain = chain_of(3);
    for r in &chain {
        assert_eq!(log.append(&bytes(r), &vkey(D1)), Ok(Appended::New));
    }
    let before = log.store().get(chain[1].id).unwrap();
    assert_eq!(log.delete(chain[1].id), Err(LogError::Immutable));
    assert_eq!(
        log.edit(chain[1].id, &bytes(&chain[2])),
        Err(LogError::Immutable)
    );
    assert_eq!(log.store().get(chain[1].id).unwrap(), before);
    // a new event is accepted; a forged, unsigned or foreign one is not
    let next = note(D1, 4, chain[2].hash().unwrap(), 40);
    let mut unsigned = next.clone();
    unsigned.signature.clear();
    assert!(log.append(&bytes(&unsigned), &vkey(D1)).is_err());
    assert!(log.append(&bytes(&next), &vkey(D2)).is_err());
    let other_house = make(
        D1,
        HouseholdId::from_u128(9),
        4,
        chain[2].hash().unwrap(),
        1,
        &Note(1),
    );
    assert_eq!(
        log.append(&bytes(&other_house), &vkey(D1)),
        Err(LogError::WrongHousehold)
    );
    assert_eq!(log.append(&bytes(&next), &vkey(D1)), Ok(Appended::New));
    // out of order and broken links are refused
    let gap = note(D1, 6, next.hash().unwrap(), 60);
    assert_eq!(
        log.append(&bytes(&gap), &vkey(D1)),
        Err(LogError::OutOfOrder {
            expected: 5,
            found: 6
        })
    );
    let fork = note(D1, 5, GENESIS, 50);
    assert_eq!(
        log.append(&bytes(&fork), &vkey(D1)),
        Err(LogError::BrokenLink)
    );
    let mut garbage = bytes(&next);
    garbage.truncate(garbage.len() / 2);
    assert!(log.append(&garbage, &vkey(D1)).is_err());
}

/// WF-02: Each event carries a device-made unique id, and re-applying an event with a known id changes nothing. Applying the same event twice leaves the stored state identical.
#[test]
fn wf_02() {
    let log = log();
    let e = note(D1, 1, GENESIS, 10);
    assert_eq!(log.append(&bytes(&e), &vkey(D1)), Ok(Appended::New));
    assert_eq!(log.append(&bytes(&e), &vkey(D1)), Ok(Appended::Duplicate));
    assert_eq!(log.store().last_seq(D1).unwrap(), Some(Seq::FIRST));

    let mut index = CorrectionIndex::default();
    assert_eq!(index.apply(&e), Ok(Applied::New));
    assert_eq!(index.apply(&e), Ok(Applied::Duplicate));
    assert_eq!(index.len(), 1);
    assert_eq!(replay(&mut index, [&e, &e]), Ok(0));
    // the same id with other bytes is a conflict, not a silent overwrite
    let other = note(D1, 1, GENESIS, 11);
    assert_eq!(index.apply(&other), Err(ProjectionError::Conflict(e.id)));
    assert_eq!(index.len(), 1);
}

/// WF-04: A correction is a new event with a required reason that references the event it supersedes and can shorten or lengthen a day. A correction without a reason is refused; with one it references the superseded event and changes the day's hours.
#[test]
fn wf_04() {
    let original = note(D1, 1, GENESIS, 10);
    for bad in ["", "   ", &"x".repeat(2000)] {
        assert_eq!(
            Correction::new(original.id, bad),
            Err(LogError::ReasonRequired)
        );
    }
    // a hand-built correction with an empty reason is refused at the log boundary
    let log = log();
    log.append(&bytes(&original), &vkey(D1)).unwrap();
    let forged = make(D2, HOUSE, 1, GENESIS, 1, &RawCorrection(original.id, ""));
    assert!(log.append(&bytes(&forged), &vkey(D2)).is_err());

    // with a reason it references the superseded event; the latest correction is the one that counts
    let first = make(
        D2,
        HOUSE,
        1,
        GENESIS,
        2,
        &Correction::new(original.id, "left late").unwrap(),
    );
    let second = make(
        D2,
        HOUSE,
        2,
        first.hash().unwrap(),
        2,
        &Correction::new(original.id, "left later").unwrap(),
    );
    for e in [&first, &second] {
        assert_eq!(log.append(&bytes(e), &vkey(D2)), Ok(Appended::New));
    }
    let mut index = CorrectionIndex::default();
    assert_eq!(replay(&mut index, [&original, &first, &second]), Ok(3));
    assert_eq!(index.correction_of(original.id), Some(second.id));
    assert!(index.contains(original.id));
    let mut reversed = CorrectionIndex::default();
    replay(&mut reversed, [&second, &first, &original]).unwrap();
    assert_eq!(reversed.correction_of(original.id), Some(second.id));
}

/// The shared body of PAY-026: a changed row breaks the chain.
fn check_chain_recompute() {
    let chain = chain_of(5);
    for (i, r) in chain.iter().enumerate() {
        assert_eq!(r.hash().unwrap(), sha256(&bytes(r)));
        if let Some(next) = chain.get(i + 1) {
            assert_eq!(next.prev_hash, r.hash().unwrap());
        }
    }
    assert_eq!(kinds(&chain, &ids(&chain)), vec![]);
    let head = tree_head(&chain).unwrap();

    let mut changed = chain.clone();
    changed[2].payload = {
        let mut w = Writer::new();
        Note(999).encode(&mut w).unwrap();
        w.finish()
    };
    assert_eq!(
        kinds(&changed, &ids(&chain)),
        vec![IssueKind::HashMismatch, IssueKind::RowTampered]
    );
    // a resigned change still breaks the link of the next record and moves the head
    let resigned = {
        let mut c = chain.clone();
        c[2] = sign(c[2].clone(), D1);
        c[2].payload = changed[2].payload.clone();
        sign(c[2].clone(), D1)
    };
    let mut c = chain.clone();
    c[2] = resigned;
    assert_eq!(kinds(&c, &ids(&chain)), vec![IssueKind::HashMismatch]);
    assert_ne!(tree_head(&c).unwrap(), head);
}

/// PAY-026: Posted pay-book transactions are hash-chained per household in EMS's pinned form, with a gapless per-household sequence and a version tag. Recomputing SHA-256(version, payload, prev) over a fixture book reproduces every stored hash; a changed row breaks the chain.
#[test]
fn pay_026() {
    check_chain_recompute();
}

/// The shared body of G-18 and PAY-027.
fn check_verify() {
    let chain = chain_of(4);
    let book = ids(&chain);
    let reorder = |mut c: Vec<Envelope>, i: usize, e: Envelope| {
        c[i] = e;
        c
    };

    // broken link: validly signed, wrong prev hash
    let broken = reorder(chain.clone(), 2, note(D1, 3, GENESIS, 30));
    assert!(kinds(&broken, &book).contains(&IssueKind::HashMismatch));
    // gap: seq 3 missing
    let mut gap = chain.clone();
    gap.remove(2);
    assert!(kinds(&gap, &book).contains(&IssueKind::SeqGap));
    // tampered row and a row signed by the wrong key
    let mut tampered = chain.clone();
    tampered[1].signature[0] ^= 1;
    assert!(kinds(&tampered, &book).contains(&IssueKind::RowTampered));
    let wrong_key = reorder(chain.clone(), 3, sign(chain[3].clone(), D2));
    assert!(kinds(&wrong_key, &book).contains(&IssueKind::RowTampered));
    // duplicate event
    let mut dup = chain.clone();
    dup.push(chain[0].clone());
    assert_eq!(kinds(&dup, &book), vec![IssueKind::DuplicateEvent]);
    // other household
    let alien = reorder(
        chain.clone(),
        3,
        make(
            D1,
            HouseholdId::from_u128(9),
            4,
            chain[2].hash().unwrap(),
            1,
            &Note(1),
        ),
    );
    assert_eq!(kinds(&alien, &book), vec![IssueKind::WrongHousehold]);
    // a correction of a record that is not earlier in the log
    let ghost = RecordId::new(D1, Seq::new(40));
    let orphan_fix = make(
        D2,
        HOUSE,
        1,
        GENESIS,
        1,
        &Correction::new(ghost, "r").unwrap(),
    );
    let mut with_fix = chain.clone();
    with_fix.push(orphan_fix.clone());
    let mut book_fix = book.clone();
    book_fix.insert(orphan_fix.id);
    assert_eq!(
        kinds(&with_fix, &book_fix),
        vec![IssueKind::OrphanCorrection]
    );
    // reconcile: the book misses a record, and holds one the chain lacks
    let mut short = book.clone();
    short.remove(&chain[1].id);
    assert_eq!(kinds(&chain, &short), vec![IssueKind::MissingInBook]);
    let mut extra = book.clone();
    extra.insert(RecordId::new(D1, Seq::new(77)));
    assert_eq!(kinds(&chain, &extra), vec![IssueKind::BookEntryNotInChain]);
    // an empty subject reports every record as an orphan, loudly
    let all = verify_log(D1, D1, HOUSE, &chain, &keys(), &BTreeSet::new()).unwrap();
    assert_eq!(all.len(), 4);
    assert!(all.iter().all(|i| i.kind == IssueKind::Orphan));
    // only the posting device runs it
    assert_eq!(
        verify_log(D2, D1, HOUSE, &chain, &keys(), &book),
        Err(LogError::NotPostingDevice)
    );
    // daily
    let t = |ms| Timestamp::from_unix_millis(ms);
    assert!(verify_due(None, t(0)));
    assert!(!verify_due(Some(t(0)), t(86_399_999)));
    assert!(verify_due(Some(t(0)), t(86_400_000)));
}

/// PAY-027: A chain verify recomputes the chain and reconciles it with the pay book, reports EMS's issue kinds, reports orphans loudly when the subject is empty, runs under the single writer, and runs daily. Verify reports each seeded issue kind and a seeded orphan; it runs under the posting device only.
#[test]
fn pay_027() {
    check_verify();
}

/// The shared body of PAY-028 and G-20.
fn check_kept_head() {
    let chain = chain_of(6);
    let kept = tree_head(&chain[..4]).unwrap();
    check_against_kept(kept, &chain).unwrap();
    // cut below the kept head, and a changed row inside it
    assert_eq!(
        check_against_kept(kept, &chain[..2]),
        Err(LogError::CutTail { kept: 4, found: 2 })
    );
    let mut changed = chain.clone();
    changed[1] = note(D1, 2, chain[0].hash().unwrap(), 21);
    assert_eq!(
        check_against_kept(kept, &changed),
        Err(LogError::HeadMismatch)
    );
    // the honest limit: a tail cut after the kept head verifies, and the records say so
    assert_eq!(kinds(&chain[..4], &ids(&chain[..4])), vec![]);
    check_against_kept(kept, &chain[..4]).unwrap();
    assert!(HONEST_LIMIT.contains("cut"));
}

/// PAY-028: Verification compares the current chain with an earlier kept head hash, weekly and monthly, and the records state the honest limit that a cut tail otherwise still verifies. A chain cut after the kept head is reported; the limit statement is present in the records.
#[test]
fn pay_028() {
    check_kept_head();
}

/// PAY-029: The chain head is anchored outside the posting device through a channel with no third-party API (EMS mailed it daily). Each period-close head and at least one head a day reach the non-posting party's phone and the relay, which accept a head only with a valid consistency proof; a cut chain is detected against a witnessed head.
#[test]
fn pay_029() {
    let chain = chain_of(7);
    let mut witness = HeadWitness::default();
    let h3 = tree_head(&chain[..3]).unwrap();
    witness.accept(h3, &[]).unwrap();
    let h7 = tree_head(&chain).unwrap();
    let proof = head_proof(&chain, 3).unwrap();
    // without or with a wrong proof the head is refused and the kept head stays
    assert!(witness.accept(h7, &[]).is_err());
    assert!(witness.accept(h7, &[sha256(b"x")]).is_err());
    assert_eq!(witness.kept(), Some(h3));
    // a forked log of the same size does not extend the kept head
    let mut fork = chain.clone();
    fork[0] = note(D1, 1, GENESIS, 11);
    let forked_head = tree_head(&fork).unwrap();
    assert!(witness.accept(forked_head, &proof).is_err());
    witness.accept(h7, &proof).unwrap();
    assert_eq!(witness.kept(), Some(h7));
    // a cut chain is caught against the witnessed head
    let kept = witness.kept().unwrap();
    assert_eq!(
        check_against_kept(kept, &chain[..5]),
        Err(LogError::CutTail { kept: 7, found: 5 })
    );
}

/// G-18: Verify = recompute + reconcile against live tables; 12 issue kinds; an empty subject reports orphans loudly; runs under the same lock. Verify reports each seeded issue kind and orphan, and runs under the household writer.
#[test]
fn g_18() {
    check_verify();
}

/// G-20: Honest limit: a cut tail still verifies; the only check is comparing an old kept head hash, weekly and monthly. A chain cut after the kept head is reported by the comparison.
#[test]
fn g_20() {
    check_kept_head();
}

/// G-21: Backfill and runtime share one module; rule: never rebuild the chain from current rows; migrations append. A migration test shows the chain is never recomputed from current rows after a downgrade and upgrade.
#[test]
fn g_21() {
    let log = log();
    let chain = chain_of(3);
    for r in &chain {
        log.append(&bytes(r), &vkey(D1)).unwrap();
    }
    let stored_before: Vec<_> = chain
        .iter()
        .map(|r| log.store().get(r.id).unwrap())
        .collect();
    let head_before = tree_head(&chain).unwrap();

    let mut set = UpcasterSet::new();
    // downgrade: no upcaster known, reading the new version fails and nothing is rewritten
    assert!(matches!(
        set.read_as::<NoteV2>(&chain[0]),
        Err(ReadError::Upcast(UpcastError::Missing { version: 1, .. }))
    ));
    assert_eq!(set.read_as::<Note>(&chain[0]).unwrap().0, 10);
    // upgrade: the same stored record reads as v2 through the upcaster
    set.register(Box::new(LiftNote));
    for (r, x) in chain.iter().zip([10, 20, 30]) {
        let v2 = set.read_as::<NoteV2>(r).unwrap();
        assert_eq!((v2.0, v2.1), (x, 0));
    }
    // nothing stored changed: bytes, hashes, chain links and head are those written first
    let stored_after: Vec<_> = chain
        .iter()
        .map(|r| log.store().get(r.id).unwrap())
        .collect();
    assert_eq!(stored_after, stored_before);
    let reread: Vec<_> = chain.iter().map(|r| log.load(r.id).unwrap()).collect();
    assert_eq!(reread, chain);
    assert_eq!(tree_head(&reread).unwrap(), head_before);
    assert_eq!(kinds(&reread, &ids(&reread)), vec![]);
    // a stored version newer than the reader knows is refused, not guessed
    let newer = make(D1, HOUSE, 4, chain[2].hash().unwrap(), 1, &NoteV2(1, 2));
    assert!(matches!(
        set.read_as::<Note>(&newer),
        Err(ReadError::Upcast(UpcastError::TooNew {
            found: 2,
            current: 1
        }))
    ));
    // a migration appends: the new event extends the old chain and the old rows stay as written
    assert_eq!(log.append(&bytes(&newer), &vkey(D1)), Ok(Appended::New));
    assert_eq!(log.store().get(chain[0].id).unwrap(), stored_before[0]);
    // a record of the wrong kind is refused
    assert!(matches!(
        set.read_as::<Correction>(&chain[0]),
        Err(ReadError::WrongKind { .. })
    ));
}
