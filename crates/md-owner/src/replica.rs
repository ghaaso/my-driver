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
use md_records::cbor::Reader;
use md_records::chain::{Hash, sha256};
use md_records::tags::{Tag, TagOwner};
use md_records::envelope::{Envelope, EnvelopeError};
use md_records::kind::RecordKind;
use md_records::ports::{Appended, Store, StoreError};
use md_flags::x_owner_home::{DEFAULT_FLAG_MARGIN_KMH, DayCorrected, DrivingEvent, HoursApproved, TripEvent, driving_observations, harsh_is_severe};
use md_face::records::{Decision, FallbackOutcome};
use md_face::x_record_kinds::FaceCheckResult;
use md_identity::x_record_kinds::{NewDeviceApproval, TermsAccepted};
use md_integrity::x_record_kinds::NewDeviceChain;
use md_location::x_record_kinds::{EmergencyEvent, FindRecord, HarshDriving};
use md_records::log::Correction;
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

    // md-x-int-own-home2: one field, its parts are in the marked block below.
    pub home2: Home2,
}

// ---- md-x-int-own-home2's part (start) ------------------------------------------------------------------------------------
/// The household's local midnight as Unix milliseconds for a date.
pub fn midnight_ms(date: Date) -> Option<i64> {
    zone().to_timestamp(date.at(0, 0, 0, 0)).ok().map(|t| t.as_millisecond())
}

/// What a decision of the owner is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    /// The driver joined and accepted the terms: the owner accepts the profile (PROF-002).
    Profile,
    /// The driver's new phone started a new chain (INT-16): the owner approves it in person (PROF-010).
    Phone,
}

impl DecisionKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::Phone => "phone",
        }
    }
}

/// Where a decision stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionStatus {
    Pending,
    Accepted,
    Declined,
}

/// One thing the driver's records ask the owner to decide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionEntry {
    /// The page id: `dec-profile-<n>` or `dec-phone-<n>`, n counting from 1 in time order.
    pub id: String,
    pub kind: DecisionKind,
    /// The driver's record that asks.
    pub request: RecordId,
    pub at: Timestamp,
    /// The phone a `Phone` decision is about.
    pub new_device: Option<DeviceId>,
    pub status: DecisionStatus,
}

/// A duty punch the driver wrote (what a day correction supersedes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Punch {
    pub id: RecordId,
    pub start: bool,
    pub at: Timestamp,
}

/// A driver emergency (WATCH-009): kind code 0 accident, 1 breakdown, 2 other, with the fix it carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmergencyNote {
    pub kind: u8,
    pub at_ms: i64,
    pub lat_e7: i32,
    pub lon_e7: i32,
}

/// A harsh driving event the driver's phone recorded (DRIVE-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarshNote {
    pub id: RecordId,
    pub trip: EventId,
    pub kind: u8,
    pub at_ms: i64,
    pub peak_milli_g: u32,
}

/// The newest position a driver record carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastFix {
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub accuracy_m: u32,
    pub at_ms: i64,
}

/// A traffic notice for the owner (TRAF-003), written from the owner's side. No record kind carries it: the host puts the
/// notices the server's outbox delivered here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrafficNotice {
    pub id: String,
    pub text_en: String,
    pub text_ur: String,
    pub urgent: bool,
    pub at_ms: i64,
    pub expires_ms: Option<i64>,
}

/// One position of a find session (FIND-001): the relay's, not a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindPoint {
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub accuracy_m: u32,
}

/// The find session the owner opened. The host sets it when it opens the session on the server and updates the fixes from the
/// relay; the driver's `FindRecord` (read below) says it has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindState {
    pub session: EventId,
    pub started_ms: i64,
    pub driver: Option<FindPoint>,
    pub own: Option<FindPoint>,
}

/// Everything md-x-int-own-home2 reads from the records or is given by the host.
#[derive(Clone, Debug, Default)]
pub struct Home2 {
    pub decisions: Vec<DecisionEntry>,
    pub punches: Vec<Punch>,
    pub day_corrections: Vec<DayCorrected>,
    pub hours_approved: Vec<HoursApproved>,
    pub emergencies: Vec<EmergencyNote>,
    pub harsh: Vec<HarshNote>,
    /// The driver's face-check results: time and state (`verified`, `verifiedByEmployer` or `flag`).
    pub face_checks: Vec<(i64, &'static str)>,
    pub last_fix: Option<LastFix>,
    /// Find sessions the driver's phone closed (its `FindRecord` is in the log).
    pub find_closed: BTreeSet<EventId>,
    /// Set by the host, not read from records.
    pub traffic: Vec<TrafficNotice>,
    pub find: Option<FindState>,
    owner_terms: Vec<Timestamp>,
    approved_devices: BTreeSet<DeviceId>,
    declined: BTreeSet<RecordId>,
}

/// Tag and schema version of md-driver's `DriverAction` (Identity block, offset 90, version 1; `fold_duty.rs` there). md-owner does not
/// depend on md-driver, so the owner reads only the first field, the action's name, from the payload bytes.
const DRIVER_ACTION_TAG: Tag = Tag::new(TagOwner::Identity, 90);
const DRIVER_ACTION_VERSION: u16 = 1;
/// The name md-driver gives the profile the driver app sent (`ACTION_PROFILE_SENT`).
const ACTION_PROFILE_SENT: &str = "profile_sent";

/// Whether `env` is the driver's `profile_sent` action. A payload that does not read that way is not one.
fn is_profile_sent(env: &Envelope) -> bool {
    if env.tag != DRIVER_ACTION_TAG || env.schema_version != DRIVER_ACTION_VERSION {
        return false;
    }
    let mut r = Reader::new(&env.payload);
    r.array(3).is_ok() && r.text().is_ok_and(|what| what == ACTION_PROFILE_SENT)
}

impl Home2 {
    /// Reads one record. Only the kinds this unit knows are looked at; the caller has checked the chain and the household.
    fn fold(&mut self, env: &Envelope, from_owner: bool) -> Result<(), EnvelopeError> {
        let (tag, version, wall) = (env.tag, env.schema_version, env.times.wall);
        if from_owner {
            if tag == TermsAccepted::TAG && version == TermsAccepted::SCHEMA_VERSION {
                self.owner_terms.push(wall);
            } else if tag == NewDeviceApproval::TAG && version == NewDeviceApproval::SCHEMA_VERSION {
                self.approved_devices.insert(DeviceId::from_u128(env.payload_as::<NewDeviceApproval>()?.new_device));
            } else if tag == Correction::TAG && version == Correction::SCHEMA_VERSION {
                self.declined.insert(env.payload_as::<Correction>()?.superseded());
            } else if tag == HoursApproved::TAG && version == HoursApproved::SCHEMA_VERSION {
                self.hours_approved.push(env.payload_as::<HoursApproved>()?);
            } else if tag == DayCorrected::TAG && version == DayCorrected::SCHEMA_VERSION {
                self.day_corrections.push(env.payload_as::<DayCorrected>()?);
            }
            return Ok(());
        }
        if let Some(place) = env.place {
            let fix = LastFix { lat_e7: place.position.lat().e7(), lon_e7: place.position.lon().e7(), accuracy_m: place.accuracy.get(), at_ms: wall.unix_millis() };
            if self.last_fix.is_none_or(|f| f.at_ms <= fix.at_ms) {
                self.last_fix = Some(fix);
            }
        }
        if tag == DutyStarted::TAG && version == DutyStarted::SCHEMA_VERSION {
            self.punches.push(Punch { id: env.id, start: true, at: env.payload_as::<DutyStarted>()?.record.at });
        } else if tag == DutyEnded::TAG && version == DutyEnded::SCHEMA_VERSION {
            self.punches.push(Punch { id: env.id, start: false, at: env.payload_as::<DutyEnded>()?.record.at });
        } else if (tag == TermsAccepted::TAG && version == TermsAccepted::SCHEMA_VERSION) || is_profile_sent(env) {
            // The driver's profile asks for the owner's answer once: `profile_sent` (the driver app writes it when it sends the profile,
            // before the owner has accepted) and the driver's later `TermsAccepted` (written at contract signing) share one decision.
            // A feed with only a `TermsAccepted` still gets its decision from it.
            if !self.decisions.iter().any(|d| d.kind == DecisionKind::Profile) {
                self.decisions.push(DecisionEntry { id: "dec-profile-1".to_owned(), kind: DecisionKind::Profile, request: env.id, at: wall, new_device: None, status: DecisionStatus::Pending });
            }
        } else if tag == NewDeviceChain::TAG && version == NewDeviceChain::SCHEMA_VERSION {
            let chain = env.payload_as::<NewDeviceChain>()?;
            let n = self.decisions.iter().filter(|d| d.kind == DecisionKind::Phone).count() + 1;
            self.decisions.push(DecisionEntry {
                id: format!("dec-phone-{n}"),
                kind: DecisionKind::Phone,
                request: env.id,
                at: wall,
                new_device: Some(DeviceId::from_u128(chain.new_device)),
                status: DecisionStatus::Pending,
            });
        } else if tag == EmergencyEvent::TAG && version == EmergencyEvent::SCHEMA_VERSION {
            let e = env.payload_as::<EmergencyEvent>()?;
            self.emergencies.push(EmergencyNote { kind: e.kind, at_ms: wall.unix_millis(), lat_e7: e.fix.lat_e7, lon_e7: e.fix.lon_e7 });
        } else if tag == HarshDriving::TAG && version == HarshDriving::SCHEMA_VERSION {
            let h = env.payload_as::<HarshDriving>()?;
            self.harsh.push(HarshNote { id: env.id, trip: h.trip, kind: h.kind, at_ms: wall.unix_millis(), peak_milli_g: h.peak_milli_g });
        } else if tag == FaceCheckResult::TAG && version == FaceCheckResult::SCHEMA_VERSION {
            let check = env.payload_as::<FaceCheckResult>()?.check;
            let state = match (check.decision, check.fallback) {
                (Decision::Pass, _) => "verified",
                (Decision::Fail, FallbackOutcome::VerifiedByEmployer) => "verifiedByEmployer",
                (Decision::Fail, FallbackOutcome::NotUsed) => "flag",
            };
            self.face_checks.push((check.at.unix_millis(), state));
        } else if tag == FindRecord::TAG && version == FindRecord::SCHEMA_VERSION {
            self.find_closed.insert(env.payload_as::<FindRecord>()?.session);
        }
        Ok(())
    }

    /// After every record was read: what the owner's records settled.
    fn settle(&mut self) {
        for d in &mut self.decisions {
            let answered = match d.kind {
                DecisionKind::Profile => self.owner_terms.iter().any(|t| *t >= d.at),
                DecisionKind::Phone => d.new_device.is_some_and(|n| self.approved_devices.contains(&n)),
            };
            d.status = if answered {
                DecisionStatus::Accepted
            } else if self.declined.contains(&d.request) {
                DecisionStatus::Declined
            } else {
                DecisionStatus::Pending
            };
        }
    }

    /// The driving flags (DRIVE-004) the driver's harsh events raise: one per severe event, citing it.
    fn driving_observations(&self, level: IntegrityLevel) -> Vec<Observation> {
        let events: Vec<TripEvent> = self
            .harsh
            .iter()
            .map(|h| TripEvent { at: Timestamp::from_unix_millis(h.at_ms), event: DrivingEvent::Harsh { severe: harsh_is_severe(h.kind, h.peak_milli_g) }, trip_records: vec![h.id] })
            .collect();
        driving_observations(&events, DEFAULT_FLAG_MARGIN_KMH, level)
    }

    /// WF-04: a corrected day is the correction's one session in place of the day's sessions; a later correction of the same day
    /// replaces an earlier one.
    fn apply_corrections(&self, sessions: &mut Vec<Session>) {
        let mut ordered: Vec<&DayCorrected> = self.day_corrections.iter().collect();
        ordered.sort_by_key(|c| c.at());
        for c in ordered {
            let day = local_date(c.day_start().unix_millis());
            sessions.retain(|s| local_date(s.start.unix_millis()) != day);
            sessions.push(Session::new(c.start(), Some(c.end())));
        }
        sessions.sort_by_key(|s| s.start);
    }
}
// ---- md-x-int-own-home2's part (end) --------------------------------------------------------------------------------------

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
            out.home2.fold(env, from_owner).map_err(payload_err)?; // md-x-int-own-home2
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

        out.home2.settle(); // md-x-int-own-home2
        out.home2.apply_corrections(&mut out.sessions); // md-x-int-own-home2

        // The shift plans, one version per start date, oldest first.
        for (_, plan) in plans {
            out.rules.add(plan).map_err(|_| ReplicaError::Rules)?;
        }

        // The flag rule (it runs on the owner phone only): a mock fix at a duty start is a flag, and the duty-start record is
        // its evidence.
        let engine = FlagEngine::new(Host::Employer).map_err(ReplicaError::Flag)?;
        let mut observations: Vec<Observation> = starts
            .iter()
            .filter(|(_, s)| s.record.fix.is_mock)
            .map(|(id, s)| Observation::new(FlagKind::MockLocation, s.record.at, driver_level, vec![*id]))
            .collect();
        observations.extend(out.home2.driving_observations(driver_level)); // md-x-int-own-home2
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
