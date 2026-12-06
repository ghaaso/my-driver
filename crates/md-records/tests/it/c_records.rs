//! Owner unit: md-c-records. Tests of the envelope, chain, canonical CBOR and Merkle module.

use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::{ChainError, GENESIS, Hash, verify_from_genesis};
use md_records::envelope::{AuthorId, Envelope, EnvelopeError, Fix, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::merkle::{
    MerkleError, TreeHead, consistency_proof, leaf_hash, root, verify_consistency,
};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

/// A kind that needs no place.
struct Note(u64);
record_kind!(Note, owner: TagOwner::Records, offset: 0, version: 1, requires_place: false,
    encode: |n: &Note, w: &mut Writer| w.array(1)?.u64(n.0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(1)?; Ok(Note(r.u64()?)) });

/// A kind whose type requires a place (WF-03).
struct Visit(u64);
record_kind!(Visit, owner: TagOwner::Records, offset: 1, version: 1, requires_place: true,
    encode: |n: &Visit, w: &mut Writer| w.array(1)?.u64(n.0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(1)?; Ok(Visit(r.u64()?)) });

const DEVICE: DeviceId = DeviceId::from_u128(0xD1);

fn times(n: u64) -> TimeFields {
    TimeFields {
        elapsed_realtime_ms: 1_000 * n,
        boot_id: 0xB007,
        wall: Timestamp::from_unix_millis(1_700_000_000_000 + 1_000 * n as i64),
        gnss: Some(Timestamp::from_unix_millis(
            1_700_000_000_005 + 1_000 * n as i64,
        )),
        last_anchor: Some(EventId::from_u128(0xA0)),
    }
}

fn fix() -> Fix {
    Fix {
        position: LatLon::new(
            Latitude::from_e7(245_000_000).unwrap(),
            Longitude::from_e7(670_000_000).unwrap(),
        ),
        accuracy: Metres::new(12),
    }
}

fn record(seq: u64, prev: Hash, payload: u64, key: Option<&SigningKey>) -> Envelope {
    let mut e = Envelope::new(
        RecordId::new(DEVICE, Seq::new(seq)),
        seq,
        prev,
        HouseholdId::from_u128(0x40),
        AuthorId(0xA1),
        KeyId(1),
        3,
        times(seq),
        None,
        None,
        &Note(payload),
    )
    .unwrap();
    if let Some(k) = key {
        let sig: Signature = k.sign(&e.signing_bytes().unwrap());
        e.signature = sig.to_bytes().to_vec();
    }
    e
}

fn chain_of(n: u64, key: Option<&SigningKey>) -> Vec<Envelope> {
    let mut out: Vec<Envelope> = Vec::new();
    for seq in 1..=n {
        let prev = out.last().map_or(GENESIS, |r| r.hash().unwrap());
        out.push(record(seq, prev, seq * 10, key));
    }
    out
}

/// INT-06: Every record is signed by the current key and holds the previous record's hash, and a signed Merkle head (leaf 0x00, node 0x01) is produced at least once per shift and once per day.
#[test]
fn int_06() {
    let key = SigningKey::from_slice(&[7u8; 32]).unwrap();
    let mut chain = chain_of(4, Some(&key));
    for r in &chain {
        r.verify(key.verifying_key()).unwrap();
    }
    verify_from_genesis(DEVICE, &chain).unwrap();

    // a head over the record hashes changes when any record changes, and its signature verifies
    let leaves = |c: &[Envelope]| {
        c.iter()
            .map(|r| leaf_hash(&r.hash().unwrap()))
            .collect::<Vec<_>>()
    };
    let head = root(&leaves(&chain));
    let head_sig: Signature = key.sign(&head);
    p256::ecdsa::signature::Verifier::verify(key.verifying_key(), &head, &head_sig).unwrap();

    // changing a record (a fix) breaks the signature, the chain link and the head
    chain[1].payload = {
        let mut w = Writer::new();
        Note(999).encode(&mut w).unwrap();
        w.finish()
    };
    assert!(chain[1].verify(key.verifying_key()).is_err());
    assert_eq!(
        verify_from_genesis(DEVICE, &chain),
        Err(ChainError::BrokenLink { index: 2 })
    );
    assert_ne!(root(&leaves(&chain)), head);

    // a gap and a foreign device are refused too
    let mut gapped = chain_of(3, None);
    gapped.remove(1);
    assert!(matches!(
        verify_from_genesis(DEVICE, &gapped),
        Err(ChainError::SeqGap { index: 1, .. })
    ));
    assert_eq!(
        verify_from_genesis(DeviceId::from_u128(9), &chain_of(1, None)),
        Err(ChainError::WrongDevice { index: 0 })
    );
}

/// INT-07: Each head is pushed to the employer app and the relay, a witness accepts it only with a valid consistency proof, and a failed proof raises a hard flag.
#[test]
fn int_07() {
    // Pushing and flag-raising belong to md-relay, md-server and md-flags; here: accept with a valid proof, refuse otherwise.
    let leaves: Vec<Hash> = (0u8..11).map(|i| leaf_hash(&[i])).collect();
    let old = TreeHead {
        size: 5,
        root: root(&leaves[..5]),
    };
    let new = TreeHead {
        size: 11,
        root: root(&leaves),
    };
    let proof = consistency_proof(&leaves, 5).unwrap();
    assert_eq!(verify_consistency(old, new, &proof), Ok(()));

    let mut bad = proof.clone();
    bad[0][0] ^= 1;
    assert_eq!(
        verify_consistency(old, new, &bad),
        Err(MerkleError::BadProof)
    );
    // a rewritten history (different old leaf) cannot be proven consistent
    let mut rewritten = leaves.clone();
    rewritten[2] = leaf_hash(b"rewritten");
    let forked = TreeHead {
        size: 11,
        root: root(&rewritten),
    };
    assert_eq!(
        verify_consistency(old, forked, &proof),
        Err(MerkleError::BadProof)
    );
    assert_eq!(
        verify_consistency(new, old, &[]),
        Err(MerkleError::SizeOrder)
    );
}

/// INT-08: Every record carries elapsedRealtime with a boot id, wall time as data, GNSS time when available, and its last-anchor reference.
#[test]
fn int_08() {
    let full = record(1, GENESIS, 1, None);
    let back = Envelope::decode(&full.encode().unwrap()).unwrap();
    assert_eq!(back.times, times(1));
    assert!(back.times.gnss.is_some());

    let mut no_gnss = full.clone();
    no_gnss.times.gnss = None;
    let back = Envelope::decode(&no_gnss.encode().unwrap()).unwrap();
    assert_eq!(back.times.gnss, None);
    assert_eq!(back.times.elapsed_realtime_ms, 1_000);
    assert_eq!(back.times.boot_id, 0xB007);
    assert_eq!(back.times.last_anchor, Some(EventId::from_u128(0xA0)));
}

/// WF-03: Each event records device time, monotonic elapsed offset, author, rule/template version, and (where the type requires place) a location fix with its accuracy.
#[test]
fn wf_03() {
    let mk = |place: Option<Fix>| {
        Envelope::new(
            RecordId::new(DEVICE, Seq::FIRST),
            1,
            GENESIS,
            HouseholdId::from_u128(0x40),
            AuthorId(0xA1),
            KeyId(1),
            3,
            times(1),
            place,
            None,
            &Visit(5),
        )
    };
    assert_eq!(mk(None).unwrap_err(), EnvelopeError::PlaceRequired);
    let e = mk(Some(fix())).unwrap();
    let back = Envelope::decode(&e.encode().unwrap()).unwrap();
    assert_eq!(back, e);
    assert_eq!((back.author, back.rule_version), (AuthorId(0xA1), 3));
    assert_eq!(back.place, Some(fix()));
    assert_eq!(back.times.wall, times(1).wall);
    assert_eq!(back.payload_as::<Visit>().unwrap().0, 5);
    assert!(matches!(
        back.payload_as::<Note>(),
        Err(EnvelopeError::WrongKind { .. })
    ));
    // a kind that needs no place accepts none
    assert!(record(1, GENESIS, 1, None).place.is_none());
    // an encoded record with a damaged payload hash is refused
    let mut bytes = e.encode().unwrap();
    let n = bytes.len();
    bytes[n - 2] ^= 0xff; // inside the payload bytes (the signature is empty, last 2 bytes are payload + signature header)
    assert!(Envelope::decode(&bytes).is_err());
    assert!(matches!(
        Reader::new(&[0x9f]).array(1),
        Err(CborError::Indefinite)
    ));
}

/// G-17: Hash chain: SHA-256(version, payload, prev), genesis 64 zeros, positional JSON array, no ASCII escaping, UTC 6-digit micros, gapless sequence, one create and at most one void per row.
#[test]
fn g_17() {
    // Fixture chain: the pinned hashes reproduce, so the encoding and hashing form cannot drift silently.
    const PINNED: [&str; 3] = ["9492a79b6325a02cdcf0f72730fb76a8fcfdca613933c2491f0ad00834bfabf3", "579a5a6b75e8f2c2413afee5a49c60791fa087be1227e3052c384eccaf3d605f", "cdff70566f7ea92f644b19378e7a392c9bad1729558c243ed4ab7dc1d492f170"];
    assert_eq!(GENESIS, [0u8; 32]);
    let chain = chain_of(3, None);
    let hashes: Vec<String> = chain
        .iter()
        .map(|r| hex::encode(r.hash().unwrap()))
        .collect();
    assert_eq!(hashes, PINNED);
    verify_from_genesis(DEVICE, &chain).unwrap();

    // a changed row breaks verification
    let mut changed = chain.clone();
    changed[0].lamport += 1;
    assert_eq!(
        verify_from_genesis(DEVICE, &changed),
        Err(ChainError::BrokenLink { index: 1 })
    );
}
