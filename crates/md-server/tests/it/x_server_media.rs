//! Tests of `md-x-server-media` (ADR-004 SRV-05, SRV-06; ADR-009 AD-8; UR-4): photos and documents are stored sealed through
//! md-archive, read back by household members only, and the face-check photo is deleted 30 days after its flag closes (or, with
//! no flag citing it, 30 days after upload). The PostgreSQL test needs `MD_PG_URL` (run with `-- --include-ignored`).

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU64, AtomicUsize, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_archive::objects::{Archive, BackendError, MemoryBackend, ObjectBackend, ObjectId, ObjectKind, StaticKeys, StoredObject};
use md_identity::roles::Role;
use md_records::ports::{Appended, ServerSigner, Store, StoreError};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, PgState, ServerClock, router,
        flags::{FlagStore, MemFlagStore, StoredFlag},
        media::{MAX_MEDIA_BYTES, Media, MemMediaMeta, MIGRATIONS, MediaMeta, migrate_media},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::VerifyingKey;
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_B: DeviceId = DeviceId::from_u128(0xd3);
const DELEGATE_A: DeviceId = DeviceId::from_u128(0xd4);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_B: &[u8] = b"token-owner-b";
const T_DELEGATE_A: &[u8] = b"token-delegate-a";
const START: i64 = 1_700_000_000_000;
const DAY: i64 = 86_400_000;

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
    fn device_key(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async { None })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, _household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async { Vec::new() })
    }
}

/// The storage host the archive writes to, kept visible to the tests: what it holds is what a host would see.
#[derive(Default)]
struct Spy {
    inner: MemoryBackend,
    puts: AtomicUsize,
}

struct SpyBackend(Arc<Spy>);

impl ObjectBackend for SpyBackend {
    async fn put(&self, household: HouseholdId, id: ObjectId, object: StoredObject) -> Result<(), BackendError> {
        self.0.puts.fetch_add(1, Ordering::SeqCst);
        self.0.inner.put(household, id, object).await
    }
    async fn get(&self, household: HouseholdId, id: ObjectId) -> Result<Option<StoredObject>, BackendError> {
        self.0.inner.get(household, id).await
    }
    async fn expired(&self, now: Timestamp) -> Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError> {
        self.0.inner.expired(now).await
    }
    async fn delete(&self, household: HouseholdId, id: ObjectId) -> Result<(), BackendError> {
        self.0.inner.delete(household, id).await
    }
}

struct Server {
    app: Router,
    media: Arc<Media>,
    host: Arc<Spy>,
    flags: Arc<MemFlagStore>,
    meta: Arc<MemMediaMeta>,
    clock: Arc<AtomicI64>,
}

impl Server {
    fn set_day(&self, days: f64) {
        #[allow(clippy::cast_possible_truncation)]
        self.clock.store(START + (days * DAY as f64) as i64, Ordering::SeqCst);
    }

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

    /// Uploads as the household A driver; returns the status and, on success, the content id.
    async fn upload(&self, kind: &str, bytes: &[u8], record: Option<RecordId>) -> (StatusCode, Option<String>) {
        self.upload_as(T_DRIVER_A, A, kind, bytes, record).await
    }

    async fn upload_as(&self, token: &[u8], household: HouseholdId, kind: &str, bytes: &[u8], record: Option<RecordId>) -> (StatusCode, Option<String>) {
        let req = MediaUploadRequest {
            kind: kind.to_owned(),
            bytes: codec::b64_encode(bytes),
            record_device_id: record.map(|r| codec::id_to_hex(r.device().as_u128())),
            record_seq: record.map(|r| r.seq().get()),
        };
        let body = serde_json::to_string(&req).expect("json");
        let (st, b) = self.call(Method::POST, &uri(household, "media"), token, &body).await;
        let id = (st == StatusCode::OK).then(|| serde_json::from_slice::<MediaUploadResponse>(&b).expect("response").content_id);
        (st, id)
    }

    async fn read(&self, token: &[u8], household: HouseholdId, id: &str) -> (StatusCode, Option<Vec<u8>>) {
        let (st, b) = self.call(Method::GET, &uri(household, &format!("media/{id}")), token, "").await;
        let bytes = (st == StatusCode::OK).then(|| codec::b64_decode(&serde_json::from_slice::<MediaResponse>(&b).expect("response").bytes, "bytes", usize::MAX).expect("base64"));
        (st, bytes)
    }

    async fn open_flag(&self, id: u128, cites: RecordId, closed_at_day: Option<f64>) {
        let flag = StoredFlag { id: EventId::from_u128(id), kind: "ChainBreak".to_owned(), driver: DRIVER_A, opened: Timestamp::from_unix_millis(START), closed: None, cites: vec![cites] };
        assert!(self.flags.open(A, flag).await.expect("open"));
        if let Some(d) = closed_at_day {
            #[allow(clippy::cast_possible_truncation)]
            let at = Timestamp::from_unix_millis(START + (d * DAY as f64) as i64);
            assert!(self.flags.close(A, EventId::from_u128(id), at).await.expect("close"));
        }
    }
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

fn rec(n: u128, seq: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(n), Seq::new(seq))
}

fn server() -> Server {
    let tokens = vec![
        (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_OWNER_B, Caller { household: B, device: OWNER_B, role: Role::Owner }),
        (T_DELEGATE_A, Caller { household: A, device: DELEGATE_A, role: Role::Delegate }),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let host = Arc::new(Spy::default());
    let keys = StaticKeys([(A.as_u128(), [7u8; 32]), (B.as_u128(), [8u8; 32])].into_iter().collect());
    let archive = Arc::new(Archive::new(SpyBackend(host.clone()), keys, ServerClock(now.clone())));
    let (flags, meta) = (Arc::new(MemFlagStore::default()), Arc::new(MemMediaMeta::default()));
    let media = Arc::new(Media::new(archive, meta.clone(), flags.clone(), now.clone()));
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_media(media.clone()),
    );
    Server { app: router(api, Arc::new(sessions)), media, host, flags, meta, clock }
}

/// server_media_inv_001: an uploaded photo reaches the archive backend sealed, never as plaintext, and the same bytes sent twice give one object and the same content id.
#[tokio::test]
async fn server_media_inv_001() {
    let s = server();
    let photo = b"PLAINTEXT-SELFIE-BYTES-the-host-must-never-see-these".to_vec();
    let (st, first) = s.upload("selfie", &photo, None).await;
    assert_eq!(st, StatusCode::OK);
    let id = first.expect("content id");
    assert_eq!(id, codec::hash_to_hex(&ObjectId::of(&photo).0), "named by content");
    let stored = s.host.inner.get(A, ObjectId::of(&photo)).await.expect("host").expect("object at the host");
    assert_ne!(stored.sealed, photo);
    assert!(!stored.sealed.windows(16).any(|w| w == &photo[..16]), "no plaintext run in what the host holds");
    let (st, second) = s.upload("selfie", &photo, None).await;
    assert_eq!((st, second), (StatusCode::OK, Some(id)), "the same bytes give the same content id");
    assert_eq!(s.host.puts.load(Ordering::SeqCst), 1, "one object, written once");
}

/// server_media_inv_002: a member of the household reads it back byte-identical, and a caller from another household gets nothing.
#[tokio::test]
async fn server_media_inv_002() {
    let s = server();
    let doc: Vec<u8> = (0..=255u8).cycle().take(70_000).collect();
    let (_, id) = s.upload("document", &doc, None).await;
    let id = id.expect("content id");
    assert_eq!(s.read(T_DRIVER_A, A, &id).await, (StatusCode::OK, Some(doc.clone())));
    assert_eq!(s.read(T_OWNER_A, A, &id).await, (StatusCode::OK, Some(doc.clone())), "byte-identical for the owner too");
    // Another household's owner: 404 on A's path, as for an unknown household (ADR-007 D6), and absent on its own path.
    assert_eq!(s.read(T_OWNER_B, A, &id).await, (StatusCode::NOT_FOUND, None));
    assert_eq!(s.read(T_OWNER_B, B, &id).await, (StatusCode::NOT_FOUND, None));
    // A delegate of the household is not a member for media, and a stranger cannot upload into A.
    assert_eq!(s.read(T_DELEGATE_A, A, &id).await.0, StatusCode::FORBIDDEN);
    assert_eq!(s.upload_as(T_OWNER_B, A, "document", b"x", None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(s.upload_as(T_DELEGATE_A, A, "document", b"x", None).await.0, StatusCode::FORBIDDEN);
    assert_eq!(s.read(T_OWNER_A, A, &"0".repeat(64)).await.0, StatusCode::NOT_FOUND);
    assert_eq!(s.read(T_OWNER_A, A, "not-a-hash").await.0, StatusCode::BAD_REQUEST);
}

/// server_media_inv_003: a face-check photo whose citing flag closed 30 days ago (injected clock) is deleted by the job with exactly one deletion log entry, while one at 29 days, or one cited by an open flag, is kept.
#[tokio::test]
async fn server_media_inv_003() {
    let s = server();
    let (closed_rec, open_rec) = (rec(0xc1, 1), rec(0xc2, 1));
    let (_, closed_photo) = s.upload("face_check_photo", b"face photo of a closed flag", Some(closed_rec)).await;
    let (_, open_photo) = s.upload("face_check_photo", b"face photo of an open flag", Some(open_rec)).await;
    let (closed_photo, open_photo) = (closed_photo.expect("id"), open_photo.expect("id"));
    // The first flag closes on day 5 (so 30 days after the close is day 35, not day 30 after the upload); the second stays open.
    s.open_flag(1, closed_rec, Some(5.0)).await;
    s.open_flag(2, open_rec, None).await;

    s.set_day(5.0 + 29.0);
    assert!(s.media.sweep().await.expect("sweep").is_empty(), "29 days after the close: kept");
    assert_eq!(s.read(T_OWNER_A, A, &closed_photo).await.0, StatusCode::OK);

    s.set_day(5.0 + 30.0);
    let done = s.media.sweep().await.expect("sweep");
    assert_eq!(done.len(), 1, "exactly one deletion log entry");
    assert_eq!((done[0].household, done[0].id, done[0].kind), (A, ObjectId::of(b"face photo of a closed flag"), ObjectKind::FaceCheckPhoto));
    assert_eq!(done[0].at, Timestamp::from_unix_millis(START + 35 * DAY));
    assert_eq!(s.media.deletion_log(), done);
    assert_eq!(s.read(T_OWNER_A, A, &closed_photo).await.0, StatusCode::NOT_FOUND, "object and metadata are gone");
    assert!(s.host.inner.get(A, ObjectId::of(b"face photo of a closed flag")).await.expect("host").is_none());
    assert_eq!(s.meta.kind_of(A, ObjectId::of(b"face photo of a closed flag")).await.expect("meta"), None);

    s.set_day(400.0);
    assert!(s.media.sweep().await.expect("sweep").is_empty(), "a second pass deletes nothing more");
    assert_eq!(s.media.deletion_log().len(), 1);
    assert_eq!(s.read(T_OWNER_A, A, &open_photo).await.0, StatusCode::OK, "cited by an open flag: kept for good");
}

/// server_media_inv_004: a selfie and a document are not deleted by the face-photo job.
#[tokio::test]
async fn server_media_inv_004() {
    let s = server();
    let cited = rec(0xc3, 1);
    let (_, selfie) = s.upload("selfie", b"selfie bytes", None).await;
    let (_, document) = s.upload("document", b"document bytes", None).await;
    let (_, fuel) = s.upload("fuel_photo", b"fuel photo bytes", None).await;
    // Even a flag that cited and closed a record cannot take them: a record link is for face-check photos only.
    s.open_flag(3, cited, Some(1.0)).await;
    assert_eq!(s.upload("selfie", b"linked selfie", Some(cited)).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    s.set_day(2000.0);
    assert!(s.media.sweep().await.expect("sweep").is_empty());
    for id in [selfie, document, fuel] {
        assert_eq!(s.read(T_OWNER_A, A, &id.expect("id")).await.0, StatusCode::OK);
    }
    assert!(s.media.deletion_log().is_empty());
    // The same bytes cannot be re-sent as a face-check photo to make them deletable.
    assert_eq!(s.upload("face_check_photo", b"selfie bytes", None).await.0, StatusCode::CONFLICT);
}

/// server_media_inv_005: an upload over the size limit, or of a kind outside the list, is refused and nothing is stored.
#[tokio::test]
async fn server_media_inv_005() {
    let s = server();
    let big = vec![0x5a; MAX_MEDIA_BYTES + 1];
    assert_eq!(s.upload("document", &big, None).await.0, StatusCode::PAYLOAD_TOO_LARGE);
    for kind in ["trail_day", "pay_record", "", "Selfie", "face_check_photo "] {
        assert_eq!(s.upload(kind, b"some bytes", None).await.0, StatusCode::UNPROCESSABLE_ENTITY, "kind {kind:?}");
    }
    // A malformed record link, an empty file and an unreadable body are refused too.
    assert_eq!(s.upload("face_check_photo", b"", None).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let (st, _) = s.call(Method::POST, &uri(A, "media"), T_DRIVER_A, "{\"kind\":\"selfie\",\"bytes\":\"!!\"}").await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = s.call(Method::POST, &uri(A, "media"), T_DRIVER_A, "{\"kind\":\"face_check_photo\",\"bytes\":\"AAAA\",\"record_seq\":1}").await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(s.host.puts.load(Ordering::SeqCst), 0, "nothing reached the storage host");
    assert!(s.meta.face_photo_households().await.expect("meta").is_empty());
    // The largest allowed file still goes in.
    assert_eq!(s.upload("document", &vec![0x5a; MAX_MEDIA_BYTES], None).await.0, StatusCode::OK);
    assert_eq!(s.host.puts.load(Ordering::SeqCst), 1);
}

/// server_media_inv_006: a face-check photo that no stored flag cites is deleted 30 days after upload with one deletion log entry and kept at 29 days, while one cited by a stored open flag is kept past 30 days.
#[tokio::test]
async fn server_media_inv_006() {
    let s = server();
    let (_, loose) = s.upload("face_check_photo", b"a photo no flag cites", None).await;
    let (_, unmatched) = s.upload("face_check_photo", b"a photo naming a record no flag cites", Some(rec(0xc4, 9))).await;
    let (_, held) = s.upload("face_check_photo", b"a photo held by an open flag", Some(rec(0xc5, 2))).await;
    s.open_flag(5, rec(0xc5, 2), None).await;

    s.set_day(29.0);
    assert!(s.media.sweep().await.expect("sweep").is_empty(), "29 days after upload: kept");
    s.set_day(30.0);
    let done = s.media.sweep().await.expect("sweep");
    assert_eq!(done.len(), 2, "the two uncited photos, one entry each");
    let ids: Vec<ObjectId> = done.iter().map(|d| d.id).collect();
    assert!(ids.contains(&ObjectId::of(b"a photo no flag cites")) && ids.contains(&ObjectId::of(b"a photo naming a record no flag cites")));
    assert_eq!(s.media.deletion_log().len(), 2);
    for id in [loose, unmatched] {
        assert_eq!(s.read(T_OWNER_A, A, &id.expect("id")).await.0, StatusCode::NOT_FOUND);
    }
    s.set_day(90.0);
    assert!(s.media.sweep().await.expect("sweep").is_empty());
    assert_eq!(s.read(T_OWNER_A, A, &held.expect("id")).await.0, StatusCode::OK, "cited by a stored open flag: kept past 30 days");
}

/// The PostgreSQL side of media: migration 5000 is in md-archive's range with RLS forced, metadata is per household, and the job deletes through the database.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_media_pg() {
    static N: AtomicU64 = AtomicU64::new(0);
    let fresh = || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
    };
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    migrate_media(&pool).await.expect("migrate media");
    let range = md_wire::pg_migrations::RANGES.iter().find(|r| r.area == "md-archive").expect("range");
    assert_eq!(usize::try_from(range.used).expect("small"), MIGRATIONS.len());
    assert_eq!(MIGRATIONS.last().map(|m| m.0), Some(5000));
    let (client, conn) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await.expect("connect");
    let driver = tokio::spawn(conn);
    let row = client.query_one("SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = 'md_server_media' AND relkind = 'r'", &[]).await.expect("table");
    assert!(row.get::<_, bool>(0) && row.get::<_, bool>(1), "ENABLE and FORCE row level security");
    let policy = client.query_opt("SELECT 1 FROM pg_policies WHERE tablename = 'md_server_media' AND policyname = 'household_isolation'", &[]).await.expect("policy");
    assert!(policy.is_some(), "the household_isolation policy");
    driver.abort();

    let state = Arc::new(PgState::new(PgStore::new(pool)));
    let (mine, other) = (HouseholdId::from_u128(fresh()), HouseholdId::from_u128(fresh()));
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let keys = StaticKeys([(mine.as_u128(), [1u8; 32]), (other.as_u128(), [2u8; 32])].into_iter().collect());
    let host = Arc::new(Spy::default());
    let archive = Arc::new(Archive::new(SpyBackend(host.clone()), keys, ServerClock(now.clone())));
    let media = Media::new(archive, state.clone(), state.clone(), now);

    let (cited, uncited) = (rec(fresh(), 4), rec(fresh(), 5));
    let photo = media.put(mine, ObjectKind::FaceCheckPhoto, Some(cited), b"pg face photo of a closed flag").await.expect("put");
    let loose = media.put(mine, ObjectKind::FaceCheckPhoto, Some(uncited), b"pg face photo no flag cites").await.expect("put");
    let selfie = media.put(mine, ObjectKind::Selfie, None, b"pg selfie").await.expect("put");
    assert_eq!(media.put(mine, ObjectKind::Selfie, None, b"pg selfie").await.expect("again"), selfie, "the same bytes, one row");
    assert!(media.put(mine, ObjectKind::Document, None, b"pg selfie").await.is_err(), "no relabelling");
    // Another household sees none of it, through the metadata or the read.
    assert_eq!(state.kind_of(other, photo).await.expect("kind"), None);
    assert!(media.get(other, photo).await.expect("get").is_none());
    assert_eq!(media.get(mine, selfie).await.expect("get"), Some((ObjectKind::Selfie, b"pg selfie".to_vec())));
    assert_eq!(state.face_photos(mine).await.expect("rows").len(), 2);
    assert!(state.face_photos(other).await.expect("rows").is_empty());
    assert!(state.face_photo_households().await.expect("households").contains(&mine));

    let flag = StoredFlag { id: EventId::from_u128(fresh()), kind: "ChainBreak".to_owned(), driver: DRIVER_A, opened: Timestamp::from_unix_millis(START), closed: None, cites: vec![cited] };
    let id = flag.id;
    assert!(state.open(mine, flag).await.expect("open"));
    assert!(state.close(mine, id, Timestamp::from_unix_millis(START + 5 * DAY)).await.expect("close"));
    clock.store(START + 34 * DAY, Ordering::SeqCst);
    let done: Vec<ObjectId> = media.sweep().await.expect("sweep").into_iter().filter(|d| d.household == mine).map(|d| d.id).collect();
    assert_eq!(done, vec![loose], "day 34: only the uncited photo (30 days after upload) goes");
    clock.store(START + 35 * DAY, Ordering::SeqCst);
    let done: Vec<ObjectId> = media.sweep().await.expect("sweep").into_iter().filter(|d| d.household == mine).map(|d| d.id).collect();
    assert_eq!(done, vec![photo], "day 35: 30 days after the close");
    assert!(media.get(mine, photo).await.expect("get").is_none());
    assert!(media.get(mine, selfie).await.expect("get").is_some(), "the selfie stays");
    assert_eq!(state.face_photos(mine).await.expect("rows").len(), 0);
}
