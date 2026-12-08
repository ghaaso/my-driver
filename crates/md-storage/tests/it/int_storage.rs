//! Owner units: md-x-int-storage (001, 003) and md-x-int-storage-fix (002, 004). Tests int_storage_001 to 004 (INTEGRATION-PLAN sections 9 and 16).

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use md_archive::objects::{Archive, ArchiveError, HttpBackend, ObjectBackend, ObjectId, ObjectKind, StaticKeys};
use md_core::ports::{Clock, ClockError};
use md_storage::{Config, ConfigError, Store, router};
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const HH: &str = "0123456789abcdef0123456789abcdef";
const HH_NUM: u128 = 0x0123_4567_89ab_cdef_0123_4567_89ab_cdef;

/// A scratch folder that is removed at the end of the test.
struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!("md-storage-it-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sha_hex(bytes: &[u8]) -> String {
    let d: [u8; 32] = Sha256::digest(bytes).into();
    hex::encode(d)
}

async fn app(root: &Path) -> Router {
    router(Arc::new(Store::open(root).await.unwrap()))
}

async fn call(app: &Router, method: &str, uri: &str, headers: &[(&str, &str)], body: &[u8]) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let resp = app.clone().oneshot(req.body(Body::from(body.to_vec())).unwrap()).await.unwrap();
    let (parts, body) = resp.into_parts();
    (parts.status, parts.headers, body.collect().await.unwrap().to_bytes().to_vec())
}

fn header<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(name).map(|v| v.to_str().unwrap())
}

/// Every file under `dir`, recursively.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files(&path));
        } else {
            out.push(path);
        }
    }
    out.sort();
    out
}

const META: [(&str, &str); 3] = [("x-kind", "3"), ("x-created", "1700000000000"), ("x-delete-after", "1700086400000")];

/// int_storage_001: PUT then GET returns the bytes and the three headers; DELETE then GET is 404; the data is on disk.
#[tokio::test]
async fn int_storage_001() {
    let tmp = Tmp::new();
    let root = tmp.0.join("store");
    let a = app(&root).await;
    let body = b"a fuel receipt photo".to_vec();
    let id = sha_hex(&body);
    let uri = format!("/objects/{HH}/{id}");

    assert_eq!(call(&a, "GET", &uri, &[], b"").await.0, StatusCode::NOT_FOUND, "unknown object");
    let (status, _, _) = call(&a, "PUT", &uri, &META, &body).await;
    assert_eq!(status, StatusCode::OK);

    let (status, h, got) = call(&a, "GET", &uri, &[], b"").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got, body);
    assert_eq!(header(&h, "x-kind"), Some("3"));
    assert_eq!(header(&h, "x-created"), Some("1700000000000"));
    assert_eq!(header(&h, "x-delete-after"), Some("1700086400000"));

    // The same name in upper case is the same object.
    let (status, _, got) = call(&a, "GET", &format!("/objects/{}/{}", HH.to_uppercase(), id.to_uppercase()), &[], b"").await;
    assert_eq!((status, got), (StatusCode::OK, body.clone()));

    // On disk, under --dir only, and a second service on the same folder sees it (it is not held in memory).
    assert_eq!(files(&root).len(), 1);
    let b = app(&root).await;
    assert_eq!(call(&b, "GET", &uri, &[], b"").await.2, body);

    // An object without a deadline comes back without the header; a repeated PUT replaces the metadata.
    let (status, _, _) = call(&a, "PUT", &uri, &[("x-kind", "5"), ("x-created", "42")], &body).await;
    assert_eq!(status, StatusCode::OK);
    let (_, h, got) = call(&a, "GET", &uri, &[], b"").await;
    assert_eq!((header(&h, "x-kind"), header(&h, "x-created"), header(&h, "x-delete-after")), (Some("5"), Some("42"), None));
    assert_eq!(got, body);
    assert_eq!(files(&root).len(), 1, "no temporary file is left behind");

    // An empty object is an object.
    let empty = sha_hex(b"");
    assert_eq!(call(&a, "PUT", &format!("/objects/{HH}/{empty}"), &META, b"").await.0, StatusCode::OK);
    let (status, _, got) = call(&a, "GET", &format!("/objects/{HH}/{empty}"), &[], b"").await;
    assert_eq!((status, got.len()), (StatusCode::OK, 0));

    assert_eq!(call(&a, "DELETE", &uri, &[], b"").await.0, StatusCode::OK);
    assert_eq!(call(&a, "GET", &uri, &[], b"").await.0, StatusCode::NOT_FOUND);
    assert_eq!(call(&a, "DELETE", &uri, &[], b"").await.0, StatusCode::NOT_FOUND, "deleting what is gone is a 404");
    assert_eq!(files(&root).len(), 1, "only the empty object is left");
}

/// int_storage_002: the id is an opaque key, so a body that does not hash to it is stored under it as sent; a non-hex household or
/// id is 400 or 404 and nothing is written outside --dir; bad metadata headers are 400.
#[tokio::test]
async fn int_storage_002() {
    let tmp = Tmp::new();
    let root = tmp.0.join("store");
    std::fs::write(tmp.0.join("sentinel.txt"), b"untouched").unwrap();
    let a = app(&root).await;

    let body = b"the real bytes".to_vec();
    let id = sha_hex(&body);
    let other = sha_hex(b"other bytes");

    // Metadata the archive always sends: missing or non-numeric values are refused, and nothing is stored.
    let uri = format!("/objects/{HH}/{id}");
    for headers in [
        &[("x-created", "1")][..],
        &[("x-kind", "3")][..],
        &[("x-kind", "photo"), ("x-created", "1")][..],
        &[("x-kind", "3"), ("x-created", "1"), ("x-delete-after", "soon")][..],
        &[("x-kind", "-3"), ("x-created", "1")][..],
    ] {
        assert_eq!(call(&a, "PUT", &uri, headers, &body).await.0, StatusCode::BAD_REQUEST, "{headers:?}");
    }

    // Path parts that are not the hex names: traversal in every encoding, wrong lengths, non-hex and non-ascii digits.
    let bad_hh = ["..%2f..%2fescape", "%2e%2e%2f%2e%2e%2fescape", "..%5c..%5cescape", "..", "%2e%2e", "0123456789abcdef0123456789abcde", "0123456789abcdef0123456789abcdef0", "0123456789abcdef0123456789abcdeg", "%C3%A9123456789abcdef0123456789abcd"];
    let bad_id: Vec<String> = ["..%2f..%2f..%2fevil", "%2e%2e%2f%2e%2e%2fevil", "..%5c..%5cevil", "..", "%2fetc%2fpasswd"]
        .into_iter()
        .map(str::to_owned)
        .chain([id[..63].to_owned(), format!("{id}0"), format!("{}g", &id[..63])])
        .collect();
    let mut uris: Vec<String> = bad_hh.iter().map(|h| format!("/objects/{h}/{id}")).collect();
    uris.extend(bad_id.iter().map(|i| format!("/objects/{HH}/{i}")));
    uris.push(format!("/objects/{HH}/{id}/extra"));
    uris.push(format!("/objects/{HH}/{id}.obj"));
    for uri in &uris {
        for method in ["PUT", "GET", "DELETE"] {
            let (status, _, _) = call(&a, method, uri, &META, &body).await;
            assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::NOT_FOUND, "{method} {uri}: {status}");
        }
    }
    assert_eq!(call(&a, "GET", "/expired?now=1&now=2&extra=3", &[], b"").await.0, StatusCode::BAD_REQUEST);

    // Nothing was written anywhere: not in --dir, and not beside it.
    assert!(files(&root).is_empty(), "{:?}", files(&root));
    assert_eq!(files(&tmp.0), vec![tmp.0.join("sentinel.txt")]);
    assert_eq!(std::fs::read(tmp.0.join("sentinel.txt")).unwrap(), b"untouched");

    // The good request still works (the refusals did not wedge anything).
    assert_eq!(call(&a, "PUT", &uri, &META, &body).await.0, StatusCode::OK);
    assert_eq!(call(&a, "GET", &uri, &[], b"").await.2, body);
    assert_eq!(files(&root).len(), 1);

    // Opaque key: a body that does not hash to its id (md-archive sends sealed bytes under the plaintext's hash) is stored as sent,
    // under the claimed id only: the id of other bytes, and an id of zeros.
    let sealed = b"sealed bytes, not the plaintext".to_vec();
    for claimed in [other.clone(), "0".repeat(64)] {
        let claimed_uri = format!("/objects/{HH}/{claimed}");
        assert_eq!(call(&a, "GET", &claimed_uri, &[], b"").await.0, StatusCode::NOT_FOUND);
        assert_eq!(call(&a, "PUT", &claimed_uri, &META, &sealed).await.0, StatusCode::OK);
        let (status, h, got) = call(&a, "GET", &claimed_uri, &[], b"").await;
        assert_eq!((status, got), (StatusCode::OK, sealed.clone()));
        assert_eq!(header(&h, "x-kind"), Some("3"));
    }
    assert_eq!(call(&a, "GET", &uri, &[], b"").await.2, body, "the object under the true id is untouched");
    assert_eq!(call(&a, "GET", &format!("/objects/{HH}/{}", sha_hex(&sealed)), &[], b"").await.0, StatusCode::NOT_FOUND, "nothing is stored under the body's own hash");
    assert_eq!(files(&root).len(), 3);
    assert_eq!(files(&tmp.0), {
        let mut all = files(&root);
        all.push(tmp.0.join("sentinel.txt"));
        all.sort();
        all
    }, "everything written is under --dir");
}

/// int_storage_003: /expired lists exactly the objects whose x-delete-after is at or before `now`, as `<household> <id> <kind>`.
#[tokio::test]
async fn int_storage_003() {
    let tmp = Tmp::new();
    let a = app(&tmp.0.join("store")).await;
    let hh2 = "fedcba9876543210fedcba9876543210";

    let put = |hh: &'static str, bytes: &'static [u8], kind: &'static str, after: Option<&'static str>| {
        let a = a.clone();
        async move {
            let id = sha_hex(bytes);
            let mut headers = vec![("x-kind", kind), ("x-created", "100")];
            if let Some(t) = after {
                headers.push(("x-delete-after", t));
            }
            assert_eq!(call(&a, "PUT", &format!("/objects/{hh}/{id}"), &headers, bytes).await.0, StatusCode::OK);
            id
        }
    };
    let past = put(HH, b"past", "8", Some("1000")).await;
    let at_now = put(hh2, b"at now", "8", Some("2000")).await;
    let _future = put(HH, b"future", "8", Some("2001")).await;
    let _forever = put(HH, b"forever", "3", None).await;
    let early = put(hh2, b"earliest", "1", Some("-5")).await;

    let list = |now: &'static str| {
        let a = a.clone();
        async move {
            let (status, _, body) = call(&a, "GET", &format!("/expired?now={now}"), &[], b"").await;
            assert_eq!(status, StatusCode::OK);
            String::from_utf8(body).unwrap()
        }
    };
    // The service answers sorted lines, so the expectation is sorted too.
    let sorted = |mut lines: Vec<String>| {
        lines.sort();
        lines.concat()
    };
    assert_eq!(list("2000").await, sorted(vec![format!("{HH} {past} 8\n"), format!("{hh2} {at_now} 8\n"), format!("{hh2} {early} 1\n")]));
    assert_eq!(list("1999").await, sorted(vec![format!("{HH} {past} 8\n"), format!("{hh2} {early} 1\n")]));
    assert_eq!(list("-6").await, "", "nothing is due before the earliest deadline");
    assert!(list("9999999999999").await.lines().count() == 4, "the object without a deadline is never listed");

    // A deleted object leaves the list; a missing or non-numeric `now` is refused.
    assert_eq!(call(&a, "DELETE", &format!("/objects/{HH}/{past}"), &[], b"").await.0, StatusCode::OK);
    assert!(!list("2000").await.contains(&past));
    assert_eq!(call(&a, "GET", "/expired", &[], b"").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&a, "GET", "/expired?now=abc", &[], b"").await.0, StatusCode::BAD_REQUEST);
}


/// A clock that always says the same time (the archive stamps `created` from it).
struct FixedClock(Timestamp);

impl Clock for FixedClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(self.0)
    }
}

fn keys() -> StaticKeys {
    StaticKeys([(HH_NUM, [7u8; 32])].into_iter().collect())
}

/// The archive's own put, get and delete through the real `HttpBackend` against the service at `base`, whose folder is `dir`.
async fn exercise_archive(base: &str, dir: &Path) {
    let archive = Archive::new(HttpBackend::new(base).unwrap(), keys(), FixedClock(Timestamp::from_unix_millis(1_000)));
    let hh = HouseholdId::from_u128(HH_NUM);
    let plain = b"a face-check photo, as the phone sent it".to_vec();
    let id = ObjectId::of(&plain);
    let id_hex = sha_hex(&plain);
    let object_file = dir.join(HH).join(format!("{id_hex}.obj"));

    assert_eq!(archive.get(hh, id).await, Ok(None));
    let ack = archive.put(hh, id, ObjectKind::FaceCheckPhoto, Some(Timestamp::from_unix_millis(2_000)), &plain).await.unwrap();
    assert_eq!((ack.id, ack.len), (id, plain.len() as u64));
    assert_eq!(archive.get(hh, id).await, Ok(Some(plain.clone())), "the unsealed bytes equal what was put");
    assert_eq!(files(dir), vec![object_file.clone()]);

    // The service holds sealed bytes under the plaintext's hash: the id is only a key, and the plaintext is not on disk.
    let on_disk = std::fs::read(&object_file).unwrap();
    let nl = on_disk.iter().position(|b| *b == b'\n').unwrap();
    let sealed = on_disk[nl + 1..].to_vec();
    assert_ne!(sha_hex(&sealed), id_hex, "the stored body does not hash to its id");
    assert!(!sealed.windows(plain.len()).any(|w| w == plain.as_slice()), "the plaintext is not stored");

    // Putting the same bytes again is a no-op acknowledgement.
    assert!(archive.put(hh, id, ObjectKind::FaceCheckPhoto, Some(Timestamp::from_unix_millis(2_000)), &plain).await.is_ok());
    assert_eq!(files(dir).len(), 1);

    // An object with no deadline, of a keep-forever kind.
    let kept = b"kept for ever".to_vec();
    let kept_id = ObjectId::of(&kept);
    archive.put(hh, kept_id, ObjectKind::FuelPhoto, None, &kept).await.unwrap();
    assert_eq!(archive.get(hh, kept_id).await, Ok(Some(kept.clone())));
    assert_eq!(archive.backend().expired(Timestamp::from_unix_millis(2_000)).await.unwrap(), vec![(hh, id, ObjectKind::FaceCheckPhoto)]);

    // A body changed on disk fails at the reader: the AEAD no longer opens.
    let mut changed = on_disk.clone();
    *changed.last_mut().unwrap() ^= 1;
    std::fs::write(&object_file, &changed).unwrap();
    assert!(matches!(archive.get(hh, id).await, Err(ArchiveError::Crypto(_))), "a changed body must not open");
    std::fs::write(&object_file, &on_disk).unwrap();
    assert_eq!(archive.get(hh, id).await, Ok(Some(plain)), "the original bytes open again");

    archive.backend().delete(hh, id).await.unwrap();
    assert_eq!(archive.get(hh, id).await, Ok(None));
    archive.backend().delete(hh, id).await.unwrap();
    archive.backend().delete(hh, kept_id).await.unwrap();
    assert!(files(dir).is_empty());
}

/// Kills the child process at the end of the test, even when an assertion fails.
struct Spawned(Child);

impl Drop for Spawned {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// int_storage_004: md-archive's `Archive` over its `HttpBackend` stores, reads back (unsealed bytes equal) and deletes an object
/// through a running md-storage on 127.0.0.1:0, in process and then as the real binary, and an object whose body was changed on
/// disk makes `Archive::get` fail; the binary refuses a non-loopback address with exit 1 and a bad command line with exit 2.
#[tokio::test]
async fn int_storage_004() {
    // In process.
    let tmp = Tmp::new();
    let dir = tmp.0.join("store");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let service = router(Arc::new(Store::open(&dir).await.unwrap()));
    let server = tokio::spawn(async move { axum::serve(listener, service).await });
    exercise_archive(&base, &dir).await;
    server.abort();

    // The binary: the command line is parsed by `Config`, and the process maps its errors to exit codes.
    let exe = env!("CARGO_BIN_EXE_md-storage");
    let strs = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(matches!(Config::from_args(&strs(&["--dir", "d", "--listen", "0.0.0.0:9000"])), Err(ConfigError::NotLoopback(_))));
    assert!(matches!(Config::from_args(&strs(&["--dir", "d"])), Err(ConfigError::Usage(_))));
    assert!(matches!(Config::from_args(&strs(&["--dir", "d", "--listen", "127.0.0.1:1", "--dir", "e"])), Err(ConfigError::Usage(_))));
    assert!(Config::from_args(&strs(&["--dir", "d", "--listen", "[::1]:9000"])).is_ok());

    let dir2 = tmp.0.join("store2");
    let refused = Command::new(exe).args(["--dir"]).arg(&dir2).args(["--listen", "0.0.0.0:0"]).output().unwrap();
    assert_eq!(refused.status.code(), Some(1));
    assert!(!dir2.exists(), "a refused address starts nothing");
    let usage = Command::new(exe).output().unwrap();
    assert_eq!(usage.status.code(), Some(2));

    let child = Command::new(exe).args(["--dir"]).arg(&dir2).args(["--listen", "127.0.0.1:0"]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut child = Spawned(child);
    let mut line = String::new();
    BufReader::new(child.0.stdout.take().unwrap()).read_line(&mut line).unwrap();
    let addr = line.trim().strip_prefix("md-storage listening on ").unwrap_or_else(|| panic!("unexpected first line {line:?}"));
    assert!(addr.starts_with("127.0.0.1:"), "{addr}");
    exercise_archive(&format!("http://{addr}"), &dir2).await;
}
