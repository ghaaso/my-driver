//! Owner unit: md-x-int-w3-driver
//! int_w3_driver_001: the owner's acceptance of the driver's profile is the owner's `TermsAccepted` record (tag 100, md-owner's
//! `accept_profile`), and the driver's fold shows the profile accepted from it. A `TermsAccepted` of the driver's own device does not
//! count as the owner's decision.

use std::sync::atomic::{AtomicU32, Ordering};

use md_consent::x_consent as wire;
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_consent::{TERMS_TEXT, TERMS_VERSION};
use md_core::x_fuel::build_fuel_record;
use md_core::x_records::{Actor, DeviceRole};
use md_driver::commands::duty::{WriteEnv, write_record};
use md_driver::fold_duty::workflow_book;
use md_driver::{CommandCtx, DriverReplica, Feeds, handle, query};
use md_identity::x_record_kinds::TermsAccepted;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::testkit::FakeStore;
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const DRIVER: DeviceId = DeviceId::from_u128(0xD1);
const OWNER: DeviceId = DeviceId::from_u128(0x0E);
/// 2026-12-09 10:00 in Karachi (05:00 UTC).
const START_MS: i64 = 1_796_792_400_000;

struct Keys {
    sk: SigningKey,
    signed: AtomicU32,
}

impl Keys {
    fn new(seed: u8) -> Self {
        Self { sk: SigningKey::from_slice(&[seed; 32]).expect("key"), signed: AtomicU32::new(0) }
    }

    fn public(&self) -> VerifyingKey {
        *self.sk.verifying_key()
    }
}

impl SecureKeyStore for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.public().to_sec1_point(false).as_bytes().to_vec())
    }

    fn sign(&self, message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        self.signed.fetch_add(1, Ordering::SeqCst);
        let sig: Signature = self.sk.sign(message);
        Ok(sig.to_bytes().to_vec())
    }
}

fn times(ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000, boot_id: 1, wall: Timestamp::from_unix_millis(ms), gnss: None, last_anchor: None }
}

fn actor(role: DeviceRole, device: DeviceId) -> Actor {
    Actor { role, device, household: HOUSE, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 }
}

/// A `TermsAccepted` record (the current terms) signed by `device` with its own chain `store`.
fn terms_by(role: DeviceRole, device: DeviceId, keys: &Keys, store: &HouseholdStore<FakeStore>, at: i64) -> Vec<u8> {
    let kind = TermsAccepted { version: TERMS_VERSION, text_hash: wire::text_hash(TERMS_TEXT), at: Timestamp::from_unix_millis(at) };
    let (_, bytes) = build_fuel_record(&actor(role, device), store, keys, times(at), None, &kind).expect("terms record");
    store.apply(&bytes).expect("the chain takes the record");
    bytes
}

fn replica(own: &[Vec<u8>], driver_feed: Vec<Vec<u8>>, now: i64) -> DriverReplica {
    let feeds = Feeds { driver_feed, ..Feeds::default() };
    DriverReplica::from_feeds(DRIVER, HOUSE, own, &feeds, Timestamp::from_unix_millis(now)).expect("the replica builds")
}

fn status(r: &DriverReplica) -> Value {
    query("status", &json!({}), r).expect("a known view")["state"].clone()
}

/// int_w3_driver_001: the driver sends the profile and waits; the owner's `TermsAccepted` (tag 100) turns the status to accepted;
/// one that is older than the profile, or written by the driver's own device, does not.
#[test]
fn int_w3_driver_001_the_owners_terms_accepted_record_is_the_profile_accepted() {
    let driver_keys = Keys::new(1);
    let mut driver_store = HouseholdStore::new(FakeStore::default(), HOUSE);
    driver_store.register_device(DRIVER, driver_keys.public());
    let owner_keys = Keys::new(2);
    let mut owner_store = HouseholdStore::new(FakeStore::default(), HOUSE);
    owner_store.register_device(OWNER, owner_keys.public());

    // The owner's record from before the driver sent the profile.
    let early = terms_by(DeviceRole::Owner, OWNER, &owner_keys, &owner_store, START_MS - 60_000);

    // The driver sends the profile.
    let now = START_MS;
    let photos = json!({ "nic_front": "p1", "nic_back": "p2", "licence": "p3", "selfie": "p4", "photo": "p5" });
    let command = json!({ "cmd": "send_profile", "photos": photos, "fields": { "nic": "3520212345671", "licence": "LHR-123", "expiry": "12 Mar 2029", "dob": "14 Mar 1990" } });
    let mut own: Vec<Vec<u8>> = Vec::new();
    let mut ctx = CommandCtx { now_ms: now, writes: Vec::new() };
    let answer = handle("send_profile", &command, &replica(&own, Vec::new(), now), &mut ctx).expect("a known command");
    assert!(answer.ok, "{:?}", answer.error);
    let envs: Vec<Envelope> = Vec::new();
    let refs: Vec<&Envelope> = envs.iter().collect();
    let book = workflow_book(DRIVER, now, &refs);
    let driver_actor = actor(DeviceRole::Driver, DRIVER);
    let env = WriteEnv { actor: &driver_actor, store: &driver_store, keys: &driver_keys, times: times(now), fix: None, book: &book };
    for w in &ctx.writes {
        own.extend(write_record(w, &env).expect("the profile record"));
    }

    let later = now + 60_000;
    assert_eq!(status(&replica(&own, vec![early.clone()], later)), "waiting", "an acceptance older than the profile does not count");

    // The driver's own TermsAccepted in the feed is not the owner's decision.
    let own_terms = terms_by(DeviceRole::Driver, DRIVER, &driver_keys, &driver_store, now + 1_000);
    assert_eq!(status(&replica(&own, vec![early.clone(), own_terms], later)), "waiting");

    // The owner accepts: tag 100, written by the owner's device after the profile was sent.
    let accepted = terms_by(DeviceRole::Owner, OWNER, &owner_keys, &owner_store, now + 2_000);
    let seen = Envelope::decode(&accepted).expect("record");
    assert_eq!(seen.tag.get(), 100, "the owner's acceptance is tag 100");
    assert_eq!(status(&replica(&own, vec![early, accepted], later)), "accepted");
}
