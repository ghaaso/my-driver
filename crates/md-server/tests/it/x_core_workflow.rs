//! Owner unit: md-x-core-workflow. Tests of md-core's workflow functions (templates, instances, answers, errands), the server's
//! workflow reader and errand refusal, and the one geofence. An end-to-end test calls the md-core function as the phone app does,
//! uploads the signed record with `UploadRequest` to the running router and checks what the server shows. The md-ffi test of
//! core_workflow_inv_005 is in crates/md-ffi/tests/it/x_core_workflow.rs (md-server does not depend on md-ffi).

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use jiff::civil::{Time, date};
use md_attendance::{
    geofence::{MAX_CONFIDENT_ACCURACY_M, TEST_VECTORS, Verdict, verdict_by_distance},
    leave::LeaveBook,
    rules::RuleBook,
};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_records::{Actor, DeviceRole},
    x_workflow::{self as xw, WorkflowBook, WorkflowConfig, WorkflowError},
};
use md_identity::roles::Role;
use md_integrity::geofence as integrity;
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, router},
    signing::Ed25519Signer,
};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    thresholds::THRESHOLDS,
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use md_workflow::{
    errands::{ErrandState, Reason},
    instances::Answer,
    templates::{Binding, PausePoint, Step, StepKind, TemplateDraft},
    x_record_kinds::ErrandTransition,
};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OTHER_B: &[u8] = b"token-driver-b";
/// 2023-11-14 22:13:20 UTC, which is 03:13 on 2023-11-15 in Asia/Karachi: before that day's 08:00 window.
const START: i64 = 1_700_000_000_000;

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
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.0.iter().find(|(_, c)| c.household == household && c.device == device).map(|(_, c)| c.role) })
    }
}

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

fn cfg() -> WorkflowConfig {
    WorkflowConfig { zone: "Asia/Karachi".to_owned(), at: Time::new(8, 0, 0, 0).expect("time"), horizon_days: 3 }
}

/// One phone: its device key, its local log (the real md-core store, with both devices' keys registered), its workflow book and how many records it sent.
struct Phone {
    house: HouseholdId,
    device: DeviceId,
    role: DeviceRole,
    keys: Keys,
    store: HouseholdStore<MemStore>,
    book: WorkflowBook,
    sent: u64,
}

impl Phone {
    fn new(device: DeviceId, role: DeviceRole) -> Self {
        Self::in_house(A, (OWNER_A, DRIVER_A), device, role)
    }

    /// A phone of household `house` whose owner and driver devices are `(owner, driver)`.
    fn in_house(house: HouseholdId, (owner, driver): (DeviceId, DeviceId), device: DeviceId, role: DeviceRole) -> Self {
        let mut store = HouseholdStore::new(MemStore::default(), house);
        let mut book = WorkflowBook::new(cfg());
        for (d, r) in [(owner, DeviceRole::Owner), (driver, DeviceRole::Driver)] {
            store.register_device(d, *dev_key(d).verifying_key());
            book.set_role(d, r);
        }
        Self { house, device, role, keys: Keys(dev_key(device)), store, book, sent: 0 }
    }

    fn driver() -> Self {
        Self::new(DRIVER_A, DeviceRole::Driver)
    }

    fn owner() -> Self {
        Self::new(OWNER_A, DeviceRole::Owner)
    }

    fn actor(&self) -> Actor {
        Actor { role: self.role, device: self.device, household: self.house, author: AuthorId(1), key: KeyId(1), rule_version: 1 }
    }

    fn last(&self) -> u64 {
        self.store.store().last_seq(self.device).expect("last").map_or(0, Seq::get)
    }

    fn envelope(&self, seq: u64) -> Envelope {
        let bytes = self.store.store().get(RecordId::new(self.device, Seq::new(seq))).expect("get").expect("the record is in the log");
        Envelope::decode(&bytes).expect("decode")
    }

    /// The JSON body that uploads everything not yet sent.
    fn body(&mut self) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        self.sent = to;
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }

    /// A signed errand record written below md-core (a changed app that skips the rule), applied to this phone's log only.
    fn forged_errand(&self, errand: EventId, state: u8) -> Vec<u8> {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let kind = ErrandTransition { errand, state, reason: None, at: ts(30) };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(last + 1)), lamport, prev, self.house, AuthorId(1), KeyId(1), 1, times(30), None, None, &kind).expect("envelope");
        env.signature = self.keys.sign(&env.signing_bytes().expect("bytes"), false).expect("sign");
        env.encode().expect("encode")
    }
}

struct Server {
    app: Router,
    house: HouseholdId,
    owner_token: Vec<u8>,
    driver_token: Vec<u8>,
}

impl Server {
    fn new() -> Self {
        let tokens = vec![
            (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
            (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
            (T_OTHER_B, Caller { household: HouseholdId::from_u128(0xb), device: DeviceId::from_u128(0xd9), role: Role::Driver }),
        ];
        let mut sessions = Sessions::default();
        for (t, c) in &tokens {
            sessions.insert(t, Session { household: c.household });
        }
        let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(START));
        let api = Arc::new(Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        ));
        Self { app: router(api, Arc::new(sessions)), house: A, owner_token: T_OWNER_A.to_vec(), driver_token: T_DRIVER_A.to_vec() }
    }

    async fn call(&self, method: Method, tail: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(self.house.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// Uploads what `phone` has not sent yet.
    async fn send(&self, phone: &mut Phone) -> StatusCode {
        let body = phone.body();
        self.call(Method::POST, "records", self.token(phone.role), &body).await.0
    }

    fn token(&self, role: DeviceRole) -> &[u8] {
        if role == DeviceRole::Driver { self.driver_token.as_slice() } else { self.owner_token.as_slice() }
    }

    async fn send_ok(&self, phone: &mut Phone) {
        assert_eq!(self.send(phone).await, StatusCode::OK);
    }

    /// The owner's view of the household's workflow.
    async fn view(&self) -> serde_json::Value {
        let (st, b) = self.call(Method::GET, "workflow", &self.owner_token.clone(), "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice(&b).expect("json")
    }

    /// What the driver's phone gets to merge: the signed template and errand records.
    async fn driver_records(&self) -> Vec<Vec<u8>> {
        let (st, b) = self.call(Method::GET, "workflow", &self.driver_token.clone(), "").await;
        assert_eq!(st, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_slice(&b).expect("json");
        v["records"].as_array().expect("records").iter().map(|r| codec::b64_decode(r.as_str().expect("text"), "record", 1 << 20).expect("b64")).collect()
    }

    async fn log_size(&self) -> u64 {
        let (st, b) = self.call(Method::GET, "tree-head", &self.owner_token.clone(), "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<TreeHeadDto>(&b).expect("head").size
    }
}

/// A two-step checklist: a check and a time. Its binding is dropped by the record (templates run daily, see x_workflow.rs).
fn morning() -> TemplateDraft {
    TemplateDraft {
        name: "Morning vehicle check".to_owned(),
        steps: vec![Step::new("Lights work", StepKind::Check, true), Step::new("Time of start", StepKind::Time, true)],
        binding: Binding::PausePoint(PausePoint::DutyStart),
    }
}

fn publish(owner: &mut Phone) {
    let a = owner.actor();
    xw::publish_template(&a, &owner.store, &owner.keys, times(1), &mut owner.book, eid(0x71), &morning(), ts(1)).expect("publish");
}

/// The driver phone gets the owner's records from the server and merges them.
async fn sync_driver(s: &Server, drv: &mut Phone) {
    for bytes in s.driver_records().await {
        if let Err(e) = drv.book.merge(&drv.store, &bytes) {
            // A record already merged is a repeat, not a refusal worth failing on.
            assert!(matches!(e, WorkflowError::TemplateVersion { .. } | WorkflowError::NotRequested | WorkflowError::Transition(_)), "{e}");
        }
    }
}

/// core_workflow_inv_001 (end to end): a template published on the owner phone reaches the driver phone by sync, today's instances are materialised there, and the driver's answers and finish reach the owner through the server (WF-01, WF-21).
#[tokio::test]
async fn core_workflow_inv_001() {
    let s = Server::new();
    let mut owner = Phone::owner();
    publish(&mut owner);
    s.send_ok(&mut owner).await;

    let mut drv = Phone::driver();
    sync_driver(&s, &mut drv).await;
    let made = drv.book.materialise(ts(2), &LeaveBook::default(), &RuleBook::default()).expect("materialise");
    assert_eq!(made.len(), 3, "the horizon is three days: 15, 16 and 17 November");
    let first = *made.iter().min_by_key(|i| drv.book.instance(**i).and_then(|x| x.date)).expect("one");
    assert_eq!(drv.book.instance(first).and_then(|i| i.date), Some(date(2023, 11, 15)));

    let a = drv.actor();
    xw::instance_answer(&a, &drv.store, &drv.keys, times(5), &mut drv.book, first, 0, &Answer::Check(true), ts(5)).expect("answer 0");
    xw::instance_answer(&a, &drv.store, &drv.keys, times(6), &mut drv.book, first, 1, &Answer::Time(ts(6)), ts(6)).expect("answer 1");
    let (_, gaps) = xw::instance_finished(&a, &drv.store, &drv.keys, times(7), &mut drv.book, first, ts(7)).expect("finish");
    assert!(gaps.is_empty());
    s.send_ok(&mut drv).await;

    let v = s.view().await;
    let hex = codec::id_to_hex(first.as_u128());
    assert_eq!(v["templates"].as_array().expect("t").len(), 1);
    let answers: Vec<_> = v["answers"].as_array().expect("a").iter().map(|x| (x["instance"].as_str().unwrap().to_owned(), x["step"].as_u64().unwrap(), x["kind"].as_u64().unwrap(), x["value"].as_i64().unwrap())).collect();
    assert_eq!(answers, vec![(hex.clone(), 0, 0, 1), (hex.clone(), 1, 4, ts(6).unix_millis())]);
    assert_eq!(v["finished"][0]["instance"], hex.as_str());
    assert_eq!(v["finished"][0]["status"], 0);
    assert_eq!(v["skipped"], 0);
    // The owner device may not answer, and a driver may not publish: refused before signing.
    let mut o = Phone::owner();
    assert!(matches!(xw::publish_template(&drv.actor(), &drv.store, &drv.keys, times(9), &mut drv.book, eid(0x72), &morning(), ts(9)), Err(WorkflowError::RoleRefused { .. })));
    assert!(matches!(xw::instance_answer(&o.actor(), &o.store, &o.keys, times(9), &mut o.book, first, 0, &Answer::Check(true), ts(9)), Err(WorkflowError::RoleRefused { .. })));
}

/// core_workflow_inv_002: an approved leave day creates no duty-bound instance (WF-15).
#[test]
fn core_workflow_inv_002() {
    let mut owner = Phone::owner();
    publish(&mut owner);
    let mut drv = Phone::driver();
    let bytes = owner.store.store().get(RecordId::new(OWNER_A, Seq::new(1))).expect("get").expect("record");
    drv.book.merge(&drv.store, &bytes).expect("merge");

    let mut leave = LeaveBook::default();
    let requested = leave.request(date(2023, 11, 15), date(2023, 11, 15)).expect("request");
    let made = drv.book.materialise(ts(2), &leave, &RuleBook::default()).expect("materialise");
    let days = |ids: &[EventId], b: &WorkflowBook| ids.iter().filter_map(|i| b.instance(*i).and_then(|x| x.date)).collect::<Vec<_>>();
    assert!(days(&made, &drv.book).contains(&date(2023, 11, 15)), "a leave request that is not approved suppresses nothing");

    let mut drv2 = Phone::driver();
    drv2.book.merge(&drv2.store, &bytes).expect("merge");
    leave.approve(requested).expect("approve");
    let made = drv2.book.materialise(ts(2), &leave, &RuleBook::default()).expect("materialise");
    let mut got = days(&made, &drv2.book);
    got.sort();
    assert_eq!(got, vec![date(2023, 11, 16), date(2023, 11, 17)], "no instance on the approved leave day");
}

/// core_workflow_inv_003 (end to end): an errand transition that replay refuses is refused on merge on the server and on the phone, and nothing changes (WF-22).
#[tokio::test]
async fn core_workflow_inv_003() {
    let s = Server::new();
    let (mut owner, mut drv) = (Phone::owner(), Phone::driver());
    let errand = eid(0xE1);
    let oa = owner.actor();
    xw::errand_transition(&oa, &owner.store, &owner.keys, times(1), &mut owner.book, errand, ErrandState::Requested, None, ts(1)).expect("requested");
    s.send_ok(&mut owner).await;
    sync_driver(&s, &mut drv).await;
    let da = drv.actor();
    for (n, to) in [(2, ErrandState::Accepted), (3, ErrandState::EnRoute)] {
        xw::errand_transition(&da, &drv.store, &drv.keys, times(n), &mut drv.book, errand, to, None, ts(n)).expect("move");
    }
    s.send_ok(&mut drv).await;
    assert_eq!(s.view().await["errands"][0]["state"], 2, "en route");
    let size = s.log_size().await;

    // On the driver phone: en route to done is refused before anything is signed.
    let last = drv.last();
    let e = xw::errand_transition(&da, &drv.store, &drv.keys, times(4), &mut drv.book, errand, ErrandState::Done, None, ts(4));
    assert!(matches!(e, Err(WorkflowError::Transition(_))), "{e:?}");
    assert_eq!((drv.last(), drv.book.errand_state(errand)), (last, Some(ErrandState::EnRoute)));
    // Waiting needs a reason from the list; with one and the wrong state it is refused too.
    let e = xw::errand_transition(&da, &drv.store, &drv.keys, times(4), &mut drv.book, errand, ErrandState::Waiting, Some(Reason::QueueOrCrowd), ts(4));
    assert!(matches!(e, Err(WorkflowError::Transition(_))), "{e:?}");

    // A changed app skips that rule and signs the move: the server refuses the upload and stores nothing.
    let forged = drv.forged_errand(errand, 5);
    drv.store.apply(&forged).expect("the changed app's own log takes it");
    assert_eq!(s.send(&mut drv).await, StatusCode::CONFLICT);
    assert_eq!(s.log_size().await, size, "nothing was stored");
    let v = s.view().await;
    assert_eq!((&v["errands"][0]["state"], &v["skipped"]), (&serde_json::json!(2), &serde_json::json!(0)));

    // The owner phone refuses the same record on merge: it is not in the owner's log and the book is unchanged.
    let mut o2 = Phone::owner();
    for n in 1..=3 {
        let b = if n == 1 { owner.store.store().get(RecordId::new(OWNER_A, Seq::new(1))).unwrap().unwrap() } else { drv.store.store().get(RecordId::new(DRIVER_A, Seq::new(n - 1))).unwrap().unwrap() };
        o2.book.merge(&o2.store, &b).expect("good record");
    }
    let id = RecordId::new(DRIVER_A, Seq::new(3));
    assert!(matches!(o2.book.merge(&o2.store, &forged), Err(WorkflowError::Transition(_))));
    assert!(o2.store.store().get(id).expect("get").is_none(), "not stored");
    assert_eq!(o2.book.errand_state(errand), Some(ErrandState::EnRoute));
}

/// core_workflow_inv_004: the shared geofence vectors pass against md-attendance's geofence, which md-integrity calls, with one 100 m constant (INT-21, WF-27).
#[test]
fn core_workflow_inv_004() {
    for &(cm, acc, radius, want) in TEST_VECTORS {
        assert_eq!(verdict_by_distance(cm as f64 / 100.0, acc, radius), want, "attendance vector {cm} {acc} {radius}");
        // md-integrity's `judge` runs the same rule on a fix `cm` centimetres north of the centre (one e7 degree of latitude is 1.11195 cm).
        let at = |lat_e7: i32| LatLon::new(Latitude::from_e7(lat_e7).expect("lat"), Longitude::from_e7(0).expect("lon"));
        let fix = integrity::Fix { point: at((cm as f64 / 1.111_95).round() as i32), accuracy: (acc > 0).then(|| Metres::new(acc)), mock: false, at: ts(0) };
        let fence = integrity::Fence { center: at(0), radius: Metres::new(radius) };
        let got = integrity::judge(&fix, &fence);
        // Rounding of the e7 grid (about 1 cm) can move a vector that sits exactly on a boundary by one step, never across two.
        let boundary = matches!(cm, 9_000 | 9_001 | 11_000 | 11_001);
        assert!(got == want || boundary && got != if want == Verdict::Inside { Verdict::Outside } else { Verdict::Inside }, "integrity vector {cm} {acc} {radius}: {got:?}");
    }
    assert_eq!(integrity::TEST_VECTORS, TEST_VECTORS, "md-integrity has no copy of the vectors");
    // One constant: the table in md-types; md-attendance's limit, the arrival gate, and the template place step all read it.
    assert_eq!(MAX_CONFIDENT_ACCURACY_M, THRESHOLDS.arrival_accuracy_max.get());
    assert_eq!(MAX_CONFIDENT_ACCURACY_M, 100);
    assert!(THRESHOLDS.arrival_gate_warns(Metres::new(MAX_CONFIDENT_ACCURACY_M), Metres::new(THRESHOLDS.arrival_distance_min.get() + 1)));
    assert!(!THRESHOLDS.arrival_gate_warns(Metres::new(MAX_CONFIDENT_ACCURACY_M + 1), Metres::new(10_000)));
    let place = md_workflow::x_record_kinds::TemplatePublished { template: eid(1), version: 1, title: "t".to_owned(), steps: vec![(3, "where".to_owned())], at: ts(0) };
    let draft = xw::template_from_record(&place, Binding::PausePoint(PausePoint::DutyStart)).expect("draft");
    assert_eq!(draft.steps[0].kind, StepKind::Place { accuracy_m: THRESHOLDS.arrival_accuracy_max.get() });
}

/// The conversions between domain values and record kinds are one function each way and round-trip.
#[test]
fn core_workflow_round_trips() {
    let draft = TemplateDraft {
        name: "Round".to_owned(),
        steps: (0..6u8).map(|k| xw::template_from_record(&md_workflow::x_record_kinds::TemplatePublished { template: eid(1), version: 1, title: "t".to_owned(), steps: vec![(k, format!("s{k}"))], at: ts(0) }, Binding::PausePoint(PausePoint::DutyEnd)).expect("draft").steps.remove(0)).collect(),
        binding: Binding::PausePoint(PausePoint::DutyEnd),
    };
    let rec = xw::template_to_record(eid(9), 2, &draft, ts(3));
    let back = xw::template_from_record(&rec, draft.binding.clone()).expect("back");
    assert_eq!(back, draft);
    assert_eq!(xw::template_to_record(eid(9), 2, &back, ts(3)), rec);
    for a in [Answer::Check(true), Answer::Choice(1), Answer::Number(-4), Answer::Place { accuracy_m: 30 }, Answer::Time(ts(5))] {
        let r = xw::answer_to_record(eid(4), 2, &a, ts(6));
        assert_eq!(xw::answer_from_record(&r).expect("answer"), a);
    }
    for (i, state) in [ErrandState::Requested, ErrandState::Waiting, ErrandState::Abandoned, ErrandState::Cancelled].into_iter().enumerate() {
        let reason = matches!(state, ErrandState::Waiting | ErrandState::Abandoned).then_some(Reason::Other);
        let e = md_workflow::errands::Errand { id: md_workflow::errands::ErrandId::from_u128(7), state, reason, updated_at: ts(i64::try_from(i).unwrap()) };
        let r = xw::errand_to_record(eid(7), &e);
        assert_eq!(xw::errand_from_record(&r).expect("errand"), (eid(7), e));
    }
}

/// The same flow as `core_workflow_inv_001` and `core_workflow_inv_003` over PostgreSQL (`MD_PG_URL`): a template and an answer go up and the owner reads them; an errand move replay refuses is refused with a 409 and nothing stored.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn core_workflow_pg() {
    use md_server::routes::{PgDirectory, PgState};
    use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 4).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let house = HouseholdId::from_u128((nanos << 8) | (1 << 127));
    let (owner_d, driver_d) = (DeviceId::from_u128((nanos << 8) | (1 << 127) | 1), DeviceId::from_u128((nanos << 8) | (1 << 127) | 2));
    let mut sessions = Sessions::default();
    let mut tokens = Vec::new();
    for (d, name) in [(owner_d, "owner"), (driver_d, "driver")] {
        let mut t = [0u8; 32];
        getrandom::fill(&mut t).expect("os random");
        let t: Vec<u8> = t.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect();
        store.enrol_device(house, d, name, &Keys(dev_key(d)).public_key().expect("public key")).await.expect("enrol");
        dir.issue_token(house, d, &t).await.expect("token");
        sessions.insert(&t, Session { household: house });
        tokens.push(t);
    }
    let api = Arc::new(Api::with_state(
        Arc::new(dir),
        Arc::new(PgState::new(store)),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| ts(0)),
        "1.0.0",
    ));
    let s = Server { app: router(api, Arc::new(sessions)), house, owner_token: tokens[0].clone(), driver_token: tokens[1].clone() };
    let ids = (owner_d, driver_d);
    let mut owner = Phone::in_house(house, ids, owner_d, DeviceRole::Owner);
    let mut drv = Phone::in_house(house, ids, driver_d, DeviceRole::Driver);
    publish(&mut owner);
    let oa = owner.actor();
    xw::errand_transition(&oa, &owner.store, &owner.keys, times(2), &mut owner.book, eid(0xE1), ErrandState::Requested, None, ts(2)).expect("requested");
    s.send_ok(&mut owner).await;
    sync_driver(&s, &mut drv).await;
    let made = drv.book.materialise(ts(3), &LeaveBook::default(), &RuleBook::default()).expect("materialise");
    let da = drv.actor();
    xw::instance_answer(&da, &drv.store, &drv.keys, times(5), &mut drv.book, made[0], 0, &Answer::Check(true), ts(5)).expect("answer");
    xw::errand_transition(&da, &drv.store, &drv.keys, times(6), &mut drv.book, eid(0xE1), ErrandState::Accepted, None, ts(6)).expect("accepted");
    s.send_ok(&mut drv).await;
    let v = s.view().await;
    assert_eq!((v["templates"].as_array().map(Vec::len), v["answers"].as_array().map(Vec::len), &v["errands"][0]["state"]), (Some(1), Some(1), &serde_json::json!(1)));
    let size = s.log_size().await;
    let forged = drv.forged_errand(eid(0xE1), 5);
    drv.store.apply(&forged).expect("own log");
    assert_eq!(s.send(&mut drv).await, StatusCode::CONFLICT);
    assert_eq!(s.log_size().await, size);
}

/// A caller of another household is refused by the workflow read route (a driver device of household B asking for household A).
#[tokio::test]
async fn core_workflow_other_household_refused() {
    let s = Server::new();
    let (st, _) = s.call(Method::GET, "workflow", T_OTHER_B, "").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
