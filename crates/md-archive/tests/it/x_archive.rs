//! Owner unit: md-x-archive. R1 ids archive_inv_001 and archive_inv_002 (the hash check and the HTTP storage backend).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use md_archive::objects::{Archive, ArchiveError, HttpBackend, MemoryBackend, ObjectBackend, ObjectId, ObjectKind, StaticKeys};
use md_archive::retention::{deadline, sweep};
use md_core::testkit::FakeClock;
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const T0: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);
const DAY: i64 = 86_400_000;

fn home(n: u128) -> HouseholdId {
    HouseholdId::from_u128(n)
}

fn keys() -> StaticKeys {
    StaticKeys([(1, [7u8; 32])].into_iter().collect())
}

/// archive_inv_001: A put whose bytes do not hash to the claimed ObjectId is rejected, and nothing is stored.
#[tokio::test]
async fn archive_inv_001() {
    let a = Archive::new(MemoryBackend::default(), keys(), FakeClock::new(T0));
    let bytes = b"a fuel receipt";
    let id = ObjectId::of(bytes);

    let wrong = ObjectId([9; 32]);
    assert_eq!(a.put(home(1), wrong, ObjectKind::FuelPhoto, None, bytes).await, Err(ArchiveError::IdMismatch));
    // The id of other bytes does not pass either, and the rejection comes before any key or storage work.
    let b = Archive::new(MemoryBackend::default(), StaticKeys::default(), FakeClock::new(T0));
    assert_eq!(b.put(home(1), ObjectId::of(b"other"), ObjectKind::FuelPhoto, None, bytes).await, Err(ArchiveError::IdMismatch));
    assert_eq!(a.backend().get(home(1), wrong).await, Ok(None), "nothing is stored under the claimed id");
    assert_eq!(a.backend().get(home(1), id).await, Ok(None), "nothing is stored under the true id");

    // Known SHA-256 vector, so the check is the real algorithm and not a self-consistent stand-in.
    let empty = ObjectId::of(b"");
    assert_eq!(empty.0[..4], [0xe3, 0xb0, 0xc4, 0x42]);
    assert!(a.put(home(1), id, ObjectKind::FuelPhoto, None, bytes).await.is_ok());
    assert!(a.backend().get(home(1), id).await.unwrap().is_some());
}

type Stored = (BTreeMap<String, String>, Vec<u8>);

/// A just-enough HTTP/1.1 storage host on a loopback port: the object protocol of `HttpBackend`.
async fn fake_host() -> (String, Arc<Mutex<BTreeMap<String, Stored>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let store: Arc<Mutex<BTreeMap<String, Stored>>> = Arc::default();
    let shared = Arc::clone(&store);
    tokio::spawn(async move {
        loop {
            let (conn, _) = listener.accept().await.unwrap();
            tokio::spawn(serve(conn, Arc::clone(&shared)));
        }
    });
    (base, store)
}

async fn serve(mut conn: TcpStream, store: Arc<Mutex<BTreeMap<String, Stored>>>) {
    let mut buf = Vec::new();
    loop {
        let head_end = loop {
            if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break p + 4;
            }
            let mut chunk = [0u8; 4096];
            match conn.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        };
        let head = String::from_utf8(buf[..head_end].to_vec()).unwrap();
        let mut lines = head.split("\r\n");
        let mut request = lines.next().unwrap().split(' ');
        let (method, target) = (request.next().unwrap().to_owned(), request.next().unwrap().to_owned());
        let headers: BTreeMap<String, String> = lines
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
            .collect();
        let len: usize = headers.get("content-length").map_or(0, |v| v.parse().unwrap());
        while buf.len() < head_end + len {
            let mut chunk = [0u8; 4096];
            match conn.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        let body = buf[head_end..head_end + len].to_vec();
        buf.drain(..head_end + len);

        let (status, extra, payload) = {
            let mut s = store.lock().unwrap();
            match (method.as_str(), target.as_str()) {
                ("PUT", t) => {
                    let meta = ["x-kind", "x-created", "x-delete-after"]
                        .iter()
                        .filter_map(|k| headers.get(*k).map(|v| ((*k).to_owned(), v.clone())))
                        .collect();
                    s.insert(t.to_owned(), (meta, body));
                    ("200 OK", String::new(), Vec::new())
                }
                ("GET", t) if t.starts_with("/objects/") => match s.get(t) {
                    Some((meta, data)) => {
                        let h = meta.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
                        ("200 OK", h, data.clone())
                    }
                    None => ("404 Not Found", String::new(), Vec::new()),
                },
                ("GET", t) if t.starts_with("/expired?now=") => {
                    let now: i64 = t["/expired?now=".len()..].parse().unwrap();
                    let lines: String = s
                        .iter()
                        .filter(|(_, (m, _))| m.get("x-delete-after").is_some_and(|d| d.parse::<i64>().unwrap() <= now))
                        .map(|(path, (m, _))| {
                            let mut p = path.trim_start_matches("/objects/").split('/');
                            format!("{} {} {}\n", p.next().unwrap(), p.next().unwrap(), m["x-kind"])
                        })
                        .collect();
                    ("200 OK", String::new(), lines.into_bytes())
                }
                ("DELETE", t) => {
                    s.remove(t);
                    ("200 OK", String::new(), Vec::new())
                }
                _ => ("400 Bad Request", String::new(), Vec::new()),
            }
        };
        let reply = format!("HTTP/1.1 {status}\r\n{extra}content-length: {}\r\n\r\n", payload.len());
        if conn.write_all(reply.as_bytes()).await.is_err() || conn.write_all(&payload).await.is_err() {
            return;
        }
    }
}

/// archive_inv_002: The HTTP storage backend round-trips an object against a local test server.
#[tokio::test]
async fn archive_inv_002() {
    let (base, store) = fake_host().await;
    let a = Archive::new(HttpBackend::new(&base).unwrap(), keys(), FakeClock::new(T0));

    let photo = b"face check photo bytes".to_vec();
    let id = ObjectId::of(&photo);
    let dl = deadline(ObjectKind::FaceCheckPhoto, T0).unwrap();
    let ack = a.put(home(1), id, ObjectKind::FaceCheckPhoto, dl, &photo).await.unwrap();
    assert_eq!((ack.id, ack.len), (id, photo.len() as u64));
    assert_eq!(a.get(home(1), id).await.unwrap(), Some(photo.clone()));
    assert_eq!(a.get(home(1), ObjectId::of(b"never stored")).await.unwrap(), None, "an unknown object is absent, not an error");
    assert_eq!(a.backend().get(home(2), id).await, Ok(None), "another household's space is empty");

    // What the host holds is ciphertext, with the plain metadata beside it.
    {
        let held = store.lock().unwrap();
        let (meta, body) = held.values().next().unwrap();
        assert!(!body.windows(photo.len()).any(|w| w == photo.as_slice()));
        assert_eq!(meta["x-kind"], "8");
        assert_eq!(meta["x-created"], T0.unix_millis().to_string());
    }

    // The deletion job runs over HTTP too: nothing at day 29, the photo at day 30, and then it is gone.
    a.clock().advance_millis(29 * DAY);
    assert!(sweep(&a).await.unwrap().is_empty());
    a.clock().advance_millis(DAY);
    let log = sweep(&a).await.unwrap();
    assert_eq!((log.len(), log[0].id, log[0].kind), (1, id, ObjectKind::FaceCheckPhoto));
    assert_eq!(a.get(home(1), id).await.unwrap(), None);

    // A host that is not there is `Unavailable`, never a silent success.
    let down = HttpBackend::new("http://127.0.0.1:1").unwrap();
    assert!(down.get(home(1), id).await.is_err());
}
