//! Owner unit: md-x-int-ffi-app
//! The owner cycle: the one place where the owner's phone turns what the read models asked for into signed records of its own chain and
//! sends them. `OwnerApp` (md-ffi) and the load simulator call it alike.
//!
//! * `after_sync`: every `Replica::pending_raises` entry (a flag the owner's rule found that has no `FlagRaised` record in the log yet)
//!   is written as a `FlagRaised` record with md-core's owner writer, then uploaded. The caller rebuilds the replica afterwards, which
//!   then lists the flag as written, so a second cycle does not write it again.
//! * `after_handle`: every write a command left on `CommandCtx::writes` is signed and uploaded: `pay_transaction`, `flag_closed`,
//!   `shift_plan_published`, `errand_transition` (requested and cancelled) and `template_published`. The writes are applied in
//!   order; the first one that fails stops the cycle and its error names the write. What was written before it stays written.
//!
//! The cycle has no network and no storage of its own: the caller gives it a `CycleDevice` (the device's own chain and its upload)
//! and a `register` function that puts the owner's public key into the log it builds (md-owner has no P-256 dependency, md-ffi has).
//! A command's id is deterministic where a retry could repeat it, so a replayed pay transaction (`IdConflict`) counts as already
//! done and a replayed record is a duplicate, not a second record.

use std::cell::RefCell;
use std::collections::BTreeMap;

use jiff::civil::{Date, Weekday};
use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId};
use md_core::ports::SecureKeyStore;
use md_core::store::HouseholdStore;
use md_core::x_pay::{PayWriteError, build_post_transaction, driver_ref, plain_transaction};
use md_core::x_records::{Actor, DeviceRole, flag_closed, flag_raised, shift_plan_published};
use md_core::x_workflow::{Time, WorkflowBook, WorkflowConfig, build_errand_transition, build_template_from_parts};
use md_ledger::book::BookError;
use md_core::x_consent::{TERMS_TEXT, TERMS_VERSION};
use md_flags::x_owner_home::{DayCorrected, HoursApproved};
use md_identity::x_record_kinds::{NewDeviceApproval, TermsAccepted};
use md_records::chain::{GENESIS, sha256};

use md_records::kind::RecordKind;
use md_records::log::Correction;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::{Minutes, Timestamp};
use md_workflow::errands::ErrandState;
use serde_json::Value;

use crate::commands::home::parse_flag_closed;
use crate::replica::{CommandCtx, Replica, local_date};

/// Why a cycle stopped.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CycleError {
    /// The device could not give or take what the cycle asked of it.
    #[error("the device: {0}")]
    Device(String),
    /// The owner's own chain could not be read as a log.
    #[error("the owner's chain: {0}")]
    Log(String),
    /// The write at `index` (in `CommandCtx::writes`, or in `pending_raises` for a raise) was refused.
    #[error("write {index} ({kind}): {why}")]
    Write { index: usize, kind: String, why: String },
}

/// What a cycle did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CycleReport {
    /// Records appended to the owner's chain.
    pub written: usize,
    /// Records the server accepted in the upload that followed.
    pub uploaded: usize,
}

/// The owner device as the cycle sees it. `md_client::Device` is wrapped in a type of the caller's crate that implements this.
pub trait CycleDevice {
    fn device_id(&self) -> Result<DeviceId, CycleError>;
    fn household(&self) -> Result<HouseholdId, CycleError>;
    /// The device's own records, oldest first.
    fn own_records(&self) -> Result<Vec<Vec<u8>>, CycleError>;
    /// Adds the next record of the device's own chain.
    fn append_record(&mut self, bytes: &[u8]) -> Result<(), CycleError>;
    /// Sends the own records the server does not have; returns how many it accepted.
    fn upload(&mut self) -> Result<usize, CycleError>;
    /// md-x-int-own-home2: asks the server to open the find session `session` for the driver (FIND-001). A device that cannot refuses,
    /// so a `find_open` write never looks done when it was not.
    fn open_find(&mut self, _session: EventId) -> Result<(), CycleError> {
        Err(CycleError::Device("this device cannot open a find session".to_owned()))
    }
}

/// An in-memory log of one chain: what md-core's writers read the last record and the pay book from.
#[derive(Default)]
pub struct MemLog(RefCell<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemLog {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = self.0.borrow_mut();
        match map.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                map.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.borrow().get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.borrow().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// Puts the owner's public key into the log so md-core can check the records it builds.
pub type RegisterKey<'a> = &'a dyn Fn(&mut HouseholdStore<MemLog>, DeviceId) -> Result<(), CycleError>;

const ZONE: &str = "Asia/Karachi";

struct Run<'a, D: CycleDevice, K: SecureKeyStore> {
    dev: &'a mut D,
    keys: &'a K,
    actor: Actor,
    log: HouseholdStore<MemLog>,
    now_ms: i64,
    written: usize,
}

fn fail(index: usize, kind: &str, why: impl std::fmt::Display) -> CycleError {
    CycleError::Write { index, kind: kind.to_owned(), why: why.to_string() }
}

fn times_at(ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: u64::try_from(ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(ms), gnss: None, last_anchor: None }
}

impl<'a, D: CycleDevice, K: SecureKeyStore> Run<'a, D, K> {
    fn open(dev: &'a mut D, keys: &'a K, register: RegisterKey<'_>, now_ms: i64) -> Result<Self, CycleError> {
        let device = dev.device_id()?;
        let household = dev.household()?;
        let mut log = HouseholdStore::new(MemLog::default(), household);
        for bytes in dev.own_records()? {
            let env = md_records::envelope::Envelope::decode(&bytes).map_err(|e| CycleError::Log(e.to_string()))?;
            log.store().append(env.id, &bytes).map_err(|e| CycleError::Log(e.to_string()))?;
        }
        register(&mut log, device)?;
        let actor = Actor { role: DeviceRole::Owner, device, household, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
        Ok(Self { dev, keys, actor, log, now_ms, written: 0 })
    }

    /// Hands a record the log already holds to the device's chain.
    fn adopt(&mut self, bytes: &[u8]) -> Result<(), CycleError> {
        self.dev.append_record(bytes)?;
        self.written += 1;
        Ok(())
    }

    /// Applies bytes md-core only built (not applied) to the log, then hands them to the device.
    fn apply_and_adopt(&mut self, bytes: &[u8], index: usize, kind: &str) -> Result<(), CycleError> {
        self.log.apply(bytes).map_err(|e| fail(index, kind, e))?;
        self.adopt(bytes)
    }

    fn finish(self) -> Result<CycleReport, CycleError> {
        let Self { dev, written, .. } = self;
        let uploaded = if written > 0 { dev.upload()? } else { 0 };
        Ok(CycleReport { written, uploaded })
    }
}

/// After a sync: writes and uploads a `FlagRaised` record for every flag in `replica.pending_raises`. The caller rebuilds the replica.
pub fn after_sync<D: CycleDevice, K: SecureKeyStore>(dev: &mut D, keys: &K, register: RegisterKey<'_>, replica: &Replica, now_ms: i64) -> Result<CycleReport, CycleError> {
    if !replica.built || replica.pending_raises.is_empty() {
        return Ok(CycleReport::default());
    }
    let mut run = Run::open(dev, keys, register, now_ms)?;
    for (index, raise) in replica.pending_raises.iter().enumerate() {
        let done = flag_raised(&run.actor, &run.log, run.keys, times_at(run.now_ms), raise).map_err(|e| fail(index, "flag_raised", e))?;
        run.adopt(&done.bytes)?;
    }
    run.finish()
}

/// After a command: signs and uploads every write the command left on `ctx.writes`, in order.
pub fn after_handle<D: CycleDevice, K: SecureKeyStore>(dev: &mut D, keys: &K, register: RegisterKey<'_>, replica: &Replica, ctx: &CommandCtx) -> Result<CycleReport, CycleError> {
    if ctx.writes.is_empty() {
        return Ok(CycleReport::default());
    }
    let mut run = Run::open(dev, keys, register, ctx.now_ms)?;
    for (index, write) in ctx.writes.iter().enumerate() {
        let kind = write.get("write").or_else(|| write.get("kind")).and_then(Value::as_str).unwrap_or("");
        match kind {
            "pay_transaction" => pay_transaction(&mut run, replica, write, index)?,
            "flag_closed" => {
                let closed = parse_flag_closed(write).map_err(|e| fail(index, kind, e))?;
                let done = flag_closed(&run.actor, &run.log, run.keys, times_at(run.now_ms), &closed).map_err(|e| fail(index, kind, e))?;
                run.adopt(&done.bytes)?;
            }
            "shift_plan_published" => {
                let rules = rule_set(write, run.now_ms).map_err(|why| fail(index, kind, why))?;
                let done = shift_plan_published(&run.actor, &run.log, run.keys, times_at(run.now_ms), rules).map_err(|e| fail(index, kind, e))?;
                run.adopt(&done.bytes)?;
            }
            "errand_transition" => errand_transition(&mut run, replica, write, index)?,
            "template_published" => template_published(&mut run, replica, write, index)?,
            // md-x-int-own-money2: pay-run events, payment marks, notices to the driver and goal proposals
            k if crate::commands::money::OWNER_RECORD_WRITES.contains(&k) => {
                let bytes = crate::commands::money::build_owner_record(&run.actor, &run.log, run.keys, times_at(run.now_ms), write).map_err(|why| fail(index, k, why))?;
                run.apply_and_adopt(&bytes, index, k)?;
            }
            // ---- md-x-int-own-household: begin ----
            "household_fact" => household_fact(&mut run, write, index)?,
            // ---- md-x-int-own-household: end ----

            // md-x-int-own-home2: the home and day writes (cycle_home2 below)
            "profile_accepted" | "device_approved" | "decision_declined" | "find_open" | "hours_approved" | "day_corrected" => home2_write(&mut run, write, kind, index)?,
            other => return Err(fail(index, other, "write_unsupported")),
        }
    }
    run.finish()
}

fn hex32(value: &Value, key: &str) -> Option<u128> {
    let text = value.get(key)?.as_str()?;
    if text.len() != 32 {
        return None;
    }
    u128::from_str_radix(text, 16).ok()
}

fn i64_of(value: &Value, keys: &[&str]) -> Option<i64> {
    keys.iter().find_map(|k| value.get(*k).and_then(Value::as_i64))
}

/// A pay write from the home commands (`driver`, `occurredMs`) or the money commands (`occurred_unix_ms`, the household's driver).
fn pay_transaction<D: CycleDevice, K: SecureKeyStore>(run: &mut Run<'_, D, K>, replica: &Replica, write: &Value, index: usize) -> Result<(), CycleError> {
    let kind = "pay_transaction";
    let driver = hex32(write, "driver").map(DeviceId::from_u128).or(replica.driver).ok_or_else(|| fail(index, kind, "no_driver"))?;
    let id = EventId::from_u128(hex32(write, "id").ok_or_else(|| fail(index, kind, "the write has no id"))?);
    let occurred = i64_of(write, &["occurredMs", "occurred_unix_ms"]).ok_or_else(|| fail(index, kind, "the write has no time"))?;
    let note = write.get("note").and_then(Value::as_str).ok_or_else(|| fail(index, kind, "the write has no note"))?;
    let entries = write
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| fail(index, kind, "the write has no entries"))?
        .iter()
        .map(|e| {
            let account = e.get("account").and_then(Value::as_u64).and_then(|a| u8::try_from(a).ok())?;
            let side = e.get("side").and_then(Value::as_u64).and_then(|s| u8::try_from(s).ok())?;
            Some((account, side, e.get("minor").and_then(Value::as_i64)?))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| fail(index, kind, "an entry is not (account, side, minor)"))?;
    let who = driver_ref(driver);
    let tx = plain_transaction(&run.actor, who, id, Timestamp::from_unix_millis(occurred), &entries, note).map_err(|e| fail(index, kind, e))?;
    match build_post_transaction(&run.actor, &run.log, run.keys, times_at(run.now_ms), who, &tx) {
        Ok(bytes) => run.apply_and_adopt(&bytes, index, kind),
        // The same id again: the transaction is already in the book (a retry of a command that stopped half way).
        Err(PayWriteError::Book(BookError::IdConflict)) => Ok(()),
        Err(e) => Err(fail(index, kind, e)),
    }
}

/// Runs `f` on the replica's workflow book, or on an empty one when the replica holds none (the writers check a first errand or
/// template against it).
fn with_book<R>(replica: &Replica, f: impl FnOnce(&WorkflowBook) -> R) -> Result<R, String> {
    if let Some(book) = &replica.workflow {
        return Ok(f(book));
    }
    let at = Time::new(8, 0, 0, 0).map_err(|e| e.to_string())?;
    Ok(f(&WorkflowBook::new(WorkflowConfig { zone: ZONE.to_owned(), at, horizon_days: 3 })))
}

fn errand_transition<D: CycleDevice, K: SecureKeyStore>(run: &mut Run<'_, D, K>, replica: &Replica, write: &Value, index: usize) -> Result<(), CycleError> {
    let kind = "errand_transition";
    let errand = EventId::from_u128(hex32(write, "errand").ok_or_else(|| fail(index, kind, "the write has no errand id"))?);
    let to = match write.get("state").and_then(Value::as_str) {
        Some("requested") => ErrandState::Requested,
        Some("cancelled") => ErrandState::Cancelled,
        _ => return Err(fail(index, kind, "the owner writes only requested and cancelled")),
    };
    let at = Timestamp::from_unix_millis(i64_of(write, &["atMs"]).unwrap_or(run.now_ms));
    let built = with_book(replica, |book| build_errand_transition(&run.actor, &run.log, run.keys, times_at(run.now_ms), book, errand, to, None, at));
    let bytes = built.map_err(|why| fail(index, kind, why))?.map_err(|e| fail(index, kind, e))?;
    run.apply_and_adopt(&bytes, index, kind)
}

fn template_published<D: CycleDevice, K: SecureKeyStore>(run: &mut Run<'_, D, K>, replica: &Replica, write: &Value, index: usize) -> Result<(), CycleError> {
    let kind = "template_published";
    let name = write.get("id").and_then(Value::as_str).ok_or_else(|| fail(index, kind, "the write has no id"))?;
    let title = write.get("title").and_then(Value::as_str).ok_or_else(|| fail(index, kind, "the write has no title"))?;
    let steps = write
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| fail(index, kind, "the write has no steps"))?
        .iter()
        .map(|s| {
            let label = s.get("label").and_then(Value::as_str).ok_or("a step has no label")?;
            // md-workflow knows check, choice, number, place, time and photo steps; a free-text step has no kind there.
            let code = match s.get("type").and_then(Value::as_str) {
                Some("yesno") => 0u8,
                Some("number") => 2,
                Some("photo") => 5,
                _ => return Err("this step type is not a workflow step kind"),
            };
            Ok((code, label.to_owned()))
        })
        .collect::<Result<Vec<_>, &str>>()
        .map_err(|why| fail(index, kind, why))?;
    // The checklist's name is the page's text; the template id is made from it, so saving the same name makes the next version.
    let digest = sha256(name.as_bytes());
    let mut id = [0u8; 16];
    id.copy_from_slice(digest.get(..16).ok_or_else(|| fail(index, kind, "hash"))?);
    let id = EventId::from_u128(u128::from_be_bytes(id));
    let at = Timestamp::from_unix_millis(i64_of(write, &["atMs"]).unwrap_or(run.now_ms));
    let built = with_book(replica, |book| build_template_from_parts(&run.actor, &run.log, run.keys, times_at(run.now_ms), book, id, title, &steps, at));
    let bytes = built.map_err(|why| fail(index, kind, why))?.map_err(|e| fail(index, kind, e))?;
    run.apply_and_adopt(&bytes, index, kind)
}

/// The shift plan of a `save_shift` write: `days` is seven `work` or `rest` (Monday first), `start` and `end` are `HH:MM` (an end
/// before the start crosses midnight), `graceMin` the grace; `capH` and `split` have no field in the rule set and are not stored.
fn rule_set(write: &Value, now_ms: i64) -> Result<RuleSet, String> {
    let weekdays = [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];
    let days = write.get("days").and_then(Value::as_array).filter(|d| d.len() == 7).ok_or("days is not seven entries")?;
    let working: Vec<Weekday> = weekdays.iter().zip(days).filter(|(_, d)| d.as_str() == Some("work")).map(|(w, _)| *w).collect();
    let mask = WeekMask::from_days(&working).map_err(|e| e.to_string())?;
    let minute = |key: &str| -> Result<MinuteOfDay, String> {
        let text = write.get(key).and_then(Value::as_str).ok_or_else(|| format!("{key} is missing"))?;
        let (h, m) = text.split_once(':').ok_or_else(|| format!("{key} is not HH:MM"))?;
        let (h, m): (u16, u16) = (h.parse().map_err(|_| format!("{key} is not HH:MM"))?, m.parse().map_err(|_| format!("{key} is not HH:MM"))?);
        if m >= 60 {
            return Err(format!("{key} is not HH:MM"));
        }
        MinuteOfDay::from_hm(h, m).map_err(|e| e.to_string())
    };
    let segment = Segment::new(minute("start")?, minute("end")?).map_err(|e| e.to_string())?;
    let valid_from: Date = match write.get("validFrom").and_then(Value::as_str) {
        Some(text) => text.parse().map_err(|_| "validFrom is not a date".to_owned())?,
        None => local_date(now_ms).ok_or("the time is out of range")?,
    };
    let zone = ZoneId::new(ZONE).map_err(|e| e.to_string())?;
    let mut rules = RuleSet::new(valid_from, mask, vec![segment], zone, Weekday::Monday).map_err(|e| e.to_string())?;
    if let Some(grace) = write.get("graceMin").and_then(Value::as_u64).and_then(|g| u32::try_from(g).ok()) {
        rules = rules.with_grace(Minutes::new(grace));
    }
    Ok(rules)
}

// ---- md-x-int-own-household: begin ----
/// A household fact (place, car, rule, service, delegate, export, end of employment, odometer check) as a record of the owner's chain.
/// md-core has no writer for the kind, so the envelope is built here the way md-core's own writers do: the next sequence, the previous
/// hash and the Lamport clock of the chain, signed through the key store (no user authentication: none of these moves money).
fn household_fact<D: CycleDevice, K: SecureKeyStore>(run: &mut Run<'_, D, K>, write: &Value, index: usize) -> Result<(), CycleError> {
    use md_records::chain::GENESIS;
    use md_records::envelope::Envelope;

    let kind = "household_fact";
    let fact = crate::commands::household::parse_fact_write(write).map_err(|e| fail(index, kind, e))?;
    let raw = run.log.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(run.actor.device).map_err(|e| fail(index, kind, e))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(run.actor.device, last);
            let bytes = raw.get(id).map_err(|e| fail(index, kind, e))?.ok_or_else(|| fail(index, kind, "the last record is missing from the log"))?;
            let prev = Envelope::decode(&bytes).map_err(|e| fail(index, kind, e))?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e| fail(index, kind, e))?, prev.lamport + 1)
        }
    };
    let a = &run.actor;
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times_at(run.now_ms), None, None, &fact)
        .map_err(|e| fail(index, kind, e))?;
    env.signature = run.keys.sign(&env.signing_bytes().map_err(|e| fail(index, kind, e))?, false).map_err(|e| fail(index, kind, e))?;
    let bytes = env.encode().map_err(|e| fail(index, kind, e))?;
    run.apply_and_adopt(&bytes, index, kind)
}
// ---- md-x-int-own-household: end ----

// ---- md-x-int-own-home2: the owner's decisions, find, hours approval and day correction ------------------------------------------

/// Builds the owner's next record of kind `kind`, signed, appends it to the cycle's log and hands it to the device. The log is not
/// asked to validate it (`apply`): a correction names a record of the driver that this log of the owner's own chain does not hold.
fn seal_and_adopt<D: CycleDevice, K: SecureKeyStore, R: RecordKind>(run: &mut Run<'_, D, K>, kind: &R, user_auth: bool, index: usize, label: &str) -> Result<(), CycleError> {
    let a = run.actor;
    let raw = run.log.store();
    let last = raw.last_seq(a.device).map_err(|e| fail(index, label, e))?;
    let (seq, prev_hash, lamport) = match last {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| fail(index, label, e))?.ok_or_else(|| fail(index, label, "the last record is missing"))?;
            let prev = Envelope::decode(&bytes).map_err(|e| fail(index, label, e))?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e| fail(index, label, e))?, prev.lamport + 1)
        }
    };
    let id = RecordId::new(a.device, seq);
    let mut env = Envelope::new(id, lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times_at(run.now_ms), None, None, kind).map_err(|e| fail(index, label, e))?;
    env.signature = run.keys.sign(&env.signing_bytes().map_err(|e| fail(index, label, e))?, user_auth).map_err(|e| fail(index, label, e))?;
    let bytes = env.encode().map_err(|e| fail(index, label, e))?;
    run.log.store().append(id, &bytes).map_err(|e| fail(index, label, e))?;
    run.adopt(&bytes)
}

fn record_id_of(value: &Value) -> Option<RecordId> {
    Some(RecordId::new(DeviceId::from_u128(hex32(value, "device")?), Seq::new(value.get("seq")?.as_u64()?)))
}

fn home2_write<D: CycleDevice, K: SecureKeyStore>(run: &mut Run<'_, D, K>, write: &Value, kind: &str, index: usize) -> Result<(), CycleError> {
    let at = Timestamp::from_unix_millis(i64_of(write, &["atMs"]).unwrap_or(run.now_ms));
    let need = |key: &str| i64_of(write, &[key]).ok_or_else(|| fail(index, kind, format!("the write has no {key}")));
    match kind {
        "profile_accepted" => {
            let terms = TermsAccepted { version: TERMS_VERSION, text_hash: sha256(TERMS_TEXT.as_bytes()), at };
            seal_and_adopt(run, &terms, false, index, kind)
        }
        "device_approved" => {
            let new_device = hex32(write, "newDevice").ok_or_else(|| fail(index, kind, "the write has no newDevice"))?;
            seal_and_adopt(run, &NewDeviceApproval { new_device, old_device: None, at }, false, index, kind)
        }
        "decision_declined" => {
            let request = write.get("request").and_then(record_id_of).ok_or_else(|| fail(index, kind, "the write has no request"))?;
            let reason = write.get("reason").and_then(Value::as_str).unwrap_or_default();
            let correction = Correction::new(request, reason).map_err(|e| fail(index, kind, e))?;
            seal_and_adopt(run, &correction, false, index, kind)
        }
        "find_open" => {
            let session = EventId::from_u128(hex32(write, "session").ok_or_else(|| fail(index, kind, "the write has no session"))?);
            run.dev.open_find(session)
        }
        "hours_approved" => {
            let revision = u32::try_from(need("revision")?).map_err(|e| fail(index, kind, e))?;
            let minutes = u32::try_from(need("workedMinutes")?).map_err(|e| fail(index, kind, e))?;
            let approved = HoursApproved::new(Timestamp::from_unix_millis(need("periodStartMs")?), Timestamp::from_unix_millis(need("periodEndMs")?), revision, minutes, at)
                .map_err(|e| fail(index, kind, e))?;
            seal_and_adopt(run, &approved, true, index, kind)
        }
        _ => {
            let supersedes = write.get("supersedes").and_then(Value::as_array).map(|a| a.iter().filter_map(record_id_of).collect()).unwrap_or_default();
            let reason = write.get("reason").and_then(Value::as_str).unwrap_or_default();
            let corrected = DayCorrected::new(
                Timestamp::from_unix_millis(need("dayMs")?),
                Timestamp::from_unix_millis(need("startMs")?),
                Timestamp::from_unix_millis(need("endMs")?),
                supersedes,
                reason,
                at,
            )
            .map_err(|e| fail(index, kind, e))?;
            seal_and_adopt(run, &corrected, false, index, kind)
        }
    }
}
