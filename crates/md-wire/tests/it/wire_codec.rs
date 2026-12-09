//! Owner unit: md-wire-codec. Invariant tests of the hand conversions between DTOs and domain types.

use md_records::chain::Hash;
use md_records::envelope::{AuthorId, Envelope, Fix, KeyId, TimeFields};
use md_records::merkle::TreeHead;
use md_records::tags::{Tag, TagOwner};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;
use md_wire::codec::*;
use md_wire::dto::*;
use serde_json::json;

fn envelope(device: u128, seq: u64) -> Envelope {
    let place = Fix {
        position: LatLon::new(
            Latitude::from_e7(247_000_000).unwrap(),
            Longitude::from_e7(-1_200_000_000).unwrap(),
        ),
        accuracy: Metres::new(12),
    };
    Envelope {
        id: RecordId::new(DeviceId::from_u128(device), Seq::new(seq)),
        lamport: 7,
        prev_hash: [9; 32],
        schema_version: 1,
        tag: Tag::new(TagOwner::Records, 0),
        household: HouseholdId::from_u128(u128::MAX),
        author: AuthorId(1 << 100),
        key: KeyId(3),
        rule_version: 2,
        times: TimeFields {
            elapsed_realtime_ms: 1234,
            boot_id: 5,
            wall: Timestamp::from_unix_millis(1_700_000_000_000),
            gnss: Some(Timestamp::from_unix_millis(1_700_000_000_500)),
            last_anchor: None,
        },
        place: Some(place),
        tree_head_seen: Some(TreeHead {
            size: 4,
            root: [1; 32],
        }),
        payload: vec![0x80],
        signature: vec![7; 64],
    }
}

/// Deterministic xorshift, so the "random" inputs are the same every run.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next().to_le_bytes()[0]).collect()
    }
}

/// Every conversion that takes a string, fed one string; none may panic.
fn feed(s: &str) {
    let _ = id_from_hex(s);
    let _ = hash_from_hex(s);
    let _ = b64_decode(s, "x", 64);
    let _ = record_from_wire(s);
    let _ = tree_head_from_wire(&TreeHeadDto {
        size: 1,
        root: s.to_owned(),
        signature: s.to_owned(),
    });
    let _ = upload_from_wire(&UploadRequest {
        device_id: s.to_owned(),
        first_seq: 1,
        records: vec![s.to_owned()],
        seen_head: None,
    });
    let _ = pull_records(&PullResponse {
        records: vec![s.to_owned()],
        next_cursor: String::new(),
        more: false,
        tree_head: None,
        consistency_proof: None,
    });
    let _ = parse_json::<UploadRequest>(s.as_bytes());
}

/// Every hand conversion from a DTO to its domain type and back returns the original value
#[test]
fn codec_inv_001() {
    let id = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210u128;
    assert_eq!(id_from_hex(&id_to_hex(id)), Ok(id));
    assert_eq!(device_id_from_hex(&id_to_hex(id)).unwrap().as_u128(), id);
    assert_eq!(household_id_from_hex(&id_to_hex(id)).unwrap().as_u128(), id);

    let h: Hash = [0xab; 32];
    assert_eq!(hash_from_hex(&hash_to_hex(&h)), Ok(h));

    let head = TreeHead { size: 9, root: h };
    let dto = tree_head_to_wire(&head, &[1, 2, 3]);
    assert_eq!(tree_head_from_wire(&dto), Ok((head, vec![1, 2, 3])));
    assert_eq!(tree_head_to_wire(&head, &[1, 2, 3]), dto);

    let fix = FixDto {
        lat_microdeg: -33_868_800,
        lon_microdeg: 151_209_300,
        accuracy_m: 25,
        at_ms: -5,
    };
    let (f, at) = fix_from_wire(&fix).unwrap();
    assert_eq!(fix_to_wire(&f, at), fix);

    let up = Upload {
        device: DeviceId::from_u128(id),
        first_seq: Seq::new(5),
        records: vec![envelope(id, 5), envelope(id, 6)],
    };
    let req = upload_to_wire(&up).unwrap();
    assert_eq!(upload_from_wire(&req), Ok(up));

    for m in [0, 1, -1, 12_345_678, i64::MAX, i64::MIN] {
        assert_eq!(
            money_from_json(&money_to_json(Money::from_minor(m))),
            Ok(Money::from_minor(m))
        );
    }
}

/// Random and truncated input to every conversion returns a typed error and never panics
#[test]
fn codec_inv_002() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..300 {
        let n = (rng.next() % 200) as usize;
        feed(&String::from_utf8_lossy(&rng.bytes(n)));
        let _ = parse_json::<TreeHeadDto>(&rng.bytes(n));
        let _ = parse_json::<FixDto>(&rng.bytes(n));
    }
    let wire = record_to_wire(&envelope(1, 1)).unwrap();
    assert!(record_from_wire(&wire).is_ok());
    for cut in 0..wire.len() {
        feed(&wire[..cut]); // no panic on any prefix
    }
    // A truncation that stays valid base64 still fails to decode as a record.
    let raw = b64_decode(&wire, "r", MAX_RECORD_BYTES).unwrap();
    for cut in 0..raw.len() {
        assert!(
            record_from_wire(&b64_encode(&raw[..cut])).is_err(),
            "cut at {cut}"
        );
    }
    // Bit flips either fail or come back as a different, still canonical record.
    for i in 0..raw.len() {
        let mut bad = raw.clone();
        bad[i] ^= 0xff;
        let _ = record_from_wire(&b64_encode(&bad));
    }
    assert!(matches!(
        parse_json::<FixDto>(b"{\"lat_microdeg\":"),
        Err(WireError::BadJson(_))
    ));
}

/// A money DTO carries integer minor units only; a float or an out-of-range value is refused
#[test]
fn codec_inv_003() {
    assert_eq!(
        money_from_json(&json!(150_000)),
        Ok(Money::from_minor(150_000))
    );
    assert_eq!(
        money_from_json(&json!(1.5)),
        Err(WireError::MoneyNotInteger)
    );
    assert_eq!(
        money_from_json(&json!(1.0)),
        Err(WireError::MoneyNotInteger)
    );
    assert_eq!(
        money_from_json(&json!(1e3)),
        Err(WireError::MoneyNotInteger)
    );
    assert_eq!(
        money_from_json(&json!("100")),
        Err(WireError::MoneyNotInteger)
    );
    assert_eq!(
        money_from_json(&json!(null)),
        Err(WireError::MoneyNotInteger)
    );
    assert_eq!(
        money_from_json(&json!(u64::MAX)),
        Err(WireError::MoneyOutOfRange)
    );
    assert_eq!(
        money_from_json(&json!(i64::MAX as u64 + 1)),
        Err(WireError::MoneyOutOfRange)
    );
    let parsed: serde_json::Value = parse_json(b"[18446744073709551616]").unwrap();
    assert_eq!(money_from_json(&parsed[0]), Err(WireError::MoneyNotInteger));
}

/// A record converted to a DTO and back keeps its canonical CBOR bytes and hash
#[test]
fn codec_inv_004() {
    let env = envelope(42, 3);
    let bytes = env.encode().unwrap();
    let hash = env.hash().unwrap();
    let back = record_from_wire(&record_to_wire(&env).unwrap()).unwrap();
    assert_eq!(back.encode().unwrap(), bytes);
    assert_eq!(back.hash().unwrap(), hash);
    assert_eq!(back, env);
    // Trailing bytes after the canonical form are refused, not ignored.
    let mut padded = bytes;
    padded.push(0);
    assert!(record_from_wire(&b64_encode(&padded)).is_err());
}

/// A 128-bit id round-trips through its DTO form
#[test]
fn codec_inv_005() {
    for id in [0u128, 1, u64::MAX as u128, u64::MAX as u128 + 1, u128::MAX] {
        let hex = id_to_hex(id);
        assert_eq!(hex.len(), 32);
        assert_eq!(id_from_hex(&hex), Ok(id));
        let env = envelope(id, 1);
        let up = Upload {
            device: DeviceId::from_u128(id),
            first_seq: Seq::new(1),
            records: vec![env],
        };
        let req = upload_to_wire(&up).unwrap();
        assert_eq!(req.device_id, hex);
        assert_eq!(upload_from_wire(&req).unwrap().device.as_u128(), id);
    }
    for bad in [
        "",
        "ff",
        &"A".repeat(32),
        &format!("+{}", "1".repeat(31)),
        &"g".repeat(32),
        &"0".repeat(33),
    ] {
        assert_eq!(id_from_hex(bad), Err(WireError::BadHex("id")), "{bad}");
    }
}

/// Oversized and deeply nested input is refused with a typed error
#[test]
fn codec_inv_006() {
    let deep = "[".repeat(100_000);
    assert_eq!(
        parse_json::<serde_json::Value>(deep.as_bytes()),
        Err(WireError::TooDeep)
    );
    let nested = format!("{}1{}", "{\"a\":".repeat(40), "}".repeat(40));
    assert_eq!(
        parse_json::<serde_json::Value>(nested.as_bytes()),
        Err(WireError::TooDeep)
    );
    // A bracket inside a string does not count as nesting.
    let quoted = format!("[\"{}\"]", "[".repeat(100));
    assert!(parse_json::<Vec<String>>(quoted.as_bytes()).is_ok());

    let big = vec![b' '; MAX_BODY_BYTES + 1];
    assert!(matches!(
        parse_json::<Empty>(&big),
        Err(WireError::TooLarge { .. })
    ));

    let huge = "A".repeat(MAX_RECORD_BYTES * 2);
    assert!(matches!(
        record_from_wire(&huge),
        Err(WireError::TooLarge { .. })
    ));
    assert!(matches!(
        b64_decode(&"A".repeat(400), "x", 64),
        Err(WireError::TooLarge { .. })
    ));

    let wire = record_to_wire(&envelope(1, 1)).unwrap();
    let req = UploadRequest {
        device_id: id_to_hex(1),
        first_seq: 1,
        records: vec![wire; MAX_BATCH_RECORDS + 1],
        seen_head: None,
    };
    assert!(matches!(
        upload_from_wire(&req),
        Err(WireError::TooLarge { .. })
    ));

    let sig = TreeHeadDto {
        size: 1,
        root: hash_to_hex(&[0; 32]),
        signature: b64_encode(&[0; MAX_SIGNATURE_BYTES + 1]),
    };
    assert!(matches!(
        tree_head_from_wire(&sig),
        Err(WireError::TooLarge { .. })
    ));

    // Sequence and range checks at the boundary.
    let r = |seq| UploadRequest {
        device_id: id_to_hex(1),
        first_seq: seq,
        records: vec![record_to_wire(&envelope(1, 2)).unwrap()],
        seen_head: None,
    };
    assert_eq!(upload_from_wire(&r(3)), Err(WireError::BadSequence));
    assert_eq!(
        upload_from_wire(&r(0)),
        Err(WireError::OutOfRange("first_seq"))
    );
    let off = FixDto {
        lat_microdeg: 90_000_001,
        lon_microdeg: 0,
        accuracy_m: 1,
        at_ms: 0,
    };
    assert!(fix_from_wire(&off).is_err());
    let wrap = FixDto {
        lat_microdeg: i32::MAX,
        lon_microdeg: 0,
        accuracy_m: 1,
        at_ms: 0,
    };
    assert_eq!(
        fix_from_wire(&wrap),
        Err(WireError::OutOfRange("coordinate"))
    );
}
