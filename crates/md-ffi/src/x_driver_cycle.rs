//! Owner unit: md-x-int-drv-ffi
//! The driver cycle: the driver's version of md-owner's `cycle.rs`. It turns the writes a command of md-driver left on
//! `CommandCtx::writes` into signed records of the phone's own chain, and reads the projections the server serves a driver.
//!
//! * `after_handle`: every record write is signed with the device key and appended to the device's own chain, in order, through the
//!   same writers the tests of md-driver use: the duty half through `md_driver::commands::duty::write_record` (md-core's builders
//!   and their rules), the money half through `MoneyWrite::from_json` and md-core's general record builder. Nothing is sent: the
//!   caller uploads afterwards, or `DriverApp::sync` does when the phone was offline. The first write that fails stops the cycle
//!   and its error names the write; what was written before it stays written.
//! * `read_feeds`: the projections of the server a driver reads (pay-book, workflow, outbox and the K-D5 driver feed with a cursor)
//!   as `md_driver::Feeds`. Nothing is kept unless every read succeeded.
//!
//! The cycle has no network and no storage of its own: the caller gives it a `CycleDevice` (the device's own chain) and a `register`
//! function that puts the driver's public key into the log it builds. Everything the server sends is untrusted: counts and sizes
//! are bounded here before the records are decoded by md-driver.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_client::ClientError;
use md_core::ports::SecureKeyStore;
use md_core::store::HouseholdStore;
use md_core::x_fuel::build_fuel_record;
use md_core::x_records::{Actor, DeviceRole};
use md_driver::commands::duty::{WriteEnv, is_duty_write, write_record};
use md_driver::fold_duty::workflow_book;
use md_driver::fold_money::MoneyWrite;
use md_driver::{CommandCtx, Feeds};
use md_owner::cycle::{CycleDevice, CycleError, CycleReport, MemLog, RegisterKey};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use serde_json::Value;

/// Most records one projection may hold in an answer (a household's pay book or errands are far smaller).
const MAX_FEED_RECORDS: usize = 100_000;
/// Longest record the server may send (md-wire's `MAX_RECORD_BYTES` is 64 KiB; this is the wire limit, not a promise).
const MAX_RECORD_BYTES: usize = 256 * 1024;
const MAX_NOTICES: usize = 10_000;
/// Most calls to the driver feed in one sync (one call looks at 16 pages of the log; the cursor says when it is at the end).
const MAX_FEED_ROUNDS: usize = 32;
const MAX_CURSOR_CHARS: usize = 20;

fn fail(index: usize, kind: &str, why: impl std::fmt::Display) -> CycleError {
    CycleError::Write { index, kind: kind.to_owned(), why: why.to_string() }
}

fn times_at(ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: u64::try_from(ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(ms), gnss: None, last_anchor: None }
}

fn decode_all(records: &[Vec<u8>]) -> Result<Vec<Envelope>, CycleError> {
    records.iter().map(|b| Envelope::decode(b).map_err(|e| CycleError::Log(e.to_string()))).collect()
}

/// Signs `kind` as the next record of the phone's chain and applies it to the log (which checks the signature and the chain).
fn seal<K: SecureKeyStore, R: RecordKind>(actor: &Actor, log: &HouseholdStore<MemLog>, keys: &K, times: TimeFields, kind: &R) -> Result<Vec<u8>, String> {
    let (_, bytes) = build_fuel_record(actor, log, keys, times, None, kind).map_err(|e| e.to_string())?;
    log.apply(&bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn seal_money<K: SecureKeyStore>(actor: &Actor, log: &HouseholdStore<MemLog>, keys: &K, times: TimeFields, write: &MoneyWrite) -> Result<Vec<u8>, String> {
    match write {
        MoneyWrite::Event(r) => seal(actor, log, keys, times, r),
        MoneyWrite::Expense(r) => seal(actor, log, keys, times, r),
        MoneyWrite::StatementAnswer(r) => seal(actor, log, keys, times, r),
        MoneyWrite::GoalAccepted(r) => seal(actor, log, keys, times, r),
        MoneyWrite::ConsentWithdrawal(r) => seal(actor, log, keys, times, r),
    }
}

/// After a command: signs every record write the command left on `ctx.writes` and appends it to the device's own chain, in order.
/// `feeds` is what the last sync read (the errand writes replay against the owner's workflow records).
pub fn after_handle<D: CycleDevice, K: SecureKeyStore>(dev: &mut D, keys: &K, register: RegisterKey<'_>, feeds: &Feeds, ctx: &CommandCtx) -> Result<CycleReport, CycleError> {
    if ctx.writes.is_empty() {
        return Ok(CycleReport::default());
    }
    let device = dev.device_id()?;
    let household = dev.household()?;
    let own = dev.own_records()?;
    let mut log = HouseholdStore::new(MemLog::default(), household);
    for bytes in &own {
        let env = Envelope::decode(bytes).map_err(|e| CycleError::Log(e.to_string()))?;
        log.store().append(env.id, bytes).map_err(|e| CycleError::Log(e.to_string()))?;
    }
    register(&mut log, device)?;
    let actor = Actor { role: DeviceRole::Driver, device, household, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
    let envs: Vec<Envelope> = decode_all(&own)?.into_iter().chain(decode_all(&feeds.workflow)?).collect();
    let refs: Vec<&Envelope> = envs.iter().collect();
    let book = workflow_book(device, ctx.now_ms, &refs);
    let times = times_at(ctx.now_ms);
    let env = WriteEnv { actor: &actor, store: &log, keys, times, fix: None, book: &book };
    let mut written = 0usize;
    for (index, write) in ctx.writes.iter().enumerate() {
        let kind = write.get("kind").and_then(Value::as_str).unwrap_or("");
        let records = if is_duty_write(kind) {
            write_record(write, &env).map_err(|e| fail(index, kind, e))?
        } else {
            let money = MoneyWrite::from_json(write).map_err(|e| fail(index, kind, e))?;
            vec![seal_money(&actor, &log, keys, times, &money).map_err(|e| fail(index, kind, e))?]
        };
        for bytes in &records {
            dev.append_record(bytes)?;
            written += 1;
        }
    }
    Ok(CycleReport { written, uploaded: 0 })
}

/// What the driver's phone has read from the server so far: the projections and the position in the driver feed.
#[derive(Clone, Debug, Default)]
pub struct FeedCache {
    pub feeds: Feeds,
    /// The cursor the server gave with the last driver-feed answer (empty: from the start).
    pub cursor: String,
}

fn malformed(what: &str) -> ClientError {
    ClientError::Malformed(format!("the server's {what} answer is not what a driver reads"))
}

/// The base64 records of an answer's `records` array, each decoded and bounded.
fn records_of(answer: &Value, what: &str) -> Result<Vec<Vec<u8>>, ClientError> {
    let list = answer.get("records").and_then(Value::as_array).ok_or_else(|| malformed(what))?;
    if list.len() > MAX_FEED_RECORDS {
        return Err(malformed(what));
    }
    let mut out = Vec::with_capacity(list.len());
    for item in list {
        let text = item.as_str().ok_or_else(|| malformed(what))?;
        if text.len() > MAX_RECORD_BYTES.div_ceil(3) * 4 {
            return Err(malformed(what));
        }
        let bytes = STANDARD.decode(text).map_err(|_| malformed(what))?;
        if bytes.len() > MAX_RECORD_BYTES {
            return Err(malformed(what));
        }
        out.push(bytes);
    }
    Ok(out)
}

fn notices_of(answer: &Value) -> Result<Vec<Value>, ClientError> {
    let list = answer.get("notices").and_then(Value::as_array).ok_or_else(|| malformed("outbox"))?;
    if list.len() > MAX_NOTICES {
        return Err(malformed("outbox"));
    }
    Ok(list
        .iter()
        .map(|n| {
            let body = n.get("body").and_then(Value::as_str).map_or_else(|| n.get("body").cloned().unwrap_or(Value::Null), |t| serde_json::from_str(t).unwrap_or_else(|_| Value::String(t.to_owned())));
            serde_json::json!({ "id": n.get("seq").cloned().unwrap_or(Value::Null), "kind": n.get("tier").cloned().unwrap_or(Value::Null), "body": body })
        })
        .collect())
}

/// Reads the projections of the household a driver may read: the pay book and the workflow records (whole), the outbox (read, not
/// acknowledged) and the driver feed after the cache's cursor. `get` is `GET <path>` as JSON. The cache changes only when every
/// read succeeded; the answer is the number of driver-feed records that were new.
pub fn read_feeds(get: &mut dyn FnMut(&str) -> Result<Value, ClientError>, household: HouseholdId, cache: &mut FeedCache) -> Result<usize, ClientError> {
    let base = format!("/v1/households/{:032x}", household.as_u128());
    let pay_book = records_of(&get(&format!("{base}/pay-book"))?, "pay-book")?;
    let workflow = records_of(&get(&format!("{base}/workflow"))?, "workflow")?;
    let outbox = notices_of(&get(&format!("{base}/outbox"))?)?;
    let mut cursor = cache.cursor.clone();
    let mut fresh: Vec<Vec<u8>> = Vec::new();
    for _ in 0..MAX_FEED_ROUNDS {
        let path = if cursor.is_empty() { format!("{base}/driver-feed") } else { format!("{base}/driver-feed?cursor={cursor}") };
        let answer = get(&path)?;
        fresh.extend(records_of(&answer, "driver-feed")?);
        if fresh.len() > MAX_FEED_RECORDS {
            return Err(malformed("driver-feed"));
        }
        let next = answer.get("cursor").and_then(Value::as_str).ok_or_else(|| malformed("driver-feed"))?;
        if next.is_empty() || next.len() > MAX_CURSOR_CHARS || !next.bytes().all(|b| b.is_ascii_digit()) {
            return Err(malformed("driver-feed"));
        }
        let moved = next != cursor;
        next.clone_into(&mut cursor);
        if !moved {
            break;
        }
    }
    let count = fresh.len();
    let mut driver_feed = std::mem::take(&mut cache.feeds.driver_feed);
    driver_feed.extend(fresh);
    cache.feeds = Feeds { pay_book, workflow, outbox, consent_flags: Vec::new(), export_driver: None, driver_feed };
    cache.cursor = cursor;
    Ok(count)
}
