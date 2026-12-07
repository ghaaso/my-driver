//! Owner unit: md-x-core-workflow
//! Module `x_workflow` of md-core: checklists and errands on the phone (WF-01, WF-15, WF-21, WF-22). The owner publishes a
//! template as a record; the driver phone merges it, materialises its instances within the horizon and writes answers and the
//! finish as records; errand moves are records too, and a move that `replay_errand` refuses is refused on merge (and before
//! signing) with nothing changed. Writes follow x_records.rs (role rule before signing, sign through `SecureKeyStore`, apply
//! through `HouseholdStore::apply`). The record kinds are flat structs (md-workflow x_record_kinds.rs); each domain value
//! converts to its kind and back in one function each way here. Numeric codes are append-only.
//!
//! Builder-designed (no document defines them): step-kind codes equal answer-kind codes (0 check, 1 choice, 2 number, 3 place,
//! 4 time, 5 photo); `TemplatePublished` carries no options, ranges or binding, so a record's steps come back with default
//! options and every published template runs daily at `WorkflowConfig::at` in `zone` from the local day it was published;
//! errand moves to Requested and Cancelled are the owner device's, every other move the driver device's; reason codes follow
//! the `Reason` order.

// Each write names the actor, the log, the key store, the times, the book and the record's own parts: that is what the phone app passes.
#![allow(clippy::too_many_arguments)]

use std::collections::BTreeMap;

use jiff::civil::Date;
pub use jiff::civil::Time;
use md_attendance::geofence::MAX_CONFIDENT_ACCURACY_M;
use md_attendance::leave::LeaveBook;
use md_attendance::rules::RuleBook;
use md_records::cbor::CborError;
use md_records::chain::GENESIS;
use md_records::envelope::{Envelope, EnvelopeError, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_types::ids::{EventId, RecordId, Seq};
use md_types::time::Timestamp;
use md_workflow::errands::{Errand, ErrandError, ErrandId, ErrandState, Reason};
use md_workflow::instances::{Answer, GapFlag, Instance, PhotoCapture, PhotoSource, PhotoState, materialise as materialise_instances};
use md_workflow::schedules::{End, Recurrence, Schedule, ScheduleError};
use md_workflow::templates::{Binding, Step, StepKind, TemplateCatalog, TemplateDraft, TemplateError, TemplateId};
use md_workflow::transitions::{TransitionError, replay_errand};
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished, TemplatePublished};

use crate::ports::SecureKeyStore;
use crate::session::SessionError;
use crate::store::{Committed, HouseholdStore};
use crate::x_records::{Actor, DeviceRole, RecordWriteError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WorkflowError {
    #[error("a {role:?} device may not write {what}")]
    RoleRefused { role: DeviceRole, what: &'static str },
    #[error("{what} was signed by a device that is not the {want:?} device (or one this phone does not know)")]
    WrongSigner { what: &'static str, want: DeviceRole },
    #[error("the record could not be written: {0}")]
    Write(RecordWriteError),
    #[error("the record is invalid: {0}")]
    Envelope(EnvelopeError),
    #[error("the log refused: {0}")]
    Log(Box<SessionError>),
    #[error("a workflow record does not decode: {0}")]
    Undecodable(&'static str),
    #[error("the errand move is refused: {0}")]
    Transition(TransitionError<ErrandState>),
    #[error("the errand move is refused: {0}")]
    Errand(ErrandError),
    #[error("an errand starts as requested")]
    NotRequested,
    #[error("template version {got} is not the next one ({expected})")]
    TemplateVersion { expected: u32, got: u32 },
    #[error("the template is refused: {0}")]
    Template(TemplateError),
    #[error("the schedule is refused: {0}")]
    Schedule(ScheduleError),
    #[error("this phone has no such instance")]
    UnknownInstance,
    #[error("the instance has no such step")]
    UnknownStep,
    #[error("the answer does not belong to that step")]
    WrongAnswerKind,
    #[error("the instance is already finished")]
    AlreadyFinished,
    #[error("a date is out of range")]
    BadDate,
}

fn log(e: SessionError) -> WorkflowError {
    WorkflowError::Log(Box::new(e))
}

// ---- conversions: domain value <-> record kind (one each way) ----

/// Step kind code of `Step` (the same codes as answers).
pub fn step_code(step: &Step) -> u8 {
    match step.kind {
        StepKind::Check => 0,
        StepKind::Choice { .. } => 1,
        StepKind::Number { .. } => 2,
        StepKind::Place { .. } => 3,
        StepKind::Time => 4,
        StepKind::Photo { .. } => 5,
    }
}

fn step_from_code(code: u8, label: &str) -> Result<Step, WorkflowError> {
    let kind = match code {
        0 => StepKind::Check,
        1 => StepKind::Choice { options: vec!["yes".to_owned(), "no".to_owned()] },
        2 => StepKind::Number { unit: String::new(), min: 0, max: 1_000_000 },
        3 => StepKind::Place { accuracy_m: MAX_CONFIDENT_ACCURACY_M },
        4 => StepKind::Time,
        5 => StepKind::Photo { min_count: 1, camera_only: true },
        _ => return Err(WorkflowError::Undecodable("unknown step kind")),
    };
    Ok(Step::new(label, kind, true))
}

/// A draft as the record that publishes it at `version`.
pub fn template_to_record(id: EventId, version: u32, draft: &TemplateDraft, at: Timestamp) -> TemplatePublished {
    TemplatePublished { template: id, version, title: draft.name.clone(), steps: draft.steps.iter().map(|s| (step_code(s), s.label.clone())).collect(), at }
}

/// The draft a record publishes, bound as `binding` says.
pub fn template_from_record(r: &TemplatePublished, binding: Binding) -> Result<TemplateDraft, WorkflowError> {
    let steps = r.steps.iter().map(|(k, label)| step_from_code(*k, label)).collect::<Result<Vec<_>, _>>()?;
    Ok(TemplateDraft { name: r.title.clone(), steps, binding })
}

/// The answer as the record that holds it.
pub fn answer_to_record(instance: EventId, step: u32, answer: &Answer, at: Timestamp) -> InstanceAnswer {
    let (kind, value) = match answer {
        Answer::Check(b) => (0, i64::from(*b)),
        Answer::Choice(i) => (1, i64::try_from(*i).unwrap_or(i64::MAX)),
        Answer::Number(n) => (2, *n),
        Answer::Place { accuracy_m } => (3, i64::from(*accuracy_m)),
        Answer::Time(t) => (4, t.unix_millis()),
        Answer::Photos(p) => (5, i64::try_from(p.iter().filter(|c| matches!(c.state, PhotoState::Stored { .. })).count()).unwrap_or(i64::MAX)),
    };
    InstanceAnswer { instance, step, kind, value, at }
}

/// The answer a record holds. Photos come back as that many stored camera photos (the photos themselves are media records).
pub fn answer_from_record(r: &InstanceAnswer) -> Result<Answer, WorkflowError> {
    let bad = WorkflowError::Undecodable("an answer value is out of range");
    Ok(match r.kind {
        0 => Answer::Check(r.value == 1),
        1 => Answer::Choice(usize::try_from(r.value).map_err(|_| bad)?),
        2 => Answer::Number(r.value),
        3 => Answer::Place { accuracy_m: u32::try_from(r.value).map_err(|_| bad)? },
        4 => Answer::Time(Timestamp::from_unix_millis(r.value)),
        5 => Answer::Photos(vec![PhotoCapture { source: PhotoSource::Camera, state: PhotoState::Stored { hash: [0; 32] } }; usize::try_from(r.value).map_err(|_| bad)?.min(64)]),
        _ => return Err(WorkflowError::Undecodable("unknown answer kind")),
    })
}

const STATES: [ErrandState; 8] = [
    ErrandState::Requested,
    ErrandState::Accepted,
    ErrandState::EnRoute,
    ErrandState::AtPlace,
    ErrandState::Waiting,
    ErrandState::Done,
    ErrandState::Abandoned,
    ErrandState::Cancelled,
];
const REASONS: [Reason; 7] =
    [Reason::PersonNotReady, Reason::QueueOrCrowd, Reason::PlaceClosed, Reason::RoadOrTraffic, Reason::VehicleProblem, Reason::ItemUnavailable, Reason::Other];

pub fn state_from_code(code: u8) -> Option<ErrandState> {
    STATES.get(usize::from(code)).copied()
}

pub fn reason_from_code(code: u8) -> Option<Reason> {
    REASONS.get(usize::from(code)).copied()
}

pub fn state_code(s: ErrandState) -> u8 {
    STATES.iter().position(|x| *x == s).map_or(0, |i| u8::try_from(i).unwrap_or(0))
}

pub fn reason_code(r: Reason) -> u8 {
    REASONS.iter().position(|x| *x == r).map_or(0, |i| u8::try_from(i).unwrap_or(0))
}

/// An errand's current state as the record of its move.
pub fn errand_to_record(id: EventId, e: &Errand) -> ErrandTransition {
    ErrandTransition { errand: id, state: state_code(e.state), reason: e.reason.map(reason_code), at: e.updated_at }
}

/// The errand a record puts in its state.
pub fn errand_from_record(r: &ErrandTransition) -> Result<(EventId, Errand), WorkflowError> {
    let state = state_from_code(r.state).ok_or(WorkflowError::Undecodable("unknown errand state"))?;
    let reason = r.reason.map(|c| reason_from_code(c).ok_or(WorkflowError::Undecodable("unknown errand reason"))).transpose()?;
    Ok((r.errand, Errand { id: ErrandId::from_u128(r.errand.as_u128()), state, reason, updated_at: r.at }))
}

/// WF-22: the errand's history (first entry the request) is a path `replay_errand` and the reason rule accept.
pub fn check_errand_history(history: &[(ErrandState, Option<Reason>)]) -> Result<(), WorkflowError> {
    let Some(((first, first_reason), rest)) = history.split_first() else { return Ok(()) };
    if *first != ErrandState::Requested || first_reason.is_some() {
        return Err(WorkflowError::NotRequested);
    }
    let states: Vec<ErrandState> = history.iter().map(|h| h.0).collect();
    replay_errand(&states).map_err(WorkflowError::Transition)?;
    let mut e = Errand::request(ErrandId::from_u128(0), Timestamp::from_unix_millis(0));
    rest.iter().try_for_each(|(to, reason)| e.advance(*to, *reason, e.updated_at)).map_err(WorkflowError::Errand)
}

// ---- the phone's read model ----

/// Inclusive `(year, month, day)` range of approved leave.
pub type YmdRange = ((i16, i8, i8), (i16, i8, i8));

/// How the household's templates run on this phone.
#[derive(Clone, Debug)]
pub struct WorkflowConfig {
    pub zone: String,
    /// Local time the daily window opens.
    pub at: Time,
    pub horizon_days: u32,
}

struct Made {
    template: EventId,
    instance: Instance,
    closed: Option<u8>,
}

enum Change {
    None,
    Template { id: EventId, draft: TemplateDraft },
    Answer { instance: EventId, step: usize, answer: Answer },
    Finished { instance: EventId, status: u8 },
    Errand { errand: EventId, state: ErrandState, reason: Option<Reason> },
}

/// Templates, instances and errand histories as this phone knows them (rebuilt from the log by merging its records).
pub struct WorkflowBook {
    cfg: WorkflowConfig,
    roles: BTreeMap<md_types::ids::DeviceId, DeviceRole>,
    catalog: TemplateCatalog,
    ids: BTreeMap<TemplateId, EventId>,
    instances: BTreeMap<EventId, Made>,
    errands: BTreeMap<EventId, Vec<(ErrandState, Option<Reason>)>>,
}

fn tid(e: EventId) -> TemplateId {
    TemplateId::from_u128(e.as_u128())
}

/// shortcut: derived from template, version and day (collides only if template ids use the top 64 bits); replace with a random id if templates get random ids.
fn instance_id(template: EventId, version: u32, date: Date) -> EventId {
    let day = u128::from(date.year().unsigned_abs()) * 1000 + u128::from(date.day_of_year().unsigned_abs());
    EventId::from_u128(template.as_u128() ^ (u128::from(version) << 96) ^ (day << 64))
}

fn decode<K: RecordKind>(env: &Envelope) -> Result<Option<K>, WorkflowError> {
    // A newer version is stored and skipped; an older one has no reader.
    if env.schema_version != K::SCHEMA_VERSION {
        return Ok(None);
    }
    env.payload_as::<K>().map(Some).map_err(|_| WorkflowError::Undecodable("the payload does not decode"))
}

impl WorkflowBook {
    pub fn new(cfg: WorkflowConfig) -> Self {
        Self { cfg, roles: BTreeMap::new(), catalog: TemplateCatalog::default(), ids: BTreeMap::new(), instances: BTreeMap::new(), errands: BTreeMap::new() }
    }

    /// Which role a device has; a record of a device with no role here is refused (deny by default).
    pub fn set_role(&mut self, device: md_types::ids::DeviceId, role: DeviceRole) {
        self.roles.insert(device, role);
    }

    pub fn instance(&self, id: EventId) -> Option<&Instance> {
        self.instances.get(&id).map(|m| &m.instance)
    }

    pub fn instance_ids(&self) -> Vec<EventId> {
        self.instances.keys().copied().collect()
    }

    pub fn errand_state(&self, id: EventId) -> Option<ErrandState> {
        self.errands.get(&id)?.last().map(|h| h.0)
    }

    fn next_version(&self, id: EventId) -> u32 {
        self.catalog.latest(tid(id)).map_or(1, |t| t.version().get().saturating_add(1))
    }

    fn signer(&self, env: &Envelope, want: DeviceRole, what: &'static str) -> Result<(), WorkflowError> {
        if self.roles.get(&env.id.device()) == Some(&want) { Ok(()) } else { Err(WorkflowError::WrongSigner { what, want }) }
    }

    fn errand_check(&self, rec: &ErrandTransition) -> Result<(ErrandState, Option<Reason>), WorkflowError> {
        let (id, e) = errand_from_record(rec)?;
        let mut h = self.errands.get(&id).cloned().unwrap_or_default();
        h.push((e.state, e.reason));
        check_errand_history(&h)?;
        Ok((e.state, e.reason))
    }

    /// Everything that can be checked about a record before it is merged: signer role, kind rules, errand replay.
    fn check(&self, env: &Envelope) -> Result<Change, WorkflowError> {
        let tag = env.tag;
        if tag == TemplatePublished::TAG {
            self.signer(env, DeviceRole::Owner, "a template")?;
            let Some(r) = decode::<TemplatePublished>(env)? else { return Ok(Change::None) };
            let expected = self.next_version(r.template);
            if r.version != expected {
                return Err(WorkflowError::TemplateVersion { expected, got: r.version });
            }
            let start = local_date(&self.cfg, r.at)?;
            let schedule = Schedule::new(start, self.cfg.at, &self.cfg.zone, Recurrence::Daily, 1, End::Never).map_err(WorkflowError::Schedule)?;
            let draft = template_from_record(&r, Binding::Schedule(schedule))?;
            Ok(Change::Template { id: r.template, draft })
        } else if tag == InstanceAnswer::TAG {
            self.signer(env, DeviceRole::Driver, "an answer")?;
            let Some(r) = decode::<InstanceAnswer>(env)? else { return Ok(Change::None) };
            let answer = answer_from_record(&r)?;
            let Some(made) = self.instances.get(&r.instance) else { return Ok(Change::None) };
            if made.closed.is_some() {
                return Err(WorkflowError::AlreadyFinished);
            }
            let step = usize::try_from(r.step).map_err(|_| WorkflowError::UnknownStep)?;
            let t = self.catalog.get(tid(made.template), made.instance.version).ok_or(WorkflowError::UnknownInstance)?;
            if t.steps().get(step).is_none_or(|s| step_code(s) != r.kind) {
                return Err(if step < t.steps().len() { WorkflowError::WrongAnswerKind } else { WorkflowError::UnknownStep });
            }
            Ok(Change::Answer { instance: r.instance, step, answer })
        } else if tag == InstanceFinished::TAG {
            self.signer(env, DeviceRole::Driver, "a finish")?;
            let Some(r) = decode::<InstanceFinished>(env)? else { return Ok(Change::None) };
            match self.instances.get(&r.instance) {
                Some(m) if m.closed.is_some() => Err(WorkflowError::AlreadyFinished),
                Some(_) => Ok(Change::Finished { instance: r.instance, status: r.status }),
                None => Ok(Change::None),
            }
        } else if tag == ErrandTransition::TAG {
            let Some(r) = decode::<ErrandTransition>(env)? else { return Ok(Change::None) };
            self.signer(env, errand_owner(r.state), "an errand move")?;
            let (state, reason) = self.errand_check(&r)?;
            Ok(Change::Errand { errand: r.errand, state, reason })
        } else {
            Ok(Change::None)
        }
    }

    fn commit(&mut self, change: Change) {
        match change {
            Change::None => {}
            Change::Template { id, draft } => {
                // `check` verified the version and the draft; a refusal here would leave the book as it was.
                if self.catalog.publish(tid(id), draft).is_ok() {
                    self.ids.insert(tid(id), id);
                }
            }
            Change::Answer { instance, step, answer } => {
                if let Some(slot) = self.instances.get_mut(&instance).and_then(|m| m.instance.answers.get_mut(step)) {
                    *slot = Some(answer);
                }
            }
            Change::Finished { instance, status } => {
                if let Some(m) = self.instances.get_mut(&instance) {
                    m.closed = Some(status);
                    if let Some(t) = self.catalog.get(tid(m.template), m.instance.version) {
                        m.instance.finish(t);
                    }
                }
            }
            Change::Errand { errand, state, reason } => self.errands.entry(errand).or_default().push((state, reason)),
        }
    }

    /// Merges one record from the log or a pull: checks it, stores it (signature and chain are checked by the store) and
    /// updates the book. A refused record changes nothing, neither the store nor the book.
    pub fn merge<S: Store>(&mut self, store: &HouseholdStore<S>, bytes: &[u8]) -> Result<Committed, WorkflowError> {
        let env = Envelope::decode(bytes).map_err(WorkflowError::Envelope)?;
        let change = self.check(&env)?;
        let done = store.apply(bytes).map_err(log)?;
        self.commit(change);
        Ok(done)
    }

    /// Checks a record that is already stored (the phone shell applied it through its session) and updates the book.
    pub fn ingest(&mut self, bytes: &[u8]) -> Result<(), WorkflowError> {
        let env = Envelope::decode(bytes).map_err(WorkflowError::Envelope)?;
        let change = self.check(&env)?;
        self.commit(change);
        Ok(())
    }

    /// WF-21: makes the instances of every template whose windows open within the horizon from `now`, skipping approved leave
    /// days and rest days (WF-15, `suppresses_duty_checklists`). Returns the ids made.
    pub fn materialise(&mut self, now: Timestamp, leave: &LeaveBook, rules: &RuleBook) -> Result<Vec<EventId>, WorkflowError> {
        let existing: Vec<Instance> = self.instances.values().map(|m| m.instance.clone()).collect();
        let mut made = Vec::new();
        for t in self.catalog.latest_all() {
            let Some(teid) = self.ids.get(&t.id()).copied() else { continue };
            for inst in materialise_instances(t, now, self.cfg.horizon_days, &existing).map_err(WorkflowError::Schedule)? {
                let Some(date) = inst.date else { continue };
                if !leave.suppresses_duty_checklists(rules, date) {
                    made.push((instance_id(teid, inst.version.get(), date), teid, inst));
                }
            }
        }
        let ids = made.iter().map(|m| m.0).collect();
        for (id, template, instance) in made {
            self.instances.insert(id, Made { template, instance, closed: None });
        }
        Ok(ids)
    }

    /// Like `materialise` with approved leave given as plain `(year, month, day)` ranges and no rule set.
    pub fn materialise_with_leave(&mut self, now: Timestamp, leave: &[YmdRange]) -> Result<Vec<EventId>, WorkflowError> {
        let mut book = LeaveBook::default();
        for ((fy, fm, fd), (ty, tm, td)) in leave {
            let (from, to) = (Date::new(*fy, *fm, *fd).map_err(|_| WorkflowError::BadDate)?, Date::new(*ty, *tm, *td).map_err(|_| WorkflowError::BadDate)?);
            let id = book.request(from, to).map_err(|_| WorkflowError::BadDate)?;
            book.approve(id).map_err(|_| WorkflowError::BadDate)?;
        }
        self.materialise(now, &book, &RuleBook::default())
    }

    /// The gaps finishing now would flag (a missed required step is flagged, never blocked, WF-23).
    pub fn gaps(&self, instance: EventId) -> Vec<GapFlag> {
        let Some(m) = self.instances.get(&instance) else { return Vec::new() };
        let Some(t) = self.catalog.get(tid(m.template), m.instance.version) else { return Vec::new() };
        m.instance.clone().finish(t)
    }
}

pub fn errand_owner(state: u8) -> DeviceRole {
    if matches!(state_from_code(state), Some(ErrandState::Requested | ErrandState::Cancelled)) { DeviceRole::Owner } else { DeviceRole::Driver }
}

fn local_date(cfg: &WorkflowConfig, at: Timestamp) -> Result<Date, WorkflowError> {
    let tz = jiff::tz::TimeZone::get(&cfg.zone).map_err(|_| WorkflowError::Schedule(ScheduleError::UnknownZone))?;
    let ts = jiff::Timestamp::from_millisecond(at.unix_millis()).map_err(|_| WorkflowError::BadDate)?;
    Ok(tz.to_datetime(ts).date())
}

// ---- writes ----

fn build_bytes<S: Store, K: SecureKeyStore, R: RecordKind>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    kind: &R,
) -> Result<Vec<u8>, WorkflowError> {
    let w = WorkflowError::Write;
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| log(SessionError::Store(e)))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| log(SessionError::Store(e)))?.ok_or(w(RecordWriteError::MissingLast(id)))?;
            let prev = Envelope::decode(&bytes).map_err(WorkflowError::Envelope)?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e: CborError| w(RecordWriteError::Cbor(e)))?, prev.lamport + 1)
        }
    };
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, None, None, kind)
        .map_err(WorkflowError::Envelope)?;
    env.signature = keys.sign(&env.signing_bytes().map_err(|e| w(RecordWriteError::Cbor(e)))?, false).map_err(|e| w(RecordWriteError::Key(e)))?;
    env.encode().map_err(|e| w(RecordWriteError::Cbor(e)))
}

fn require(a: &Actor, role: DeviceRole, what: &'static str) -> Result<(), WorkflowError> {
    if a.role == role { Ok(()) } else { Err(WorkflowError::RoleRefused { role: a.role, what }) }
}

fn apply_own<S: Store>(a: &Actor, book: &mut WorkflowBook, store: &HouseholdStore<S>, bytes: &[u8]) -> Result<Committed, WorkflowError> {
    book.set_role(a.device, a.role);
    book.merge(store, bytes)
}

/// Owner: builds and signs the next version of a template given as plain parts (title and `(step kind code, label)` pairs); writes nothing.
pub fn build_template_from_parts<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &WorkflowBook,
    id: EventId,
    title: &str,
    steps: &[(u8, String)],
    at: Timestamp,
) -> Result<Vec<u8>, WorkflowError> {
    require(a, DeviceRole::Owner, "a template")?;
    let rec = TemplatePublished { template: id, version: book.next_version(id), title: title.to_owned(), steps: steps.to_vec(), at };
    // The draft check refuses an empty title or no steps before anything is signed.
    template_from_record(&rec, Binding::PausePoint(md_workflow::templates::PausePoint::DutyStart))?;
    if title.trim().is_empty() || steps.is_empty() {
        return Err(WorkflowError::Template(TemplateError::Empty));
    }
    build_bytes(a, store, keys, times, &rec)
}

/// Owner: publishes the next version of a template (the draft's binding is not carried; every template runs daily, see the module note).
pub fn publish_template<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &mut WorkflowBook,
    id: EventId,
    draft: &TemplateDraft,
    at: Timestamp,
) -> Result<Committed, WorkflowError> {
    require(a, DeviceRole::Owner, "a template")?;
    let rec = template_to_record(id, book.next_version(id), draft, at);
    let bytes = build_bytes(a, store, keys, times, &rec)?;
    apply_own(a, book, store, &bytes)
}

fn answer_record(a: &Actor, book: &WorkflowBook, instance: EventId, step: u32, answer: &Answer, at: Timestamp) -> Result<InstanceAnswer, WorkflowError> {
    require(a, DeviceRole::Driver, "an answer")?;
    let made = book.instances.get(&instance).ok_or(WorkflowError::UnknownInstance)?;
    if made.closed.is_some() {
        return Err(WorkflowError::AlreadyFinished);
    }
    let t = book.catalog.get(tid(made.template), made.instance.version).ok_or(WorkflowError::UnknownInstance)?;
    let s = t.steps().get(usize::try_from(step).map_err(|_| WorkflowError::UnknownStep)?).ok_or(WorkflowError::UnknownStep)?;
    let rec = answer_to_record(instance, step, answer, at);
    if rec.kind != step_code(s) {
        return Err(WorkflowError::WrongAnswerKind);
    }
    Ok(rec)
}

/// Driver: builds and signs an answer, writes nothing (the phone app applies the bytes through its session so an upload is queued, then calls `ingest`).
pub fn build_instance_answer<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &WorkflowBook,
    instance: EventId,
    step: u32,
    answer: &Answer,
    at: Timestamp,
) -> Result<Vec<u8>, WorkflowError> {
    build_bytes(a, store, keys, times, &answer_record(a, book, instance, step, answer, at)?)
}

/// Driver: one answer of an instance (WF-01).
pub fn instance_answer<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &mut WorkflowBook,
    instance: EventId,
    step: u32,
    answer: &Answer,
    at: Timestamp,
) -> Result<Committed, WorkflowError> {
    let bytes = build_instance_answer(a, store, keys, times, book, instance, step, answer, at)?;
    apply_own(a, book, store, &bytes)
}

fn finished_record(a: &Actor, book: &WorkflowBook, instance: EventId, at: Timestamp) -> Result<InstanceFinished, WorkflowError> {
    require(a, DeviceRole::Driver, "a finish")?;
    let made = book.instances.get(&instance).ok_or(WorkflowError::UnknownInstance)?;
    if made.closed.is_some() {
        return Err(WorkflowError::AlreadyFinished);
    }
    Ok(InstanceFinished { instance, template: made.template, version: made.instance.version.get(), status: 0, at })
}

/// Driver: builds and signs the finish, writes nothing.
pub fn build_instance_finished<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &WorkflowBook,
    instance: EventId,
    at: Timestamp,
) -> Result<Vec<u8>, WorkflowError> {
    build_bytes(a, store, keys, times, &finished_record(a, book, instance, at)?)
}

/// Driver: finishes an instance. It always succeeds when the instance is open; the missed required steps come back as flags, never as a block (WF-23).
pub fn instance_finished<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &mut WorkflowBook,
    instance: EventId,
    at: Timestamp,
) -> Result<(Committed, Vec<GapFlag>), WorkflowError> {
    let gaps = book.gaps(instance);
    let bytes = build_instance_finished(a, store, keys, times, book, instance, at)?;
    Ok((apply_own(a, book, store, &bytes)?, gaps))
}

fn errand_record(a: &Actor, book: &WorkflowBook, errand: EventId, to: ErrandState, reason: Option<Reason>, at: Timestamp) -> Result<ErrandTransition, WorkflowError> {
    require(a, errand_owner(state_code(to)), "this errand move")?;
    let rec = errand_to_record(errand, &Errand { id: ErrandId::from_u128(errand.as_u128()), state: to, reason, updated_at: at });
    book.errand_check(&rec)?;
    Ok(rec)
}

/// Builds and signs an errand move (owner: requested, cancelled; driver: the rest), refused before signing when replay refuses it; writes nothing.
pub fn build_errand_transition<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &WorkflowBook,
    errand: EventId,
    to: ErrandState,
    reason: Option<Reason>,
    at: Timestamp,
) -> Result<Vec<u8>, WorkflowError> {
    build_bytes(a, store, keys, times, &errand_record(a, book, errand, to, reason, at)?)
}

/// An errand move (WF-22).
pub fn errand_transition<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    book: &mut WorkflowBook,
    errand: EventId,
    to: ErrandState,
    reason: Option<Reason>,
    at: Timestamp,
) -> Result<Committed, WorkflowError> {
    let bytes = build_errand_transition(a, store, keys, times, book, errand, to, reason, at)?;
    apply_own(a, book, store, &bytes)
}

/// The driver's answer converted from plain parts (kind code and value as on the wire).
pub fn answer_from_parts(kind: u8, value: i64) -> Result<Answer, WorkflowError> {
    answer_from_record(&InstanceAnswer { instance: EventId::from_u128(0), step: 0, kind, value, at: Timestamp::from_unix_millis(0) })
}
