//! Tests of `md-x-core-pay`: the pay book, pay runs, statements and rewards, written by md-core's own functions (so what a real
//! phone writes is what the server reads), uploaded with `UploadRequest` to the running router and read back through its routes.
//! core_pay_inv_002 and core_pay_inv_006 are md-core behaviour (no server); the other four are end to end.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_archive::objects::{Archive, MemoryBackend, StaticKeys};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_pay::{self, PayReplica, PayWriteError, RewardInput, driver_ref, plain_transaction, run_id},
    x_records::{Actor, DeviceRole, RecordWriteError},
};
use md_flags::engine::{FlagEngine, FlagKind, Host, IntegrityLevel, Observation};
use md_identity::roles::Role;
use md_ledger::{
    book::{Account, DriverRef},
    handover::{DayClass, DayRecord, HandOver},
    pay::Rate,
    pay_run::{Answer, PayPeriod, PayRuns, PendingRelease, RunInput, Statement},
    x_record_kinds_2::{PayBookTransaction, StatementAnswer},
};
use md_notify::tiers::Kind;
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_rewards::{
    rewards::{RewardError, RewardKind, RewardState},
    x_record_kinds::GoalProposed,
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, ServerClock, router,
        flags::{FlagStore, Flags, MemFlagStore},
        media::{Media, MemMediaMeta},
    },
    signing::Ed25519Signer,
};
use md_types::{
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    money::Money,
    time::{Minutes, Timestamp},
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const B: HouseholdId = HouseholdId::from_u128(0xb);
const T_DRIVER_B: &[u8] = b"token-driver-b";
const START: i64 = 1_700_000_000_000;
const DAY: i64 = 86_400_000;

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

#[derive(Default)]
struct MemStore(Mutex<HashMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.lock().unwrap_or_else(PoisonError::into_inner);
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
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { self.0.iter().any(|(_, c)| c.household == household && c.device == device).then(|| *dev_key(device).verifying_key()) })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.0.iter().filter(|(_, c)| c.household == household && c.role == Role::Owner).map(|(_, c)| c.device).collect() })
    }
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.0.iter().find(|(_, c)| c.household == household && c.device == device).map(|(_, c)| c.role) })
    }
}

/// A real P-256 device key behind the key-store port.
struct Keys(SigningKey);

impl SecureKeyStore for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }
    fn sign(&self, message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        let sig: Signature = self.0.sign(message);
        Ok(sig.to_bytes().to_vec())
    }
}

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(START + n)
}

fn times(n: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000 + u64::try_from(n.max(0)).expect("small"), boot_id: 0xB007, wall: ts(n), gnss: None, last_anchor: None }
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

fn m(n: i64) -> Money {
    Money::from_minor(n)
}

/// One phone: its device key, its local log (the real md-core store), and how many records it already sent.
struct Phone {
    device: DeviceId,
    role: DeviceRole,
    keys: Keys,
    store: HouseholdStore<MemStore>,
    sent: u64,
}

impl Phone {
    fn new(device: DeviceId, role: DeviceRole) -> Self {
        let keys = Keys(dev_key(device));
        let mut store = HouseholdStore::new(MemStore::default(), A);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, role, keys, store, sent: 0 }
    }

    fn owner() -> Self {
        Self::new(OWNER_A, DeviceRole::Owner)
    }

    fn driver() -> Self {
        Self::new(DRIVER_A, DeviceRole::Driver)
    }

    fn actor(&self) -> Actor {
        Actor { role: self.role, device: self.device, household: A, author: AuthorId(1), key: KeyId(1), rule_version: 1 }
    }

    fn dref(&self) -> DriverRef {
        driver_ref(DRIVER_A)
    }

    fn last(&self) -> u64 {
        self.store.store().last_seq(self.device).expect("last").map_or(0, Seq::get)
    }

    fn envelope(&self, seq: u64) -> Envelope {
        let bytes = self.store.store().get(RecordId::new(self.device, Seq::new(seq))).expect("get").expect("the record is in the log");
        Envelope::decode(&bytes).expect("decode")
    }

    /// The next envelope of this device's chain around `kind`, signed by the device's key and put in the local log: built
    /// directly, so it can be a record md-core would refuse (the wrong role, a broken pay-book chain).
    fn direct<K: RecordKind>(&self, kind: &K) {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(last + 1)), lamport, prev, A, AuthorId(1), KeyId(1), 1, times(1), None, None, kind).expect("envelope");
        env.signature = self.keys.sign(&env.signing_bytes().expect("bytes"), false).expect("sign");
        self.store.apply(&env.encode().expect("encode")).expect("the local log takes it");
    }

    /// The JSON body that uploads everything not yet sent.
    fn body(&mut self) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        self.sent = to;
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }

    /// Posts one ledger transaction from plain parts, as the app does.
    fn post(&self, id: u128, at: i64, entries: &[(u8, u8, i64)]) -> Result<(), PayWriteError> {
        let tx = plain_transaction(&self.actor(), self.dref(), eid(id), ts(at), entries, "a note").expect("plain");
        x_pay::post_transaction(&self.actor(), &self.store, &self.keys, times(at), self.dref(), &tx).map(drop)
    }
}

struct Server {
    app: Router,
    api: Arc<Api>,
    flags: Arc<Flags>,
    store: Arc<MemFlagStore>,
}

impl Server {
    async fn call(&self, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// Uploads what `phone` has not sent yet.
    async fn send_ok(&self, phone: &mut Phone) {
        let token = if phone.device == DRIVER_A { T_DRIVER_A } else { T_OWNER_A };
        let body = phone.body();
        let (st, b) = self.call(Method::POST, &uri("records"), token, &body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    async fn notices(&self, token: &[u8]) -> Vec<String> {
        let (st, b) = self.call(Method::GET, &uri("outbox"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
    }

    /// The pay-book projection as a phone fetches it: status and the decoded envelope bytes.
    async fn pay_book(&self, token: &[u8]) -> (StatusCode, Vec<Vec<u8>>) {
        let (st, b) = self.call(Method::GET, &uri("pay-book"), token, "").await;
        if st != StatusCode::OK {
            return (st, Vec::new());
        }
        let v: serde_json::Value = serde_json::from_slice(&b).expect("json");
        let records = v["records"].as_array().expect("records").iter().map(|r| codec::b64_decode(r.as_str().expect("text"), "record", 1 << 20).expect("b64")).collect();
        (st, records)
    }
}

fn uri(tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(A.as_u128()))
}

fn server() -> Server {
    let tokens = vec![(T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }), (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }), (T_DRIVER_B, Caller { household: B, device: DeviceId::from_u128(0xe2), role: Role::Driver })];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let store = Arc::new(MemFlagStore::default());
    let flags = Arc::new(Flags::new(store.clone()).with_records());
    let keys = StaticKeys([(A.as_u128(), [7u8; 32])].into_iter().collect());
    let archive = Arc::new(Archive::new(MemoryBackend::default(), keys, ServerClock(now.clone())));
    let media = Arc::new(Media::new(archive, Arc::new(MemMediaMeta::default()), store.clone(), now.clone()));
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_flags(flags.clone())
        .with_media(media),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags, store }
}

const WAGES_EXPENSE: u8 = 0;
const PAID_OUTSIDE: u8 = 5;
const WAGES_PAYABLE: u8 = 7;
const DEBIT: u8 = 0;
const CREDIT: u8 = 1;

/// A salary-less hourly run of eight approved hours at 100.00 an hour over a 30-day period starting at the test's START.
fn run_input() -> RunInput {
    let period = PayPeriod::new(ts(0), ts(30 * DAY)).expect("period");
    let day = DayRecord { day_start: ts(DAY), approved: Minutes::new(480), class: DayClass::Present, flags: vec![] };
    RunInput {
        household: A,
        handover: HandOver::new(period, vec![day]).expect("handover"),
        rate: Rate::Hourly { per_hour: m(10_000) },
        rewards: Money::ZERO,
        expenses: Money::ZERO,
        terms: vec![],
        deductions: vec![],
        paid: vec![],
        floor: None,
    }
}

/// core_pay_inv_001 (end to end): a transaction posted on the owner phone reaches the driver phone through the server, and both books balance the same (PAY-006, PAY-026); a break in the hash chain is refused on merge and on read, with nothing applied.
#[tokio::test]
async fn core_pay_inv_001() {
    let s = server();
    let mut owner = Phone::owner();
    // Wages accrue, then 20.00 is paid outside the app.
    owner.post(1, 10, &[(WAGES_EXPENSE, DEBIT, 80_000), (WAGES_PAYABLE, CREDIT, 80_000)]).expect("accrual");
    owner.post(2, 20, &[(WAGES_PAYABLE, DEBIT, 20_000), (PAID_OUTSIDE, CREDIT, 20_000)]).expect("payment");
    // The same id posted again is refused, not doubled.
    assert!(owner.post(2, 20, &[(WAGES_PAYABLE, DEBIT, 20_000), (PAID_OUTSIDE, CREDIT, 20_000)]).is_err());
    // A driver device may not post to the book (role rule before signing); an unbalanced transaction is refused.
    let driver = Phone::driver();
    assert!(matches!(driver.post(3, 30, &[(WAGES_EXPENSE, DEBIT, 1), (WAGES_PAYABLE, CREDIT, 1)]), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    assert!(owner.post(4, 30, &[(WAGES_EXPENSE, DEBIT, 5), (WAGES_PAYABLE, CREDIT, 4)]).is_err());
    assert_eq!(owner.last(), 2, "only the two good postings are in the log");
    s.send_ok(&mut owner).await;

    // The driver phone fetches the book and merges it.
    let (st, records) = s.pay_book(T_DRIVER_A).await;
    assert_eq!((st, records.len()), (StatusCode::OK, 2));
    let owner_key = *dev_key(OWNER_A).verifying_key();
    let mut replica = PayReplica::empty(OWNER_A);
    assert_eq!(replica.merge(&records, A, &owner_key).expect("merge"), 2);
    assert_eq!(replica.merge(&records, A, &owner_key).expect("a second merge is a no-op"), 0);
    let d = owner.dref();
    let mine = x_pay::balances(&PayReplica::from_store(&owner.store, OWNER_A).expect("own").book(d).expect("book"), d).expect("balances");
    let theirs = x_pay::balances(&replica.book(d).expect("book"), d).expect("balances");
    assert_eq!(mine, theirs, "both books balance the same");
    // A fresh replica rebuilt from the stored records is the same book (the in-memory replica holds nothing the log does not).
    assert_eq!(PayReplica::from_store(&owner.store, OWNER_A).expect("rebuild").transactions(), replica.transactions());
    // The route serves only the caller's own household: another household's driver is refused, and sees nothing of A's book.
    let (st, _) = s.call(Method::GET, &uri("pay-book"), T_DRIVER_B, "").await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, b) = s.call(Method::GET, &format!("/v1/households/{}/pay-book", codec::id_to_hex(B.as_u128())), T_DRIVER_B, "").await;
    assert_eq!(st, StatusCode::OK);
    assert!(!String::from_utf8_lossy(&b).contains("\"records\":[\""), "household B has no pay-book records of A");
    assert_eq!((mine[&WAGES_PAYABLE], mine[&PAID_OUTSIDE]), (m(60_000), m(-20_000)));

    // A transaction whose `prev` is not the hash of the one before: written straight into the owner's log (a changed app).
    let broken = PayBookTransaction { id: eid(9), sequence: 3, chain_version: 1, prev: [9; 32], entries: vec![(WAGES_EXPENSE, DEBIT, m(5)), (WAGES_PAYABLE, CREDIT, m(5))], at: ts(40) };
    owner.direct(&broken);
    assert!(matches!(PayReplica::from_store(&owner.store, OWNER_A), Err(PayWriteError::ChainBroken { sequence: 3, .. })), "read refuses the break");
    assert!(owner.post(5, 50, &[(WAGES_EXPENSE, DEBIT, 5), (WAGES_PAYABLE, CREDIT, 5)]).is_err(), "no posting on a broken book");
    // Merge: the driver phone gets the old records plus the broken one; the refusal leaves its replica as it was.
    let mut more = records.clone();
    more.push(owner.envelope(3).encode().expect("encode"));
    let before = replica.clone();
    assert!(matches!(replica.merge(&more, A, &owner_key), Err(PayWriteError::ChainBroken { sequence: 3, .. })));
    assert_eq!(replica, before, "nothing applied");
    // The server refuses to serve a broken book, and counts the record the break starts at.
    s.send_ok(&mut owner).await;
    let (st, records) = s.pay_book(T_DRIVER_A).await;
    assert_eq!((st, records.len()), (StatusCode::CONFLICT, 0));
    assert!(s.store.list(A, false).await.expect("list").iter().any(|f| f.kind == "SkippedRecord"), "the break is counted");
}

/// core_pay_inv_002: a pending release posts its entries as book transactions (PAY-009).
#[test]
fn core_pay_inv_002() {
    let owner = Phone::owner();
    let d = owner.dref();
    let mut runs = PayRuns::default();
    let run = runs.run(&run_input()).expect("run").clone();
    let due = run.result.due;
    assert_eq!(due, m(80_000));
    // The run's gross accrues as wages payable; the release then moves the net.
    owner.post(1, 10, &[(WAGES_EXPENSE, DEBIT, due.minor()), (WAGES_PAYABLE, CREDIT, due.minor())]).expect("accrual");
    let (pending, hold) = PendingRelease::reserve(&run).expect("reserve");
    let source = run_id(&run);
    let committed = x_pay::post_release(&owner.actor(), &owner.store, &owner.keys, times(20), d, source, &[hold]).expect("reserve posted");
    assert_eq!(committed.len(), 1);
    let book = |o: &Phone| PayReplica::from_store(&o.store, OWNER_A).expect("chain").book(d).expect("book");
    let bal = |o: &Phone, a: Account| book(o).balance(a).expect("balance");
    assert_eq!((bal(&owner, Account::WagesPayable(d)), bal(&owner, Account::UnallocatedCredit(d))), (Money::ZERO, due), "the hold moved the net out of payable");
    // Paid: the stated moves post and the pending hold clears into the paid-out account.
    let receipt = md_ledger::ports::PaymentReceipt { reference: eid(77) };
    let (_, moves) = pending.pay(receipt);
    x_pay::post_release(&owner.actor(), &owner.store, &owner.keys, times(30), d, receipt.reference, &moves).expect("paid posted");
    assert_eq!((bal(&owner, Account::UnallocatedCredit(d)), bal(&owner, Account::PaidOutside)), (Money::ZERO, m(-80_000)));
    assert_eq!(owner.last(), 3, "accrual, hold and payment are three pay-book records");
    // The same release again is a replay, not a second posting.
    assert!(x_pay::post_release(&owner.actor(), &owner.store, &owner.keys, times(30), d, receipt.reference, &moves).is_err());
    assert_eq!(owner.last(), 3);

    // A void puts the hold back on payable.
    let o2 = Phone::owner();
    o2.post(1, 10, &[(WAGES_EXPENSE, DEBIT, due.minor()), (WAGES_PAYABLE, CREDIT, due.minor())]).expect("accrual");
    let (pending, hold) = PendingRelease::reserve(&run).expect("reserve");
    x_pay::post_release(&o2.actor(), &o2.store, &o2.keys, times(20), d, source, &[hold]).expect("hold");
    let (_, moves) = pending.void();
    x_pay::post_release(&o2.actor(), &o2.store, &o2.keys, times(30), d, receipt.reference, &moves).expect("void");
    assert_eq!((bal(&o2, Account::WagesPayable(d)), bal(&o2, Account::UnallocatedCredit(d))), (due, Money::ZERO));
    // A driver device may not post a release.
    let driver = Phone::driver();
    let (_, hold) = PendingRelease::reserve(&run).expect("reserve");
    assert!(matches!(x_pay::post_release(&driver.actor(), &driver.store, &driver.keys, times(20), d, source, &[hold]), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
}

/// core_pay_inv_003 (end to end): a closed period is archived and fetched back byte-identical from the server (PAY-021, PAY-025).
#[tokio::test]
async fn core_pay_inv_003() {
    let s = server();
    let mut runs = PayRuns::default();
    let run = runs.run(&run_input()).expect("run").clone();
    let period = run.period;
    runs.close(A, period, ts(31 * DAY)).expect("close");
    // Still inside the phone's 90 days: nothing leaves.
    assert!(x_pay::archive_closed(&mut runs, ts(60 * DAY)).expect("archive").is_empty());
    assert_eq!(runs.latest(A, period), Some(&run));
    // Past 90 days after the cut: the period leaves the phone as bytes named by their SHA-256.
    let items = x_pay::archive_closed(&mut runs, ts(130 * DAY)).expect("archive");
    assert_eq!(items.len(), 1);
    assert!(runs.latest(A, period).is_none(), "the runs left the phone");
    let item = &items[0];
    let body = serde_json::to_string(&MediaUploadRequest { kind: "document".to_owned(), bytes: codec::b64_encode(&item.bytes), record_device_id: None, record_seq: None }).expect("json");
    let (st, b) = s.call(Method::POST, &uri("media"), T_OWNER_A, &body).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    let up: MediaUploadResponse = serde_json::from_slice(&b).expect("response");
    assert_eq!(up.content_id, codec::hash_to_hex(&item.id), "the archive names the object by the hash of the bytes");
    // On demand: fetched back from the server, byte for byte, and restored.
    let (st, b) = s.call(Method::GET, &uri(&format!("media/{}", up.content_id)), T_OWNER_A, "").await;
    assert_eq!(st, StatusCode::OK);
    let got: MediaResponse = serde_json::from_slice(&b).expect("response");
    let bytes = codec::b64_decode(&got.bytes, "bytes", 1 << 20).expect("b64");
    assert_eq!(bytes, item.bytes, "byte-identical");
    let restored = x_pay::restore_archived(&mut runs, &item.id, &bytes).expect("restore");
    assert_eq!(restored, item.archived);
    assert_eq!(runs.latest(A, period), Some(&run), "the run is back on the phone as it was");
    // Bytes that do not match their name, or do not decode, are refused.
    assert!(x_pay::restore_archived(&mut runs, &[0; 32], &bytes).is_err());
    assert!(x_pay::decode_archived(&bytes[..bytes.len() - 1]).is_err());
    assert!(x_pay::decode_archived(&[0xff, 0x00]).is_err());
}

/// core_pay_inv_004 (end to end): a pay mismatch on the driver phone becomes a signed event and one owner-visible integrity flag (PAY-038).
#[tokio::test]
async fn core_pay_inv_004() {
    let s = server();
    let mut runs = PayRuns::default();
    let run = runs.run(&run_input()).expect("run").clone();
    let input = run_input().pay_input(&[]).expect("input");
    let mut driver = Phone::driver();
    let id = run_id(&run);
    // The same figure: nothing is written.
    assert!(x_pay::check_pay_run(&driver.actor(), &driver.store, &driver.keys, times(5), id, run.result.due, &input).expect("check").is_none());
    assert_eq!(driver.last(), 0);
    // The owner's device never writes the driver's check.
    let owner = Phone::owner();
    assert!(matches!(x_pay::check_pay_run(&owner.actor(), &owner.store, &owner.keys, times(5), id, m(1), &input), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    // A different figure: a signed mismatch event, uploaded.
    let committed = x_pay::check_pay_run(&driver.actor(), &driver.store, &driver.keys, times(5), id, m(75_000), &input).expect("check").expect("a mismatch");
    assert_eq!(committed.env.household, A);
    s.send_ok(&mut driver).await;
    assert_eq!(s.notices(T_OWNER_A).await, vec!["The pay check on the driver's phone found a different figure than the signed pay run.".to_owned()], "one notice to the owner");
    let flags = s.store.list(A, false).await.expect("list");
    assert_eq!(flags.iter().filter(|f| f.kind == "HardIntegrityFlag").count(), 1, "one integrity flag, raised by the server");
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    // The same finding again (a second pass, a repeated event) does not raise a second flag.
    s.flags.sweep(&s.api).await;
    x_pay::check_pay_run(&driver.actor(), &driver.store, &driver.keys, times(6), id, m(75_000), &input).expect("check again").expect("a mismatch");
    s.send_ok(&mut driver).await;
    assert_eq!(s.store.list(A, false).await.expect("list").iter().filter(|f| f.kind == "HardIntegrityFlag").count(), 1);
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1);
    // A mismatch event signed by the owner device is not the driver's check: skipped and counted, no flag.
    let s2 = server();
    let mut own = Phone::owner();
    own.direct(&md_ledger::x_record_kinds_2::MismatchEvent { run: id, signed: m(1), recomputed: m(2), at: ts(7) });
    s2.send_ok(&mut own).await;
    assert!(s2.notices(T_OWNER_A).await.is_empty());
    assert!(s2.store.list(A, false).await.expect("list").iter().all(|f| f.kind != "HardIntegrityFlag"));
}

/// core_pay_inv_005 (end to end): a statement answer reaches the server signed by the driver, with one digest item for "Not confirmed" (PAY-044).
#[tokio::test]
async fn core_pay_inv_005() {
    let s = server();
    let mut runs = PayRuns::default();
    let run = runs.run(&run_input()).expect("run").clone();
    let statement = Statement::new(&run, vec![], m(0), m(0));
    let mut driver = Phone::driver();
    let (committed, item) = x_pay::answer_statement(&driver.actor(), &driver.store, &driver.keys, times(5), &statement, Answer::NotConfirmed).expect("answer");
    assert_eq!(item.map(|i| (i.household, i.period)), Some((A, run.period)), "the domain says one digest item");
    // The record is signed by the driver's key and names the statement by its digest; a text answer does not exist.
    committed.env.verify(dev_key(DRIVER_A).verifying_key()).expect("signed by the driver device");
    let rec = committed.env.payload_as::<StatementAnswer>().expect("record");
    assert_eq!((rec.confirmed, rec.statement), (false, x_pay::statement_digest(&statement).expect("digest")));
    s.send_ok(&mut driver).await;
    // The owner reads the answer from the household log (it verifies there too), and the digest has one item.
    let (st, b) = s.call(Method::GET, &uri("records"), T_OWNER_A, "").await;
    assert_eq!(st, StatusCode::OK);
    let pulled: PullResponse = serde_json::from_slice(&b).expect("pull");
    let env = Envelope::decode(&codec::b64_decode(&pulled.records[0], "record", 1 << 20).expect("b64")).expect("decode");
    env.verify(dev_key(DRIVER_A).verifying_key()).expect("the stored record verifies");
    assert_eq!(env.payload_as::<StatementAnswer>().expect("answer"), rec);
    assert_eq!(s.flags.counted(Kind::PaymentUnanswered), 1, "one digest item through md-notify's watchdog");
    assert_eq!(s.store.list(A, false).await.expect("list").iter().filter(|f| f.kind == "PaymentUnanswered").count(), 1);
    // The same answer again adds no second item; "Confirmed" adds none; the owner device cannot answer for the driver.
    s.flags.sweep(&s.api).await;
    assert_eq!(s.flags.counted(Kind::PaymentUnanswered), 1);
    let (_, item) = x_pay::answer_statement(&driver.actor(), &driver.store, &driver.keys, times(6), &statement, Answer::Confirmed).expect("confirm");
    assert!(item.is_none());
    s.send_ok(&mut driver).await;
    assert_eq!(s.flags.counted(Kind::PaymentUnanswered), 1, "Confirmed gives no digest item");
    let owner = Phone::owner();
    assert!(matches!(x_pay::answer_statement(&owner.actor(), &owner.store, &owner.keys, times(5), &statement, Answer::NotConfirmed), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
}

/// core_pay_inv_006: a confirmed reward posts a ledger entry, a budget published after its period starts is refused, and a goal above the recorded weekly rate is refused (RWD-06, RWD-07, RWD-08, RWD-20, RWD-22).
#[test]
fn core_pay_inv_006() {
    let owner = Phone::owner();
    let d = owner.dref();
    let (start, end) = (ts(10 * DAY), ts(17 * DAY));
    let publish = |o: &Phone, id: u128, at: i64| x_pay::publish_budget(&o.actor(), &o.store, &o.keys, times(at), eid(id), start, end, m(100_000), m(60_000), vec![(1, 0, 9_000, m(50_000))]);
    // RWD-07: published after its period started: refused, nothing stored. A budget with the cap above the budget is refused too.
    assert!(matches!(publish(&owner, 1, 11 * DAY), Err(PayWriteError::Reward(RewardError::RuleNotApplicable))));
    assert!(matches!(publish(&owner, 1, 10 * DAY), Err(PayWriteError::Reward(RewardError::RuleNotApplicable))), "at the start is already too late");
    assert!(x_pay::publish_budget(&owner.actor(), &owner.store, &owner.keys, times(0), eid(1), start, end, m(10), m(20), vec![]).is_err());
    assert_eq!(owner.last(), 0);
    // No budget stored yet: a reward has none to be taken from.
    let input = |id: u128, amount: i64, events: Vec<EventId>| RewardInput { id: eid(id), goal: None, kind: RewardKind::Goal, amount: m(amount), events, week_close: ts(17 * DAY), flag_window: Minutes::new(2 * 24 * 60) };
    assert!(matches!(x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(12 * DAY), d, &input(40, 100, vec![])), Err(PayWriteError::NoBudget)));
    // Published a day before: stored; a driver device could not publish it.
    let driver = Phone::driver();
    assert!(matches!(x_pay::publish_budget(&driver.actor(), &driver.store, &driver.keys, times(0), eid(1), start, end, m(1), m(1), vec![]), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    publish(&owner, 1, 9 * DAY).expect("published before the period");
    // RWD-06: the confirmed reward is a ledger entry, and a reward record.
    let plan = x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(12 * DAY), d, &input(40, 50_000, vec![eid(100)])).expect("reward");
    let book = PayReplica::from_store(&owner.store, OWNER_A).expect("chain").book(d).expect("book");
    assert_eq!((book.balance(Account::RewardsExpense).expect("bal"), book.balance(Account::WagesPayable(d)).expect("bal")), (m(50_000), m(50_000)));
    assert_eq!(plan.record.amount, m(50_000));
    assert_eq!(plan.record.payable_after, ts(17 * DAY + 2 * DAY), "payable after week close plus the flag window");
    // RWD-08: `fund` runs on the ledger's own spent total: the cap, then the budget.
    assert!(matches!(x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(12 * DAY), d, &input(41, 60_001, vec![])), Err(PayWriteError::Reward(RewardError::OverCap))));
    assert!(matches!(x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(13 * DAY), d, &input(42, 50_001, vec![])), Err(PayWriteError::Reward(RewardError::OverBudget))));
    x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(13 * DAY), d, &input(43, 50_000, vec![])).expect("the budget's last 500.00");
    assert!(matches!(x_pay::post_reward(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), d, &input(44, 1, vec![])), Err(PayWriteError::Reward(RewardError::OverBudget))));
    // RWD-06: a confirmed flag inside the window on the reward's events cancels it, and the ledger entry is reversed.
    let flag = FlagEngine::new(Host::Employer)
        .expect("engine")
        .evaluate(&[Observation::new(FlagKind::NoSelfie, ts(12 * DAY), IntegrityLevel::Unlocked, vec![RecordId::new(DRIVER_A, Seq::new(1))])])
        .expect("flags")
        .remove(0)
        .confirm(OWNER_A, ts(13 * DAY));
    let confirmed = x_pay::confirmed_flag(&flag, eid(100)).expect("link");
    assert_eq!(plan.entry.state_at(ts(14 * DAY), &[confirmed]), RewardState::Cancelled);
    let unrelated = x_pay::confirmed_flag(&flag, eid(999)).expect("link");
    assert!(!x_pay::cancel_reward(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), d, &plan, &[unrelated]).expect("cancel"), "a flag on other events cancels nothing");
    assert!(x_pay::cancel_reward(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), d, &plan, &[confirmed]).expect("cancel"));
    let book = PayReplica::from_store(&owner.store, OWNER_A).expect("chain").book(d).expect("book");
    assert_eq!(book.balance(Account::WagesPayable(d)).expect("bal"), m(50_000), "the cancelled reward is out of what is owed");
    // RWD-20: the day's figure from the ledger; the day follows the shift (it ends at the shift's end), gross and net apart.
    let figure = x_pay::daily_figure(&book, d, ts(11 * DAY), ts(12 * DAY + 3_600_000)).expect("figure");
    assert_eq!(figure, Some(x_pay::DailyFigure { gross: m(50_000), net: m(50_000) }));
    assert_eq!(x_pay::daily_figure(&book, d, ts(11 * DAY), ts(12 * DAY - 1)).expect("figure"), None, "a day with no activity is silent");
    // RWD-22: a goal is proposed and accepted only when the recorded weekly rate reaches it in 3 to 5 weeks.
    let rate = x_pay::recent_rate_per_week(&[80, 90, 100, 100, 110]);
    assert_eq!(rate, 100, "the mean of the last four recorded weeks");
    x_pay::propose_goal(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), 7, 1, 400, rate).expect("4 weeks at 100 a week");
    assert!(x_pay::propose_goal(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), 8, 1, 1_000, rate).is_err(), "10 weeks: above the recorded rate");
    assert!(x_pay::propose_goal(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), 9, 1, 100, rate).is_err(), "1 week: too easy");
    assert!(x_pay::propose_goal(&owner.actor(), &owner.store, &owner.keys, times(14 * DAY), 9, 1, 0, rate).is_err(), "no target");
    let proposed = GoalProposed { goal: 7, metric: 1, target: 400, at: ts(14 * DAY) };
    assert!(x_pay::accept_goal(&driver.actor(), &driver.store, &driver.keys, times(15 * DAY), &proposed, 50).is_err(), "at the driver's own 50 a week it is 8 weeks away");
    let (_, goal) = x_pay::accept_goal(&driver.actor(), &driver.store, &driver.keys, times(15 * DAY), &proposed, 100).expect("accepted");
    assert_eq!((goal.target(), goal.accepted_at()), (400, ts(15 * DAY)));
    assert!(matches!(x_pay::accept_goal(&owner.actor(), &owner.store, &owner.keys, times(15 * DAY), &proposed, 100), Err(PayWriteError::Write(RecordWriteError::RoleRefused { .. }))));
}
