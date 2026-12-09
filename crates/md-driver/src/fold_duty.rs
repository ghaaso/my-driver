//! Owner unit: md-x-int-drv-duty
//! The duty half of the driver's read model: `DutyState` and the fold that fills it from the driver's own records and the feeds.
//!
//! What the fold reads (decoded envelopes, by tag): the driver's own consent entries, signed contract and accepted terms (md-consent,
//! md-identity), duty started and ended (md-attendance), fuel fills (md-fuel), parked fixes and emergencies (md-location), face-check
//! results (md-face), checklist answers and finishes and errand moves (md-workflow); the owner's template and errand records from the
//! `workflow` feed; and the driver's own `DriverAction` records, a kind of this crate for the four facts no other crate has a kind for
//! (profile sent, odometer reading, trip answer, place added). The owner's profile decision is a record in the K-D5 driver feed whose
//! tag is one of the three `PROFILE_*` tags below, or an owner-authored `TermsAccepted` (md-owner's acceptance); only the tag is read.

use std::collections::{BTreeMap, BTreeSet};

use md_attendance::duty::DutyStarted;
use md_attendance::x_record_kinds::DutyEnded;
use md_consent::log::ConsentState;
use md_consent::monitoring::may_start_duty;
use md_consent::notices::Purpose;
use md_consent::x_consent as wire;
use md_consent::x_record_kinds::{ConsentEntryRecord, MonitoringContractSigned};
use md_core::x_consent::{TERMS_TEXT, TERMS_VERSION};
use md_core::x_records::DeviceRole;
use md_core::x_workflow::{Time, WorkflowBook, WorkflowConfig, reason_from_code, state_from_code};
use md_face::records::Decision;
use md_face::x_record_kinds::FaceCheckResult;
use md_fuel::x_record_kinds::FuelEventRecord;
use md_identity::x_record_kinds::TermsAccepted;
use md_location::x_record_kinds::{EmergencyEvent, ParkedFix};
use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::sha256;
use md_records::envelope::Envelope;
use md_records::kind::RecordKind;
use md_records::record_kind;
use md_records::tags::{Tag, TagOwner};
use md_types::ids::{DeviceId, EventId};
use md_types::time::Timestamp;
use md_workflow::errands::{ErrandState, Reason};
use md_workflow::templates::TemplateId;
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished, TemplatePublished};
use serde_json::Value;

use crate::replica::{DriverReplica, Records};

/// The household's zone offset from UTC in milliseconds (Asia/Karachi has no daylight saving).
pub const ZONE_OFFSET_MS: i64 = 5 * 3_600_000;
const DAY_MS: i64 = 86_400_000;
/// The zone the household's templates run in (the same as md-owner's cycle).
pub const ZONE: &str = "Asia/Karachi";

/// K-D5 profile decision records, owner to driver: only the tag is read, the payload is not. (No md-notify kind exists for them yet;
/// the owner side of the profile decision writes a record with one of these tags.)
pub const PROFILE_ACCEPTED: Tag = Tag::new(TagOwner::Notify, 0);
pub const PROFILE_DECLINED: Tag = Tag::new(TagOwner::Notify, 1);
pub const PROFILE_NEW_PHONE: Tag = Tag::new(TagOwner::Notify, 2);

/// The names of a [`DriverAction`].
pub const ACTION_PROFILE_SENT: &str = "profile_sent";
pub const ACTION_ODOMETER: &str = "odometer";
pub const ACTION_TRIP_ANSWER: &str = "trip_answer";
pub const ACTION_PLACE_ADDED: &str = "place_added";

/// A driver-side fact with no kind of its own in another crate: `what` names it and `fields` is the JSON text of its fields.
/// Tag: the Identity block, offset 90, so it cannot meet the two kinds md-identity holds at offsets 0 and 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverAction {
    pub what: String,
    pub at: Timestamp,
    pub fields: String,
}

record_kind!(DriverAction, owner: TagOwner::Identity, offset: 90, version: 1, requires_place: false,
    encode: |c: &DriverAction, w: &mut Writer| {
        w.array(3)?.text(&c.what)?.i64(c.at.unix_millis())?.text(&c.fields).map(drop)
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let what = r.text()?.to_owned();
        let at = Timestamp::from_unix_millis(r.i64()?);
        let fields = r.text()?.to_owned();
        if what.is_empty() || what.len() > 64 {
            return Err(CborError::Invalid("a driver action needs a name of 1 to 64 bytes"));
        }
        Ok(DriverAction { what, at, fields })
    });

impl DriverAction {
    pub fn new(what: &str, at: Timestamp, fields: &Value) -> Self {
        Self { what: what.to_owned(), at, fields: fields.to_string() }
    }

    pub fn fields(&self) -> Value {
        serde_json::from_str(&self.fields).unwrap_or(Value::Null)
    }
}

/// The id of an event the page names by text: 32 hex digits are the id itself, any other text maps to a fixed id by its hash.
pub fn event_id_of(text: &str) -> EventId {
    if text.len() == 32
        && let Ok(v) = u128::from_str_radix(text, 16)
    {
        return EventId::from_u128(v);
    }
    let h = sha256(text.as_bytes());
    let mut b = [0_u8; 16];
    b.copy_from_slice(&h[..16]);
    EventId::from_u128(u128::from_be_bytes(b))
}

/// The page's text for an event id.
pub fn event_text(id: EventId) -> String {
    format!("{:032x}", id.as_u128())
}

/// The 32 bytes a page's photo id stands for: `sha256:<64 hex>` or 64 hex digits are the hash itself, any other text maps to one by its
/// hash.
pub fn photo_hash(text: &str) -> [u8; 32] {
    let hex = text.strip_prefix("sha256:").unwrap_or(text);
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = [0_u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0);
        }
        return out;
    }
    sha256(text.as_bytes())
}

/// The profile the driver sent (the latest `profile_sent` action).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileFacts {
    pub at_ms: i64,
    pub nic: String,
    pub licence: String,
    pub expiry: String,
    pub dob: String,
    /// Photo kind to the photo id the page gave.
    pub photos: BTreeMap<String, String>,
}

/// What the owner decided about the profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileDecision {
    Accepted,
    Declined,
    NewPhone,
}

/// The consent facts of the driver's own chain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConsentFacts {
    /// Purposes with consent given now (by `Purpose` order codes).
    pub granted: BTreeSet<u8>,
    pub contract_signed: bool,
    pub terms_accepted: bool,
    /// Monitoring consent, the signed current contract and the accepted terms are all there: duty may start (PRV-024, PROF-002).
    pub duty_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TripPhase {
    Running,
    Arrived,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripFacts {
    pub id: String,
    pub phase: TripPhase,
    pub parked_photo: bool,
    pub place_saved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrandFacts {
    pub state: ErrandState,
    pub reason: Option<Reason>,
    /// Each move: the state and the time of the record.
    pub steps: Vec<(ErrandState, i64)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChecklistFacts {
    pub id: EventId,
    pub title: String,
    /// Step kind code (0 check, 1 choice, 2 number, 3 place, 4 time, 5 photo) and label.
    pub steps: Vec<(u8, String)>,
    /// Per step: the answer kind and value as recorded.
    pub answers: Vec<Option<(u8, i64)>>,
    pub finished: bool,
    pub date: Option<(i16, i8, i8)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceFacts {
    pub passed: bool,
    /// Failed checks since the last pass.
    pub failed: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuelFacts {
    pub millilitres: u32,
    pub amount_minor: i64,
    pub odometer_km: u32,
}

/// What the duty views read (the driver's duty, trips, errands, fuel, checklists, consent and profile state).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DutyState {
    pub profile: Option<ProfileFacts>,
    pub profile_decision: Option<ProfileDecision>,
    pub consent: ConsentFacts,
    /// Start of the open duty, Unix ms.
    pub on_since_ms: Option<i64>,
    /// Minutes of the last closed duty and the local day it closed on.
    pub last_span: Option<(i64, i64)>,
    pub odometer_last: Option<i64>,
    /// `"start"` or `"end"`: the odometer reading a duty start or end still waits for.
    pub odometer_pending: Option<&'static str>,
    pub trip: Option<TripFacts>,
    pub errands: BTreeMap<EventId, ErrandFacts>,
    pub checklists: Vec<ChecklistFacts>,
    pub fuel_last: Option<FuelFacts>,
    pub face: Option<FaceFacts>,
    /// Kind code (0 accident, 1 breakdown, 2 other) and time of the last emergency.
    pub emergency: Option<(u8, i64)>,
}

/// Local day number (days since 1970-01-01 in the household's zone) of a Unix millisecond.
pub fn local_day(ms: i64) -> i64 {
    (ms + ZONE_OFFSET_MS).div_euclid(DAY_MS)
}

/// `(year, month, day)` of a local day number.
pub fn civil_of_day(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// The consent purposes behind each switch of the consent page (`location`, `photos`, `pay`); `None` for any other id. Location
/// monitoring is the page's one location switch, so it covers both the location purpose and the on-duty monitoring purpose that duty
/// start needs (PRV-024); the pay switch is the notifications purpose.
pub fn page_purposes(id: &str) -> Option<&'static [Purpose]> {
    match id {
        "location" => Some(&[Purpose::Location, Purpose::Monitoring]),
        "photos" => Some(&[Purpose::Camera]),
        "pay" => Some(&[Purpose::Notifications]),
        _ => None,
    }
}

/// The consent switches of the page, in the page's order.
pub const PAGE_SWITCHES: [&str; 3] = ["location", "photos", "pay"];

/// The workflow book of the driver phone: the owner's templates merged, today's instances made, then the driver's answers and
/// finishes, each group in time order (an errand move is replayed from its request). `driver` is this phone's device; every other device is taken as the owner's. A record the book refuses is left out.
pub fn workflow_book(driver: DeviceId, now_ms: i64, envs: &[&Envelope]) -> WorkflowBook {
    let mut sorted: Vec<&Envelope> = envs.to_vec();
    sorted.sort_by_key(|e| (e.times.wall.unix_millis(), e.id.device().as_u128(), e.id.seq().get()));
    let envs = &sorted[..];
    let cfg = WorkflowConfig { zone: ZONE.to_owned(), at: Time::midnight(), horizon_days: 1 };
    let mut book = WorkflowBook::new(cfg);
    for e in envs {
        book.set_role(e.id.device(), if e.id.device() == driver { DeviceRole::Driver } else { DeviceRole::Owner });
    }
    for e in envs.iter().filter(|e| e.tag == TemplatePublished::TAG) {
        if let Ok(b) = e.encode() {
            let _ = book.ingest(&b);
        }
    }
    let day_start = local_day(now_ms) * DAY_MS - ZONE_OFFSET_MS;
    let _ = book.materialise_with_leave(Timestamp::from_unix_millis(day_start), &[]);
    for e in envs.iter().filter(|e| e.tag == InstanceAnswer::TAG || e.tag == InstanceFinished::TAG || e.tag == ErrandTransition::TAG) {
        if let Ok(b) = e.encode() {
            let _ = book.ingest(&b);
        }
    }
    book
}

fn consent_facts(own: &[Envelope], now: Timestamp) -> ConsentFacts {
    let mut entries = Vec::new();
    let (mut contract, mut terms) = (None, false);
    for e in own {
        if e.tag == ConsentEntryRecord::TAG {
            if let Ok(r) = e.payload_as::<ConsentEntryRecord>() {
                entries.push(r);
            }
        } else if e.tag == MonitoringContractSigned::TAG {
            contract = e.payload_as::<MonitoringContractSigned>().ok().and_then(|r| wire::contract_of(&r).ok());
        } else if e.tag == TermsAccepted::TAG
            && let Ok(t) = e.payload_as::<TermsAccepted>()
        {
            terms |= t.version == TERMS_VERSION && t.text_hash == wire::text_hash(TERMS_TEXT);
        }
    }
    let Ok(log) = wire::log_from_records(&entries) else { return ConsentFacts::default() };
    let granted = Purpose::ALL.iter().filter(|p| log.state(**p) == ConsentState::Granted).map(|p| wire::purpose_code(*p)).collect();
    ConsentFacts { granted, contract_signed: contract.is_some(), terms_accepted: terms, duty_allowed: terms && may_start_duty(contract.as_ref(), &log, now).is_ok() }
}

fn profile_of(a: &DriverAction) -> ProfileFacts {
    let f = a.fields();
    let text = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let photos = f
        .get("photos")
        .and_then(Value::as_object)
        .map(|o| o.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned()))).collect())
        .unwrap_or_default();
    ProfileFacts { at_ms: a.at.unix_millis(), nic: text("nic"), licence: text("licence"), expiry: text("expiry"), dob: text("dob"), photos }
}

fn checklists(book: &WorkflowBook, templates: &[TemplatePublished], answers: &[InstanceAnswer], finished: &BTreeSet<EventId>) -> Vec<ChecklistFacts> {
    let mut out = Vec::new();
    for id in book.instance_ids() {
        let Some(inst) = book.instance(id) else { continue };
        let Some(t) = templates.iter().find(|t| TemplateId::from_u128(t.template.as_u128()) == inst.template && t.version == inst.version.get()) else { continue };
        let mut recorded: Vec<Option<(u8, i64)>> = vec![None; t.steps.len()];
        for a in answers.iter().filter(|a| a.instance == id) {
            if let Some(slot) = usize::try_from(a.step).ok().and_then(|i| recorded.get_mut(i)) {
                *slot = Some((a.kind, a.value));
            }
        }
        out.push(ChecklistFacts {
            id,
            title: t.title.clone(),
            steps: t.steps.clone(),
            answers: recorded,
            finished: finished.contains(&id),
            date: inst.date.map(|d| (d.year(), d.month(), d.day())),
        });
    }
    out.sort_by_key(|c| (c.date, c.id.as_u128()));
    out
}

/// Folds the decoded records into `replica.duty`. `records` holds the driver's own records and the three record feeds, each sorted by
/// wall time then device then sequence; the fold reads what it needs and ignores the rest.
pub fn fold(replica: &mut DriverReplica, records: &Records<'_>) {
    let device = replica.device.unwrap_or_else(|| DeviceId::from_u128(0));
    let now = Timestamp::from_unix_millis(replica.now_ms);
    let mut d = DutyState { consent: consent_facts(records.own, now), ..DutyState::default() };

    let mut templates = Vec::new();
    let mut answers = Vec::new();
    let mut finished = BTreeSet::new();
    let mut fails = 0_u8;
    let mut merged: Vec<&Envelope> = records.workflow.iter().chain(records.own.iter()).collect();
    merged.sort_by_key(|e| (e.times.wall.unix_millis(), e.id.device().as_u128(), e.id.seq().get()));
    for e in &merged {
        if e.tag == TemplatePublished::TAG {
            templates.extend(e.payload_as::<TemplatePublished>().ok());
        } else if e.tag == ErrandTransition::TAG {
            let Ok(r) = e.payload_as::<ErrandTransition>() else { continue };
            let Some(state) = state_from_code(r.state) else { continue };
            let entry = d.errands.entry(r.errand).or_insert(ErrandFacts { state, reason: None, steps: Vec::new() });
            entry.state = state;
            entry.reason = r.reason.and_then(reason_from_code);
            entry.steps.push((state, r.at.unix_millis()));
        }
    }
    for e in records.own {
        if e.tag == DutyStarted::TAG {
            if let Ok(s) = e.payload_as::<DutyStarted>() {
                d.on_since_ms = Some(s.record.at.unix_millis());
                d.odometer_pending = Some("start");
            }
        } else if e.tag == DutyEnded::TAG {
            if let Ok(s) = e.payload_as::<DutyEnded>() {
                let end = s.record.at.unix_millis();
                if let Some(start) = d.on_since_ms.take() {
                    d.last_span = Some(((end - start).max(0) / 60_000, local_day(end)));
                }
                d.odometer_pending = Some("end");
                d.trip = None;
            }
        } else if e.tag == DriverAction::TAG {
            let Ok(a) = e.payload_as::<DriverAction>() else { continue };
            let f = a.fields();
            match a.what.as_str() {
                ACTION_PROFILE_SENT => d.profile = Some(profile_of(&a)),
                ACTION_ODOMETER => {
                    d.odometer_pending = None;
                    if let Some(km) = f.get("km").and_then(Value::as_i64) {
                        d.odometer_last = Some(km);
                    }
                }
                ACTION_TRIP_ANSWER => {
                    let id = f.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                    if f.get("answer").and_then(Value::as_str) == Some("start") {
                        d.trip = Some(TripFacts { id, phase: TripPhase::Running, parked_photo: false, place_saved: false });
                    } else if d.trip.as_ref().is_some_and(|t| t.id == id) {
                        d.trip = None;
                    }
                }
                ACTION_PLACE_ADDED => {
                    let id = f.get("tripId").and_then(Value::as_str).unwrap_or_default();
                    if let Some(t) = d.trip.as_mut().filter(|t| t.id == id) {
                        t.place_saved = true;
                    }
                }
                _ => {}
            }
        } else if e.tag == ParkedFix::TAG {
            if let (Ok(p), Some(t)) = (e.payload_as::<ParkedFix>(), d.trip.as_mut())
                && event_id_of(&t.id) == p.trip
            {
                t.phase = TripPhase::Arrived;
                t.parked_photo = p.photo.is_some();
            }
        } else if e.tag == FuelEventRecord::TAG {
            if let Ok(f) = e.payload_as::<FuelEventRecord>() {
                d.fuel_last = Some(FuelFacts { millilitres: f.millilitres, amount_minor: f.amount.minor(), odometer_km: f.odometer_km });
                d.odometer_last = Some(i64::from(f.odometer_km));
            }
        } else if e.tag == EmergencyEvent::TAG {
            if let Ok(m) = e.payload_as::<EmergencyEvent>() {
                d.emergency = Some((m.kind, e.times.wall.unix_millis()));
            }
        } else if e.tag == FaceCheckResult::TAG {
            if let Ok(r) = e.payload_as::<FaceCheckResult>() {
                if r.check.decision == Decision::Pass {
                    fails = 0;
                } else {
                    fails = fails.saturating_add(1);
                }
                d.face = Some(FaceFacts { passed: fails == 0, failed: fails });
            }
        } else if e.tag == InstanceAnswer::TAG {
            answers.extend(e.payload_as::<InstanceAnswer>().ok());
        } else if e.tag == InstanceFinished::TAG
            && let Ok(f) = e.payload_as::<InstanceFinished>()
        {
            finished.insert(f.instance);
        }
    }
    // The owner's profile decision counts only when it is not older than the profile the driver sent.
    let sent_at = d.profile.as_ref().map(|p| p.at_ms);
    d.profile_decision = records
        .driver_feed
        .iter()
        .filter(|e| sent_at.is_some_and(|at| e.times.wall.unix_millis() >= at))
        .filter_map(|e| {
            // md-x-int-w3-driver: md-owner writes its acceptance as a `TermsAccepted` record (tag 100); one authored by another device
            // than this phone (the owner's) counts as the profile accepted, as the Notify tag 0 does.
            if e.tag == PROFILE_ACCEPTED || (e.tag == TermsAccepted::TAG && e.id.device() != device) {
                Some(ProfileDecision::Accepted)
            } else if e.tag == PROFILE_DECLINED {
                Some(ProfileDecision::Declined)
            } else if e.tag == PROFILE_NEW_PHONE {
                Some(ProfileDecision::NewPhone)
            } else {
                None
            }
        })
        .next_back();
    let book = workflow_book(device, replica.now_ms, &merged);
    d.checklists = checklists(&book, &templates, &answers, &finished);
    replica.duty = d;
}
