//! Owner unit: md-c-wire. Invariant tests of the `/v1` contract: routes, DTOs, problem+json,
//! migration ranges and the SQLite schema version table.

use md_wire::dto::*;
use md_wire::pg_migrations::RANGES;
use md_wire::problem::{MEDIA_TYPE, Problem};
use md_wire::routes::{Method, ROUTES};
use md_wire::sqlite_schema::{LATEST, VERSIONS};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::HashSet;

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(v: T) {
    let json = serde_json::to_string(&v).expect("serialise");
    let back: T = serde_json::from_str(&json).expect("deserialise");
    assert_eq!(v, back);
}

fn s(x: &str) -> String {
    x.to_owned()
}

fn head() -> TreeHeadDto {
    TreeHeadDto {
        size: 3,
        root: s("ab"),
        signature: s("c2ln"),
    }
}

/// Every route of the `/v1` route list has a method, a path beginning `/v1`, a request DTO and a response DTO; no duplicate method and path
#[test]
fn wire_inv_001() {
    let mut seen = HashSet::new();
    for r in ROUTES {
        assert!(r.path.starts_with("/v1/"), "{}", r.path);
        assert!(NAMES.contains(&r.request), "request {}", r.request);
        assert!(NAMES.contains(&r.response), "response {}", r.response);
        assert!(
            seen.insert((r.method, r.path)),
            "duplicate {:?} {}",
            r.method,
            r.path
        );
    }
}

/// Every DTO survives a serialise then deserialise round trip unchanged (JSON)
#[test]
fn wire_inv_002() {
    round_trip(Empty {});
    round_trip(EnrolOwnerRequest {
        device_id: s("d1"),
        device_public_key: s("k"),
        passkey_credential: s("p"),
        attestation: None,
    });
    round_trip(EnrolDriverRequest {
        device_id: s("d1"),
        device_public_key: s("k"),
        invite_code: s("123456"),
        attestation: Some(s("a")),
        date_of_birth: s("1990-01-31"),
    });
    round_trip(SessionTokens {
        access_token: s("a"),
        refresh_token: s("r"),
        expires_in_s: 900,
        household_id: s("h"),
    });
    round_trip(NonceResponse { nonce: s("n") });
    round_trip(RefreshRequest {
        device_id: s("d"),
        nonce: s("n"),
        signature: s("s"),
    });
    round_trip(MinVersionResponse {
        min_app_version: s("1.0.0"),
    });
    round_trip(UploadRequest {
        device_id: s("d"),
        first_seq: 7,
        records: vec![s("Zg==")],
        seen_head: Some(head()),
    });
    round_trip(UploadResponse {
        accepted: 1,
        next_seq: 8,
        tree_head: head(),
        consistency_proof: Some(vec![s("ab")]),
    });
    round_trip(PullResponse {
        records: vec![s("Zg==")],
        next_cursor: s("c"),
        more: false,
        tree_head: Some(head()),
        consistency_proof: None,
    });
    round_trip(head());
    round_trip(SyncStatusResponse {
        devices: vec![DeviceSyncDto {
            device_id: s("d"),
            last_upload_ms: Some(5),
        }],
    });
    round_trip(ChunkUploadRequest {
        device_id: s("d"),
        chunk_id: s("c"),
        sealed: s("Zg=="),
    });
    round_trip(ChunkUploadResponse {
        chunk_id: s("c"),
        stored: true,
    });
    round_trip(OutboxResponse {
        notices: vec![NoticeDto {
            seq: 1,
            tier: s("urgent"),
            body: s("b"),
        }],
    });
    round_trip(AckRequest { up_to_seq: 9 });
    round_trip(PushTokenRequest {
        channel: s("fcm"),
        token: s("t"),
    });
    round_trip(RevokeDeviceRequest {
        approval_record: s("Zg=="),
    });
    round_trip(WaiverRequest {
        instance_id: s("i"),
        step: Some(2),
        reason: s("paid in cash"),
    });
    round_trip(AnchorRequest { chain_head: s("h") });
    round_trip(AnchorResponse {
        chain_head: s("h"),
        server_time_ms: 5,
        radius_ms: 1000,
        signature: s("g"),
    });
    round_trip(FixDto {
        lat_microdeg: 12_971_598,
        lon_microdeg: 77_594_562,
        accuracy_m: 8,
        at_ms: 1,
    });
}

/// The error type serialises as problem+json: members `type`, `title`, `status`, `detail`, `instance`, media type `application/problem+json`
#[test]
fn wire_inv_003() {
    let p = Problem::new(
        404,
        "Not Found",
        "no such household",
        "/v1/households/x/records",
    );
    let v = serde_json::to_value(&p).expect("serialise");
    let mut keys: Vec<_> = v.as_object().expect("object").keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["detail", "instance", "status", "title", "type"]);
    assert_eq!(v["status"], 404);
    assert_eq!(MEDIA_TYPE, "application/problem+json");
}

/// PostgreSQL migration ranges are one per adapter area, disjoint, ascending, and each range lists its numbers without gaps or repeats (append-only within a range)
#[test]
fn wire_inv_004() {
    let mut areas = HashSet::new();
    let mut prev_last = 0;
    for r in RANGES {
        assert!(areas.insert(r.area), "area {} twice", r.area);
        assert!(
            r.first <= r.last && r.first > prev_last,
            "{} overlaps or descends",
            r.area
        );
        assert!(r.first + r.used <= r.last + 1, "{} overfull", r.area);
        let n: Vec<u32> = r.numbers().collect();
        assert!(
            n.windows(2).all(|w| w[1] == w[0] + 1),
            "{} has a gap",
            r.area
        );
        prev_last = r.last;
    }
}

/// The SQLite schema version table starts at 1, rises by one per entry and has one description per version
#[test]
fn wire_inv_005() {
    assert!(!VERSIONS.is_empty());
    for (i, v) in VERSIONS.iter().enumerate() {
        assert_eq!(v.version as usize, i + 1);
        assert!(!v.description.is_empty());
    }
    assert_eq!(LATEST as usize, VERSIONS.len());
}

/// Every mutating route is marked as requiring an `Idempotency-Key` header
#[test]
fn wire_inv_006() {
    for r in ROUTES {
        assert_eq!(
            r.method.is_mutating(),
            r.idempotency_key,
            "{:?} {}",
            r.method,
            r.path
        );
    }
    assert!(ROUTES.iter().any(|r| r.method == Method::Put));
}

/// A response with an unknown extra field still deserialises, and a request missing a required field is refused (additive within `/v1`)
#[test]
fn wire_inv_007() {
    let extra = r#"{"access_token":"a","refresh_token":"r","expires_in_s":1,"household_id":"h","new_field":true}"#;
    assert!(serde_json::from_str::<SessionTokens>(extra).is_ok());
    let missing = r#"{"device_id":"d","nonce":"n"}"#;
    assert!(serde_json::from_str::<RefreshRequest>(missing).is_err());
}
