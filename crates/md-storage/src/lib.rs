//! md-storage: the HTTP object store md-server expects at MD_ARCHIVE_URL (INTEGRATION-PLAN section 9); built by md-x-int-storage.
//!
//! Wire form (the `HttpBackend` of md-archive, `objects.rs`):
//! - `PUT|GET|DELETE /objects/{household: 32 hex}/{id: 64 hex}`; the PUT body is stored as sent and must hash (SHA-256) to `id`,
//!   else 400. The plain metadata travels in `x-kind`, `x-created` and `x-delete-after` (decimal numbers; the last is optional)
//!   and comes back unchanged on `GET`.
//! - `GET /expired?now=<ms>` answers one `<household> <id> <kind>` line per object whose `x-delete-after` is at or before `now`
//!   (the rule of md-archive's `MemoryBackend::expired`: "at or before").
//! - 2xx is success, 404 a missing object, 400 a refused request.
//!
//! There is no authentication (the archive key is the server's, not this host's), so the binary binds loopback only.
//! Objects live under the root folder as `{household}/{id}.obj`: one header line `<kind> <created> <delete-after or ->`, then the
//! body. A write goes to a temporary file in the same folder, is synced, then renamed over the final name.

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::header::{CONTENT_TYPE, HeaderName, HeaderValue};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// The largest object a PUT may carry (photos, trail days); a larger body is refused with 413.
pub const MAX_OBJECT_BYTES: usize = 64 * 1024 * 1024;
/// The longest header line an object file can have (three numbers); reading stops there.
const MAX_HEADER_LINE: u64 = 128;

const X_KIND: HeaderName = HeaderName::from_static("x-kind");
const X_CREATED: HeaderName = HeaderName::from_static("x-created");
const X_DELETE_AFTER: HeaderName = HeaderName::from_static("x-delete-after");

/// Why a request failed; each variant maps to one status code.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("household or object id is not the expected hex string")]
    BadName,
    #[error("the body does not hash to the object id")]
    IdMismatch,
    #[error("missing or malformed {0} header")]
    BadHeader(&'static str),
    #[error("no such object")]
    NotFound,
    #[error("the stored object is unreadable")]
    Corrupt,
    #[error("storage i/o: {0}")]
    Io(#[from] io::Error),
    #[error("storage task: {0}")]
    Task(#[from] tokio::task::JoinError),
}

impl IntoResponse for StorageError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::BadName | Self::IdMismatch | Self::BadHeader(_) => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Corrupt | Self::Io(_) | Self::Task(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if status.is_server_error() {
            tracing::error!("{self}");
        }
        (status, self.to_string()).into_response()
    }
}

/// A bad command line; the binary exits 1 for a refused address and 2 for a usage error.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("usage: md-storage --dir <path> --listen 127.0.0.1:<port> ({0})")]
    Usage(String),
    #[error("{0} is not a loopback address: md-storage has no authentication and listens on loopback only")]
    NotLoopback(SocketAddr),
}

impl ConfigError {
    /// The process exit code the binary uses for this error.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::NotLoopback(_) => 1,
            Self::Usage(_) => 2,
        }
    }
}

/// The command line: `--dir <path> --listen <loopback addr:port>`.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub dir: PathBuf,
    pub listen: SocketAddr,
}

impl Config {
    pub fn from_args(args: &[String]) -> Result<Self, ConfigError> {
        let (mut dir, mut listen) = (None, None);
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let slot = match flag.as_str() {
                "--dir" => &mut dir,
                "--listen" => &mut listen,
                other => return Err(ConfigError::Usage(format!("unknown argument {other}"))),
            };
            let value = it.next().ok_or_else(|| ConfigError::Usage(format!("{flag} needs a value")))?;
            if slot.replace(value.clone()).is_some() {
                return Err(ConfigError::Usage(format!("{flag} given twice")));
            }
        }
        let dir = dir.ok_or_else(|| ConfigError::Usage("--dir is missing".into()))?;
        let listen = listen.ok_or_else(|| ConfigError::Usage("--listen is missing".into()))?;
        let listen: SocketAddr = listen.parse().map_err(|_| ConfigError::Usage(format!("{listen} is not an address:port")))?;
        if !listen.ip().is_loopback() {
            return Err(ConfigError::NotLoopback(listen));
        }
        Ok(Self { dir: PathBuf::from(dir), listen })
    }
}

/// The plain metadata of one object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Meta {
    kind: u32,
    created: i64,
    delete_after: Option<i64>,
}

impl Meta {
    fn from_headers(h: &HeaderMap) -> Result<Self, StorageError> {
        Ok(Self {
            kind: header_num(h, "x-kind")?.ok_or(StorageError::BadHeader("x-kind"))?,
            created: header_num(h, "x-created")?.ok_or(StorageError::BadHeader("x-created"))?,
            delete_after: header_num(h, "x-delete-after")?,
        })
    }

    fn header_line(&self) -> String {
        match self.delete_after {
            Some(d) => format!("{} {} {d}\n", self.kind, self.created),
            None => format!("{} {} -\n", self.kind, self.created),
        }
    }

    fn parse(line: &str) -> Option<Self> {
        let mut f = line.split(' ');
        let kind = f.next()?.parse().ok()?;
        let created = f.next()?.parse().ok()?;
        let delete_after = match f.next()? {
            "-" => None,
            d => Some(d.parse().ok()?),
        };
        f.next().is_none().then_some(Self { kind, created, delete_after })
    }
}

fn header_num<T: std::str::FromStr>(h: &HeaderMap, name: &'static str) -> Result<Option<T>, StorageError> {
    let Some(v) = h.get(name) else { return Ok(None) };
    v.to_str().ok().and_then(|s| s.parse().ok()).map(Some).ok_or(StorageError::BadHeader(name))
}

/// A path part that must be exactly `len` hex digits; returned lower-cased so one object has one file name.
fn hex_name(s: &str, len: usize) -> Result<String, StorageError> {
    if s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit()) { Ok(s.to_ascii_lowercase()) } else { Err(StorageError::BadName) }
}

/// The folder of objects. Every name that reaches the file system has passed `hex_name`.
#[derive(Debug)]
pub struct Store {
    root: PathBuf,
    tmp_counter: AtomicU64,
}

impl Store {
    /// Opens (creating it when absent) the root folder.
    pub async fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root).await?;
        Ok(Self { root, tmp_counter: AtomicU64::new(0) })
    }

    fn object_path(&self, household: &str, id: &str) -> PathBuf {
        self.root.join(household).join(format!("{id}.obj"))
    }

    async fn write(&self, household: &str, id: &str, meta: Meta, body: &[u8]) -> io::Result<()> {
        let dir = self.root.join(household);
        fs::create_dir_all(&dir).await?;
        let n = self.tmp_counter.fetch_add(1, Ordering::Relaxed);
        let tmp = dir.join(format!(".{id}.{}.{n}.tmp", std::process::id()));
        let result = async {
            let mut f = fs::File::create(&tmp).await?;
            f.write_all(meta.header_line().as_bytes()).await?;
            f.write_all(body).await?;
            f.sync_all().await?;
            drop(f);
            fs::rename(&tmp, self.object_path(household, id)).await
        }
        .await;
        if result.is_err() {
            // Nothing is half-written under the final name; drop the temporary file too.
            let _ = fs::remove_file(&tmp).await;
        }
        result
    }

    async fn read(&self, household: &str, id: &str) -> Result<(Meta, Bytes), StorageError> {
        let all = match fs::read(self.object_path(household, id)).await {
            Ok(b) => Bytes::from(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(StorageError::NotFound),
            Err(e) => return Err(e.into()),
        };
        let nl = all.iter().position(|b| *b == b'\n').ok_or(StorageError::Corrupt)?;
        let meta = std::str::from_utf8(all.get(..nl).unwrap_or_default()).ok().and_then(Meta::parse).ok_or(StorageError::Corrupt)?;
        Ok((meta, all.slice(nl + 1..)))
    }

    async fn remove(&self, household: &str, id: &str) -> Result<(), StorageError> {
        match fs::remove_file(self.object_path(household, id)).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(StorageError::NotFound),
            Err(e) => Err(e.into()),
        }
    }

    /// The `<household> <id> <kind>` lines of every object whose deadline is at or before `now`, sorted.
    pub async fn expired(&self, now: i64) -> io::Result<Vec<String>> {
        let mut lines = Vec::new();
        let mut households = match fs::read_dir(&self.root).await {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(lines),
            Err(e) => return Err(e),
        };
        while let Some(h) = households.next_entry().await? {
            let Some(household) = h.file_name().to_str().and_then(|n| hex_name(n, 32).ok()) else { continue };
            if !h.file_type().await?.is_dir() {
                continue;
            }
            let mut objects = fs::read_dir(h.path()).await?;
            while let Some(o) = objects.next_entry().await? {
                let name = o.file_name();
                let Some(id) = name.to_str().and_then(|n| n.strip_suffix(".obj")).and_then(|n| hex_name(n, 64).ok()) else { continue };
                let mut head = Vec::new();
                let read = match fs::File::open(o.path()).await {
                    Ok(f) => f.take(MAX_HEADER_LINE).read_to_end(&mut head).await,
                    // Deleted between the listing and the open.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(e),
                };
                read?;
                let meta = head.iter().position(|b| *b == b'\n').and_then(|nl| head.get(..nl)).and_then(|l| std::str::from_utf8(l).ok()).and_then(Meta::parse);
                match meta {
                    Some(Meta { kind, delete_after: Some(d), .. }) if d <= now => lines.push(format!("{household} {id} {kind}\n")),
                    Some(_) => {}
                    None => tracing::warn!("skipping unreadable object file {}", o.path().display()),
                }
            }
        }
        lines.sort();
        Ok(lines)
    }
}

async fn put_object(
    State(store): State<Arc<Store>>,
    Path((household, id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, StorageError> {
    let (household, id) = (hex_name(&household, 32)?, hex_name(&id, 64)?);
    let meta = Meta::from_headers(&headers)?;
    // Hashing a large body would stall the executor, so it runs on the blocking pool.
    let to_hash = body.clone();
    let digest = tokio::task::spawn_blocking(move || -> [u8; 32] { Sha256::digest(&to_hash).into() }).await?;
    if hex::encode(digest) != id {
        return Err(StorageError::IdMismatch);
    }
    store.write(&household, &id, meta, &body).await?;
    Ok(StatusCode::OK)
}

async fn get_object(State(store): State<Arc<Store>>, Path((household, id)): Path<(String, String)>) -> Result<Response, StorageError> {
    let (household, id) = (hex_name(&household, 32)?, hex_name(&id, 64)?);
    let (meta, body) = store.read(&household, &id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    headers.insert(X_KIND, HeaderValue::from(meta.kind));
    headers.insert(X_CREATED, HeaderValue::from(meta.created));
    if let Some(d) = meta.delete_after {
        headers.insert(X_DELETE_AFTER, HeaderValue::from(d));
    }
    Ok((StatusCode::OK, headers, body).into_response())
}

async fn delete_object(State(store): State<Arc<Store>>, Path((household, id)): Path<(String, String)>) -> Result<StatusCode, StorageError> {
    let (household, id) = (hex_name(&household, 32)?, hex_name(&id, 64)?);
    store.remove(&household, &id).await?;
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpiredQuery {
    now: i64,
}

async fn expired(State(store): State<Arc<Store>>, Query(q): Query<ExpiredQuery>) -> Result<String, StorageError> {
    Ok(store.expired(q.now).await?.concat())
}

/// The service: one router over the store.
pub fn router(store: Arc<Store>) -> Router {
    Router::new()
        .route("/objects/{household}/{id}", get(get_object).put(put_object).delete(delete_object))
        .route("/expired", get(expired))
        .layer(DefaultBodyLimit::max(MAX_OBJECT_BYTES))
        .with_state(store)
}
