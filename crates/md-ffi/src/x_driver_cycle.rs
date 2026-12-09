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
use md_integrity::x_record_kinds::DeviceIntegritySignal;
use md_location::x_record_kinds::{FindRecord, FixData, ParkedFix};
use md_records::envelope::Fix as Place;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{EventId, HouseholdId};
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
            let body = n.get("body").cloned().unwrap_or(Value::Null);
            let tier = n.get("tier").cloned().unwrap_or(Value::Null);
            serde_json::json!({ "id": n.get("seq").cloned().unwrap_or(Value::Null), "kind": tier, "tier": tier, "body": body })
        })
        .collect())
}

/// Reads the projections of the household a driver may read: the pay book and the workflow records (whole), the outbox (read, not
/// acknowledged) and the driver feed after the cache's cursor. `get` is `GET <path>` as JSON. The cache changes only when every
/// read succeeded; the answer is the number of driver-feed records that were new.
pub fn read_feeds(get: &mut dyn FnMut(&str) -> Result<Value, ClientError>, household: HouseholdId, cache: &mut FeedCache) -> Result<usize, ClientError> {
    let base = format!("/v1/households/{:032x}", household.as_u128());
    let pay_book = soft(get(&format!("{base}/pay-book")))?.map_or(Ok(Vec::new()), |a| records_of(&a, "pay-book"))?;
    let workflow = soft(get(&format!("{base}/workflow")))?.map_or(Ok(Vec::new()), |a| records_of(&a, "workflow"))?;
    let outbox = soft(get(&format!("{base}/outbox")))?.map_or(Ok(Vec::new()), |a| notices_of(&a))?;
    let mut cursor = cache.cursor.clone();
    let mut fresh: Vec<Vec<u8>> = Vec::new();
    for _ in 0..MAX_FEED_ROUNDS {
        let path = if cursor.is_empty() { format!("{base}/driver-feed") } else { format!("{base}/driver-feed?cursor={cursor}") };
        let Some(answer) = soft(get(&path))? else { break };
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

/// The notices a sync answer lists: every notice of the outbox, except that of the find tier only the latest is kept (the employer's
/// find session is open or closed by the newest of them, so an old `open` must not outlive a later `closed`).
pub fn sync_notices(outbox: &[Value]) -> Vec<Value> {
    let is_find = |n: &Value| n.get("tier").and_then(Value::as_str) == Some("find");
    let latest_find = outbox.iter().rposition(is_find);
    outbox.iter().enumerate().filter(|(i, n)| !is_find(n) || Some(*i) == latest_find).map(|(_, n)| n.clone()).collect()
}

/// The commands the Android shell sends for records of the device itself (find session, parked fix, integrity signal); they are not
/// commands of the driver pages, so md-driver does not know them.
pub fn is_device_command(name: &str) -> bool {
    matches!(name, "find_record" | "parked_fix" | "integrity_signal")
}

const MAX_FIND_FIXES: usize = 2_000;

fn fix_data(v: &Value) -> Result<FixData, String> {
    let int = |key: &str| v.get(key).and_then(Value::as_i64).ok_or_else(|| format!("the fix has no {key}"));
    let lat_e7 = i32::try_from(int("lat_e7")?).map_err(|_| "latitude out of range".to_owned())?;
    let lon_e7 = i32::try_from(int("lon_e7")?).map_err(|_| "longitude out of range".to_owned())?;
    Latitude::from_e7(lat_e7).map_err(|e| e.to_string())?;
    Longitude::from_e7(lon_e7).map_err(|e| e.to_string())?;
    let accuracy_m = u32::try_from(int("accuracy_m")?).map_err(|_| "accuracy out of range".to_owned())?;
    let provider = u8::try_from(int("provider").unwrap_or(3)).map_err(|_| "provider out of range".to_owned())?;
    if provider > 3 {
        return Err("an unknown provider".to_owned());
    }
    Ok(FixData { at: Timestamp::from_unix_millis(int("at_unix_ms")?), lat_e7, lon_e7, accuracy_m, is_mock: v.get("is_mock").and_then(Value::as_bool).unwrap_or(false), provider })
}

fn place_of(f: &FixData) -> Result<Place, String> {
    let pos = LatLon::new(Latitude::from_e7(f.lat_e7).map_err(|e| e.to_string())?, Longitude::from_e7(f.lon_e7).map_err(|e| e.to_string())?);
    Ok(Place { position: pos, accuracy: Metres::new(f.accuracy_m) })
}

/// Signs the record one device command stands for (`find_record {session, fixes}`, `parked_fix {fix}`, `integrity_signal {kind,
/// layer, at_unix_ms}`) as the next record of the device's own chain. `trip` is the trip a parked fix belongs to (the replica's
/// current one). Nothing is sent.
pub fn device_record<D: CycleDevice, K: SecureKeyStore>(dev: &mut D, keys: &K, register: RegisterKey<'_>, name: &str, command: &Value, trip: EventId, now_ms: i64) -> Result<CycleReport, CycleError> {
    let device = dev.device_id()?;
    let household = dev.household()?;
    let mut log = HouseholdStore::new(MemLog::default(), household);
    for bytes in dev.own_records()? {
        let env = Envelope::decode(&bytes).map_err(|e| CycleError::Log(e.to_string()))?;
        log.store().append(env.id, &bytes).map_err(|e| CycleError::Log(e.to_string()))?;
    }
    register(&mut log, device)?;
    let actor = Actor { role: DeviceRole::Driver, device, household, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
    let times = times_at(now_ms);
    let why = |w: String| fail(0, name, w);
    let bytes = match name {
        "find_record" => {
            let session = command.get("session").and_then(Value::as_str).and_then(|h| u128::from_str_radix(h, 16).ok()).ok_or_else(|| why("the command has no session".to_owned()))?;
            let list = command.get("fixes").and_then(Value::as_array).filter(|l| l.len() <= MAX_FIND_FIXES).ok_or_else(|| why("the command has no usable fixes".to_owned()))?;
            let fixes = list.iter().map(fix_data).collect::<Result<Vec<_>, _>>().map_err(why)?;
            seal(&actor, &log, keys, times, &FindRecord { session: EventId::from_u128(session), fixes }).map_err(why)?
        }
        "parked_fix" => {
            let fix = fix_data(command.get("fix").unwrap_or(&Value::Null)).map_err(why)?;
            let place = place_of(&fix).map_err(why)?;
            let (_, bytes) = build_fuel_record(&actor, &log, keys, times, Some(place), &ParkedFix { trip, fix, photo: None }).map_err(|e| why(e.to_string()))?;
            log.apply(&bytes).map_err(|e| why(e.to_string()))?;
            bytes
        }
        "integrity_signal" => {
            let int = |key: &str| command.get(key).and_then(Value::as_i64).and_then(|n| u8::try_from(n).ok());
            let (kind, layer) = int("kind").zip(int("layer")).filter(|(k, l)| *k <= 3 && *l <= 2).ok_or_else(|| why("the signal has no valid kind and layer".to_owned()))?;
            let at = command.get("at_unix_ms").and_then(Value::as_i64).unwrap_or(now_ms);
            seal(&actor, &log, keys, times, &DeviceIntegritySignal { at: Timestamp::from_unix_millis(at), kind, layer }).map_err(why)?
        }
        other => return Err(why(format!("{other} is not a device command"))),
    };
    dev.append_record(&bytes)?;
    Ok(CycleReport { written: 1, uploaded: 0 })
}

/// A projection the server does not have (404: an older server) reads as empty, so a phone still syncs its own records; any other
/// failure stays a failure.
fn soft(answer: Result<Value, ClientError>) -> Result<Option<Value>, ClientError> {
    match answer {
        Ok(v) => Ok(Some(v)),
        Err(ClientError::Status(404)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The `notices` of a sync answer: `0` when the outbox holds nothing (the answer says nothing about a find session), else the list of
/// [`sync_notices`] (a list with no find entry means the employer's session is closed).
pub fn sync_answer_notices(outbox: &[Value]) -> Value {
    if outbox.is_empty() { Value::from(0) } else { Value::Array(sync_notices(outbox)) }
}
