//! Owner unit: md-x-int-owner-core
//! `Replica`: the owner's read models, built from the household's records. The first fields below are what the day and money views
//! read (declared by md-x-int-skel so those units build `Replica` values directly); md-x-int-owner-core adds the rest (the flags, the
//! evidence notes, the household facts) and the builder `Replica::from_records`.
//!
//! The records given to the builder were checked (signature, chain, household) by the log that stored them; the builder decodes
//! them and trusts the signatures, but it never trusts a record to be of the right role: owner-only kinds (shift plan, flag raised,
//! flag closed, pay-book transaction) are read only from the owner's own device, and duty records only from other devices.
//! `Replica::default()` is a replica that was never built (`built == false`): the home views answer `notBuilt` for it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use jiff::tz::{Offset, TimeZone};
use md_attendance::duty::DutyStarted;
use md_attendance::hours::{DayOff, Session};
use md_attendance::rules::{RuleBook, RuleSet};
use md_attendance::trips::Trip;
use md_attendance::x_record_kinds::{DutyEnded, ShiftPlanPublished};
use md_core::store::HouseholdStore;
use md_core::x_pay::{PayReplica, PayWriteError};
use md_core::x_workflow::WorkflowBook;
use crate::commands::household::HouseholdPart; // md-x-int-own-household
use md_flags::engine::{FlagEngine, FlagError, FlagKind, Grade, Host, IntegrityLevel, Observation};
use md_flags::x_record_kinds::{CitedMedia, FlagClosed, FlagRaised};
use md_ledger::book::deduction_id;
use md_ledger::x_record_kinds_2::PayBookTransaction;
use md_records::chain::{Hash, sha256};
use md_records::envelope::{Envelope, EnvelopeError};
use md_records::kind::RecordKind;
use md_records::ports::{Appended, Store, StoreError};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use serde_json::Value;

/// The owner pages show whole rupees; the pay book keeps paisa (`md_types::money::Money` is minor units).
pub const PAISA_PER_PKR: i64 = 100;

/// Pay-book account codes of a deduction (`md_core::x_pay::account_from`): the driver's wages payable is debited and the
/// household's "deductions recovered" income account is credited, the same amount on both sides.
pub const ACCT_DEDUCTIONS_RECOVERED: u8 = 3;
pub const ACCT_WAGES_PAYABLE: u8 = 7;

/// The household is in Pakistan: every time the pages show is `+05:00` (stand-in convention).
const LOCAL_OFFSET_HOURS: i8 = 5;

/// What became of a flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagStatus {
    Open,
    /// Closed with no deduction (`dismiss_flag`): a `FlagClosed` record and no pay transaction.
    Dismissed,
    /// Closed with a deduction (`confirm_deduction`): a `FlagClosed` record and the pay transaction `deduction_id(flag)`; the
    /// amount is what that transaction debits the driver's wages, in paisa.
    Confirmed { minor: i64 },
}

impl FlagStatus {
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Open)
    }

    /// The status string of the stand-in shape.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Dismissed => "dismissed",
            Self::Confirmed { .. } => "confirmed",
        }
    }
}

/// One flag of the household, from the owner phone's flag rule or from a `FlagRaised` record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagEntry {
    pub id: EventId,
    pub kind: FlagKind,
    pub grade: Grade,
    pub level: IntegrityLevel,
    pub at: Timestamp,
    /// The records the flag cites, as evidence.
    pub records: Vec<RecordId>,
    pub media: Vec<CitedMedia>,
    pub status: FlagStatus,
    /// When the flag was closed, if it was.
    pub closed_at: Option<Timestamp>,
    /// Whether a `FlagRaised` record for it is already in the log (else it is in `Replica::pending_raises`).
    pub raised_written: bool,
}

/// What the evidence view says about one record: its time, a label and a plain value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordNote {
    pub at: Timestamp,
    pub label_en: String,
    pub label_ur: String,
    pub value: String,
}

#[derive(Default)]
pub struct Replica {
    pub rules: RuleBook,
    pub sessions: Vec<Session>,
    pub trips: Vec<Trip>,
    /// Holidays and leave by day; a day not listed is an ordinary day.
    pub off: BTreeMap<Date, DayOff>,
    /// The pay book: one posting device's chain.
    pub pay: Option<PayReplica>,
    pub workflow: Option<WorkflowBook>,

    // ---- md-x-int-owner-core's part ----------------------------------------------------------------------------------
    /// True once `from_records` built it. A replica that was never built answers `notBuilt` for the home views and
    /// `not_built` for the home commands.
    pub built: bool,
    /// The clock the views read, Unix milliseconds.
    pub now_ms: i64,
    pub household: Option<HouseholdId>,
    pub owner: Option<DeviceId>,
    /// The household's driver device: the first other device that wrote a record.
    pub driver: Option<DeviceId>,
    /// The wall time of the newest record the driver's device wrote.
    pub last_driver_record_ms: Option<i64>,
    /// Whether the owner published a shift plan (`rules` holds it).
    pub shift_plan_published: bool,
    /// Every flag, oldest first.
    pub flags: Vec<FlagEntry>,
    /// Flags the rule found that have no `FlagRaised` record in the log yet: the host writes them with the owner's key.
    pub pending_raises: Vec<FlagRaised>,
    /// A line for every record a flag cites.
    pub notes: BTreeMap<RecordId, RecordNote>,
    /// Per device: whether the records held show an unbroken chain (sequence and previous hash).
    pub chain_ok: BTreeMap<DeviceId, bool>,
    /// A deduction amount the owner's rules propose for a kind of flag, in whole rupees. Empty by default: no document
    /// defines one, so a flag has no proposed amount (`amount: null`) and the owner types the figure in.
    pub proposals: BTreeMap<FlagKind, i64>,

    // ---- md-x-int-own-money2: pay runs, payment marks, notices to the driver, expense claims, goals and the reward budget -------
    pub money2: crate::views::money::Money2,
    // ---- md-x-int-own-household: begin ----
    /// The household facts (places, cars, rules, delegates, ...) and breach records the owner wrote.
    pub hh: HouseholdPart,
    // ---- md-x-int-own-household: end ----
}

/// What a command may use besides the replica: the time and the record writes it asks the host to apply.
#[derive(Clone, Debug, Default)]
pub struct CommandCtx {
    pub now_ms: i64,
    /// Record writes the command requests, as JSON, in order.
    pub writes: Vec<Value>,
}

/// Why the replica could not be built from the records given.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReplicaError {
    #[error("record {index} is not a valid envelope: {error}")]
    Envelope { index: usize, error: EnvelopeError },
    #[error("record {index} (kind {tag}) has a payload that does not decode: {error}")]
    Payload { index: usize, tag: u16, error: EnvelopeError },
    #[error("record {index} belongs to another household")]
    WrongHousehold { index: usize },
    #[error("a record could not be encoded for hashing")]
    Hash,
    #[error("the flag rule refused: {0}")]
    Flag(FlagError),
    #[error("the pay book is not valid: {0}")]
    Pay(PayWriteError),
    #[error("the pay-book records could not be held: {0}")]
    Store(StoreError),
    #[error("the shift plans do not form a rule book")]
    Rules,
}

/// A bare in-memory `Store` so the pay-book chain can be read with md-core's own code (`PayReplica::from_store`).
#[derive(Default)]
struct MemStore(RefCell<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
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

/// The id of a flag the rule found: the same kind, time and evidence always give the same id, on every phone and every run.
pub fn derived_flag_id(kind: FlagKind, at: Timestamp, evidence: &[RecordId]) -> EventId {
    let mut input = b"md-owner-flag-v1".to_vec();
    input.extend_from_slice(format!("{kind:?}").as_bytes());
    input.extend_from_slice(&at.unix_millis().to_be_bytes());
    for id in evidence {
        input.extend_from_slice(&id.device().as_u128().to_be_bytes());
        input.extend_from_slice(&id.seq().get().to_be_bytes());
    }
    let digest = sha256(&input);
    let mut id = [0u8; 16];
    id.copy_from_slice(&digest[..16]);
    EventId::from_u128(u128::from_be_bytes(id))
}

/// The id the pages and commands use for a flag: `f-` and 32 hex digits.
pub fn flag_page_id(id: EventId) -> String {
    format!("f-{:032x}", id.as_u128())
}

/// The flag id of a page or command id (`f-<32 hex>`; the bare 32 hex digits are accepted too).
pub fn parse_flag_id(text: &str) -> Option<EventId> {
    let digits = text.strip_prefix("f-").unwrap_or(text);
    if digits.len() != 32 {
        return None;
    }
    u128::from_str_radix(digits, 16).ok().map(EventId::from_u128)
}

fn zone() -> TimeZone {
    Offset::constant(LOCAL_OFFSET_HOURS).to_time_zone()
}

/// The pages' time form: ISO 8601 with the household's fixed `+05:00`; empty for a time out of range.
pub fn iso_time(at_ms: i64) -> String {
    jiff::Timestamp::from_millisecond(at_ms).map_or_else(
        |_| String::new(),
        |ts| {
            let t = zone().to_datetime(ts);
            format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}+05:00", t.year(), t.month(), t.day(), t.hour(), t.minute(), t.second())
        },
    )
}

/// The household's local date of an instant.
pub fn local_date(at_ms: i64) -> Option<Date> {
    jiff::Timestamp::from_millisecond(at_ms).ok().map(|ts| zone().to_datetime(ts).date())
}

/// A record seen while reading, kept until every record has been seen.
struct Seen {
    id: RecordId,
    wall: i64,
    place: Option<(i32, i32)>,
}

impl Replica {
    /// Builds the replica of `household` as the owner device `owner` holds it. `records` are encoded envelopes (any order, any
    /// device); `now` is the clock the views read. The flag rule runs here: a driver duty start with a mock fix raises a
    /// `MockLocation` flag, graded by the driver device's integrity level (`Software` until an attestation is known).
    pub fn from_records(owner: DeviceId, household: HouseholdId, records: &[Vec<u8>], now: Timestamp) -> Result<Self, ReplicaError> {
        Self::from_records_at_level(owner, household, records, now, IntegrityLevel::Software)
    }

    /// `from_records` with the integrity level the driver's device had when it wrote the records.
    pub fn from_records_at_level(
        owner: DeviceId,
        household: HouseholdId,
        records: &[Vec<u8>],
        now: Timestamp,
        driver_level: IntegrityLevel,
    ) -> Result<Self, ReplicaError> {
        let mut envs: Vec<Envelope> = Vec::with_capacity(records.len());
        for (index, bytes) in records.iter().enumerate() {
            let env = Envelope::decode(bytes).map_err(|error| ReplicaError::Envelope { index, error })?;
            if env.household != household {
                return Err(ReplicaError::WrongHousehold { index });
            }
            envs.push(env);
        }
        envs.sort_by_key(|e| (e.times.wall.unix_millis(), e.id.device().as_u128(), e.id.seq().get()));

        let mut out = Self { built: true, now_ms: now.unix_millis(), household: Some(household), owner: Some(owner), ..Self::default() };

        let mut seen: Vec<Seen> = Vec::new();
        let mut starts: Vec<(RecordId, DutyStarted)> = Vec::new();
        let mut ends: Vec<DutyEnded> = Vec::new();
        let mut plans: BTreeMap<Date, RuleSet> = BTreeMap::new();
        let mut raised: Vec<FlagRaised> = Vec::new();
        let mut closed: BTreeMap<EventId, FlagClosed> = BTreeMap::new();
        let mut chains: BTreeMap<DeviceId, Vec<(u64, Hash, Hash)>> = BTreeMap::new();
        let pay_store = MemStore::default();
        let mut pay_debits: BTreeMap<EventId, i64> = BTreeMap::new();
        let mut any_pay = false;

        for (index, env) in envs.iter().enumerate() {
            let device = env.id.device();
            let from_owner = device == owner;
            let hash = env.hash().map_err(|_| ReplicaError::Hash)?;
            chains.entry(device).or_default().push((env.id.seq().get(), env.prev_hash, hash));
            if !from_owner {
                out.driver.get_or_insert(device);
                if out.driver == Some(device) {
                    out.last_driver_record_ms = Some(env.times.wall.unix_millis());
                }
            }
            let payload_err = |error: EnvelopeError| ReplicaError::Payload { index, tag: env.tag.get(), error };
            let mut place = env.place.map(|f| (f.position.lat().e7(), f.position.lon().e7()));
            // A record of another schema version than this build reads is kept in the chain check but not interpreted.
            let (tag, version) = (env.tag, env.schema_version);
            if !from_owner && tag == DutyStarted::TAG && version == DutyStarted::SCHEMA_VERSION {
                let started = env.payload_as::<DutyStarted>().map_err(payload_err)?;
                place = place.or(Some((started.record.fix.pos.lat().e7(), started.record.fix.pos.lon().e7())));
                starts.push((env.id, started));
            } else if !from_owner && tag == DutyEnded::TAG && version == DutyEnded::SCHEMA_VERSION {
                ends.push(env.payload_as::<DutyEnded>().map_err(payload_err)?);
            } else if from_owner && tag == ShiftPlanPublished::TAG && version == ShiftPlanPublished::SCHEMA_VERSION {
                let plan = env.payload_as::<ShiftPlanPublished>().map_err(payload_err)?;
                // Read in time order, so a later plan with the same start date replaces the earlier one.
                plans.insert(plan.0.valid_from(), plan.0);
            } else if from_owner && tag == FlagRaised::TAG && version == FlagRaised::SCHEMA_VERSION {
                raised.push(env.payload_as::<FlagRaised>().map_err(payload_err)?);
            } else if from_owner && tag == FlagClosed::TAG && version == FlagClosed::SCHEMA_VERSION {
                let c = env.payload_as::<FlagClosed>().map_err(payload_err)?;
                closed.insert(c.flag, c);
            } else if from_owner && tag == PayBookTransaction::TAG && version == PayBookTransaction::SCHEMA_VERSION {
                let tx = env.payload_as::<PayBookTransaction>().map_err(payload_err)?;
                let debited: i64 =
                    tx.entries.iter().filter(|(code, side, _)| *code == ACCT_WAGES_PAYABLE && *side == 0).map(|(_, _, m)| m.minor()).sum();
                pay_debits.insert(tx.id, debited);
                let bytes = env.encode().map_err(|_| ReplicaError::Hash)?;
                pay_store.append(env.id, &bytes).map_err(ReplicaError::Store)?;
                any_pay = true;
            // ---- md-x-int-own-household: begin ----
            } else if from_owner {
                out.hh.fold(env).map_err(payload_err)?;
            // ---- md-x-int-own-household: end ----
            }
            // md-x-int-own-money2
            crate::views::money::fold_money2(&mut out.money2, env, from_owner).map_err(payload_err)?;
            seen.push(Seen { id: env.id, wall: env.times.wall.unix_millis(), place });
        }
        out.shift_plan_published = !plans.is_empty();
        out.hh.records = envs.len(); // md-x-int-own-household

        // The chains: a record that directly follows another of its device holds the hash of that predecessor.
        for (device, mut list) in chains {
            list.sort_by_key(|(seq, _, _)| *seq);
            let ok = list.windows(2).all(|w| w[1].0 != w[0].0 + 1 || w[1].1 == w[0].2);
            out.chain_ok.insert(device, ok);
        }

        // Sessions: each start opens one; an end closes the latest session that began before it and is still open.
        starts.sort_by_key(|(_, s)| s.record.at);
        out.sessions = starts.iter().map(|(_, s)| Session::new(s.record.at, None)).collect();
        ends.sort_by_key(|e| e.record.at);
        for end in &ends {
            if let Some(open) = out.sessions.iter_mut().rev().find(|s| s.end.is_none() && s.start <= end.record.at) {
                open.end = Some(end.record.at);
            }
        }

        // The shift plans, one version per start date, oldest first.
        for (_, plan) in plans {
            out.rules.add(plan).map_err(|_| ReplicaError::Rules)?;
        }

        // The flag rule (it runs on the owner phone only): a mock fix at a duty start is a flag, and the duty-start record is
        // its evidence.
        let engine = FlagEngine::new(Host::Employer).map_err(ReplicaError::Flag)?;
        let observations: Vec<Observation> = starts
            .iter()
            .filter(|(_, s)| s.record.fix.is_mock)
            .map(|(id, s)| Observation::new(FlagKind::MockLocation, s.record.at, driver_level, vec![*id]))
            .collect();
        let found = engine.evaluate(&observations).map_err(ReplicaError::Flag)?;

        let mut entries: BTreeMap<EventId, FlagEntry> = BTreeMap::new();
        for flag in &found {
            let id = derived_flag_id(flag.kind(), flag.at(), flag.evidence());
            entries.insert(
                id,
                FlagEntry {
                    id,
                    kind: flag.kind(),
                    grade: flag.grade(),
                    level: flag.level(),
                    at: flag.at(),
                    records: flag.evidence().to_vec(),
                    media: Vec::new(),
                    status: FlagStatus::Open,
                    closed_at: None,
                    raised_written: false,
                },
            );
        }
        // Flags the owner already wrote take over the entry of the same id (their media), or stand alone.
        for r in &raised {
            let entry = entries.entry(r.flag).or_insert_with(|| FlagEntry {
                id: r.flag,
                kind: r.kind,
                grade: r.grade,
                level: r.level,
                at: r.at,
                records: r.records.clone(),
                media: Vec::new(),
                status: FlagStatus::Open,
                closed_at: None,
                raised_written: true,
            });
            entry.raised_written = true;
            entry.media = r.media.clone();
        }
        for entry in entries.values_mut() {
            if let Some(c) = closed.get(&entry.id) {
                entry.closed_at = Some(c.close.closed_at);
                entry.status = match pay_debits.get(&deduction_id(entry.id)) {
                    Some(minor) => FlagStatus::Confirmed { minor: *minor },
                    None => FlagStatus::Dismissed,
                };
            }
            if !entry.raised_written {
                out.pending_raises.push(FlagRaised {
                    flag: entry.id,
                    kind: entry.kind,
                    grade: entry.grade,
                    level: entry.level,
                    at: entry.at,
                    records: entry.records.clone(),
                    media: entry.media.clone(),
                });
            }
        }
        out.flags = entries.into_values().collect();
        out.flags.sort_by_key(|f| (f.at, f.id));

        // A line for every record a flag cites.
        let cited: BTreeSet<RecordId> = out.flags.iter().flat_map(|f| f.records.iter().copied()).collect();
        for s in seen.iter().filter(|s| cited.contains(&s.id)) {
            out.notes.insert(s.id, note_of(&envs, s));
        }

        if any_pay {
            let hs = HouseholdStore::new(pay_store, household);
            out.pay = Some(PayReplica::from_store(&hs, owner).map_err(ReplicaError::Pay)?);
        }
        Ok(out)
    }

    /// The flag with this page id (`f-<hex>`), if the household has it.
    pub fn flag(&self, page_id: &str) -> Option<&FlagEntry> {
        let id = parse_flag_id(page_id)?;
        self.flags.iter().find(|f| f.id == id)
    }
}

fn note_of(envs: &[Envelope], s: &Seen) -> RecordNote {
    let at = Timestamp::from_unix_millis(s.wall);
    let place = s.place.map(|(lat, lon)| format!("{:.5}, {:.5}", f64::from(lat) / 1e7, f64::from(lon) / 1e7)).unwrap_or_default();
    let Some(env) = envs.iter().find(|e| e.id == s.id) else {
        return RecordNote { at, label_en: "Record".to_owned(), label_ur: "ریکارڈ".to_owned(), value: String::new() };
    };
    if env.tag == DutyStarted::TAG
        && let Ok(started) = env.payload_as::<DutyStarted>()
    {
        let fix = &started.record.fix;
        let mut value = place;
        if let Some(a) = fix.accuracy {
            value.push_str(&format!(" (accuracy {} m)", a.get()));
        }
        if fix.is_mock {
            value.push_str(", the phone reported a mock location");
        }
        return RecordNote { at: started.record.at, label_en: "Duty started".to_owned(), label_ur: "ڈیوٹی شروع".to_owned(), value };
    }
    if env.tag == DutyEnded::TAG {
        return RecordNote { at, label_en: "Duty ended".to_owned(), label_ur: "ڈیوٹی ختم".to_owned(), value: place };
    }
    RecordNote { at, label_en: format!("Record of type {}", env.tag.get()), label_ur: format!("ریکارڈ، قسم {}", env.tag.get()), value: place }
}
