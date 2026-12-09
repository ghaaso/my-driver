//! Owner unit: md-x-int-host
//! `DriverSim`: a simulated driver's phone. It enrols with an invite code and plays a K5 scenario (`md_client::Scenario`): each
//! `write` step builds the record with md-core's own driver writer, signs it with the device key, adds it to the device's chain
//! (`Device::append_record`), and an `upload` step sends the chain to the server. The times of the steps are relative to the start
//! of the run (`"at":"+5m"`), the ids named in a scenario (`"checklist"`, `"trip-1"`) are made here from the name.
//!
//! Checklists and errands: a driver cannot pull, so the template (and the errand records) come from `GET .../workflow`, whose
//! driver form is the signed records to merge; the name `"checklist"` (and any other name used as an `instance`) is bound, in order of
//! first use, to the household's earliest-dated instance that was not bound yet. A scenario that answers a checklist the owner has not
//! published is refused with a clear message, never skipped.
//!
//! The writers that need more than the log (`record_fill`) are not played: the step is refused (exit status 1 in the binary).

use std::collections::BTreeMap;
use std::time::Duration;

use md_client::scenario::{Scenario, Step};
use md_client::{Device, Role};
use md_core::ports::{NetTransport, SecureKeyStore};
use md_core::store::HouseholdStore;
use md_core::x_consent::{self as cx, Decision};
use md_core::x_location as loc;
use md_core::x_records::{Actor, DeviceRole, build_duty_started, duty_started_kind};
use md_core::x_workflow::{self as xw, Time, WorkflowBook, WorkflowConfig};
use md_location::x_record_kinds::FixData;
use md_owner::cycle::MemLog;
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId};
use md_types::time::Timestamp;
use md_workflow::x_record_kinds::{ErrandTransition, TemplatePublished};
use p256::ecdsa::VerifyingKey;
use serde_json::Value;

use crate::sim::{SimError, envelopes_of, household_path, id_of_name, media_get, media_put, now_ms};

const ZONE: &str = "Asia/Karachi";
/// The phone's monotonic clock starts this long before the first step (a record's `elapsed_realtime_ms` is never 0).
const BOOT_OFFSET_MS: u64 = 1_000;

/// How `play` runs a scenario.
#[derive(Clone, Copy, Debug)]
pub struct PlayOptions {
    /// What `"at":"+0s"` means, Unix milliseconds.
    pub start_ms: i64,
    /// The longest a `wait_ms` step really waits (a scenario may ask for a day).
    pub max_wait_ms: u64,
}

impl PlayOptions {
    pub fn now() -> Self {
        Self { start_ms: now_ms(), max_wait_ms: 1_000 }
    }
}

/// What a scenario did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayReport {
    pub steps: usize,
    /// Records written to the device's chain.
    pub written: usize,
    /// Records the server accepted in the upload steps.
    pub uploaded: usize,
}

pub struct DriverSim<T: NetTransport, K: SecureKeyStore + Clone> {
    device: Device<T, K>,
    keys: K,
    log: Option<HouseholdStore<MemLog>>,
    book: WorkflowBook,
    /// The scenario's names for checklist instances, and the instance each one is bound to.
    bound: BTreeMap<String, EventId>,
    /// What `"at":"+0s"` meant for the writes so far (their elapsed time is counted from it).
    start_ms: i64,
}

fn write_err(writer: &str, why: impl std::fmt::Display) -> SimError {
    SimError::Write { writer: writer.to_owned(), why: why.to_string() }
}

fn field<'a>(args: &'a Value, writer: &str, key: &str) -> Result<&'a Value, SimError> {
    args.get(key).ok_or_else(|| write_err(writer, format!("the argument {key} is missing")))
}

fn int_of(args: &Value, writer: &str, key: &str) -> Result<i64, SimError> {
    field(args, writer, key)?.as_i64().ok_or_else(|| write_err(writer, format!("{key} is not a whole number")))
}

fn int32_of(args: &Value, writer: &str, key: &str) -> Result<i32, SimError> {
    i32::try_from(int_of(args, writer, key)?).map_err(|_| write_err(writer, format!("{key} is out of range")))
}

fn u32_of(args: &Value, writer: &str, key: &str) -> Result<u32, SimError> {
    u32::try_from(int_of(args, writer, key)?).map_err(|_| write_err(writer, format!("{key} is out of range")))
}

fn u8_of(args: &Value, writer: &str, key: &str) -> Result<u8, SimError> {
    u8::try_from(int_of(args, writer, key)?).map_err(|_| write_err(writer, format!("{key} is out of range")))
}

fn position_of(args: &Value, writer: &str) -> Result<LatLon, SimError> {
    let pos = field(args, writer, "position")?;
    let lat = Latitude::from_e7(int32_of(pos, writer, "lat_e7")?).map_err(|e| write_err(writer, e))?;
    let lon = Longitude::from_e7(int32_of(pos, writer, "lon_e7")?).map_err(|e| write_err(writer, e))?;
    Ok(LatLon::new(lat, lon))
}

/// A fix as the scenarios give it: `{"position":{lat_e7,lon_e7},"accuracy_m","is_mock","provider"?}` at time `at_ms`.
fn fix_data(fix: &Value, writer: &str, at_ms: i64) -> Result<FixData, SimError> {
    let pos = field(fix, writer, "position")?;
    let provider = if fix.get("provider").is_some() { u8_of(fix, writer, "provider")? } else { 0 };
    if provider > 3 {
        return Err(write_err(writer, "provider is 0 gps, 1 network, 2 fused or 3 other"));
    }
    Ok(FixData {
        at: Timestamp::from_unix_millis(at_ms),
        lat_e7: int32_of(pos, writer, "lat_e7")?,
        lon_e7: int32_of(pos, writer, "lon_e7")?,
        accuracy_m: u32_of(fix, writer, "accuracy_m")?,
        is_mock: fix.get("is_mock").and_then(Value::as_bool).unwrap_or(false),
        provider,
    })
}

impl<T: NetTransport, K: SecureKeyStore + Clone> DriverSim<T, K> {
    /// Opens (or starts) the driver's device folder. A folder that holds an owner's device is refused.
    pub fn open(folder: impl Into<std::path::PathBuf>, transport: T, keys: K) -> Result<Self, SimError> {
        let device = Device::open(folder, transport, keys.clone()).map_err(SimError::client)?;
        if device.role().is_some_and(|r| r != Role::Driver) {
            return Err(SimError::Refused("this folder belongs to the owner's device".to_owned()));
        }
        let book = Self::new_book()?;
        Ok(Self { device, keys, log: None, book, bound: BTreeMap::new(), start_ms: now_ms() })
    }

    fn new_book() -> Result<WorkflowBook, SimError> {
        let at = Time::new(8, 0, 0, 0).map_err(|e| SimError::Refused(format!("the checklist hour: {e}")))?;
        Ok(WorkflowBook::new(WorkflowConfig { zone: ZONE.to_owned(), at, horizon_days: 3 }))
    }

    pub fn device(&self) -> &Device<T, K> {
        &self.device
    }

    pub fn device_mut(&mut self) -> &mut Device<T, K> {
        &mut self.device
    }

    pub fn device_id(&self) -> Result<DeviceId, SimError> {
        self.device.device_id().map_err(SimError::client)
    }

    pub fn household(&self) -> Option<HouseholdId> {
        self.device.household()
    }

    /// Enrols with the owner's invite code (`mdinv1.<household>.<code>`).
    pub fn enrol(&mut self, invite: &str) -> Result<(), SimError> {
        self.device.enrol_driver(invite).map_err(SimError::client)
    }

    /// Sends the own records the server does not have; returns how many it accepted.
    pub fn upload(&mut self) -> Result<usize, SimError> {
        self.device.upload().map_err(SimError::client)
    }

    /// `GET` of one of the household's server-built answers (`pay-book`, `workflow`, `fuel-stations`).
    pub fn show(&mut self, what: &str) -> Result<Value, SimError> {
        if !["pay-book", "workflow", "fuel-stations"].contains(&what) {
            return Err(SimError::Usage(format!("show: {what:?} is not pay-book, workflow or fuel-stations")));
        }
        let household = self.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
        self.device.get_json(&household_path(household, what)).map_err(SimError::client)
    }

    /// Stores a media object (a profile picture, a fuel photo); returns its content id.
    pub fn media_put(&mut self, kind: &str, bytes: &[u8]) -> Result<String, SimError> {
        media_put(&mut self.device, kind, bytes)
    }

    pub fn media_get(&mut self, content_id: &str) -> Result<(String, Vec<u8>), SimError> {
        media_get(&mut self.device, content_id)
    }

    fn actor(&self) -> Result<Actor, SimError> {
        let device = self.device_id()?;
        let household = self.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
        Ok(Actor { role: DeviceRole::Driver, device, household, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 })
    }

    /// The log md-core's writers read the last record from: this device's own chain, with its key registered.
    fn ensure_log(&mut self) -> Result<(), SimError> {
        if self.log.is_some() {
            return Ok(());
        }
        let me = self.device_id()?;
        let household = self.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
        let public = self.keys.public_key().map_err(|e| SimError::Client(md_client::ClientError::Key(e)))?;
        let key = VerifyingKey::from_sec1_bytes(&public).map_err(|_| SimError::Refused("the key store's public key is not a P-256 point".to_owned()))?;
        let mut log = HouseholdStore::new(MemLog::default(), household);
        for bytes in self.device.records_of(me).map_err(SimError::client)? {
            let env = md_records::envelope::Envelope::decode(&bytes).map_err(|e| SimError::Refused(format!("an own record does not decode: {e}")))?;
            md_records::ports::Store::append(log.store(), env.id, &bytes).map_err(|e| SimError::Refused(format!("own chain: {e}")))?;
        }
        log.register_device(me, key);
        self.book.set_role(me, DeviceRole::Driver);
        self.log = Some(log);
        Ok(())
    }

    fn times(&self, at_ms: i64) -> TimeFields {
        let elapsed = u64::try_from(at_ms.saturating_sub(self.start_ms)).unwrap_or(0).saturating_add(BOOT_OFFSET_MS);
        TimeFields { elapsed_realtime_ms: elapsed, boot_id: 1, wall: Timestamp::from_unix_millis(at_ms), gnss: None, last_anchor: None }
    }

    fn elapsed_ms(&self, at_ms: i64) -> u64 {
        self.times(at_ms).elapsed_realtime_ms
    }

    /// Applies built bytes to the log and the device's chain.
    fn adopt(&mut self, writer: &str, bytes: &[u8]) -> Result<(), SimError> {
        let log = self.log.as_ref().ok_or_else(|| write_err(writer, "no log"))?;
        log.apply(bytes).map_err(|e| write_err(writer, e))?;
        self.device.append_record(bytes).map_err(|e| write_err(writer, e))?;
        Ok(())
    }

    /// Reads the templates and errand moves from the server and merges them into the workflow book; returns how many records.
    pub fn refresh_workflow(&mut self) -> Result<usize, SimError> {
        self.ensure_log()?;
        let answer = self.show("workflow")?;
        let envs = envelopes_of(&answer)?;
        let me = self.device_id()?;
        let mut merged = 0usize;
        for env in &envs {
            let device = env.id.device();
            if device == me {
                continue;
            }
            let role = if env.tag == TemplatePublished::TAG {
                DeviceRole::Owner
            } else if let Ok(t) = env.payload_as::<ErrandTransition>() {
                xw::errand_owner(t.state)
            } else {
                continue;
            };
            self.book.set_role(device, role);
            let bytes = env.encode().map_err(|e| SimError::Refused(format!("a workflow record does not encode: {e}")))?;
            // A record the book already holds, or one it refuses (an unknown signer), is skipped: the owner's chain is the truth.
            if self.book.ingest(&bytes).is_ok() {
                merged += 1;
            }
        }
        self.book.materialise_with_leave(Timestamp::from_unix_millis(now_ms()), &[]).map_err(|e| SimError::Refused(format!("the checklists could not be made: {e}")))?;
        Ok(merged)
    }

    /// The instance a scenario name stands for: bound on first use to the earliest-dated instance not bound yet.
    fn instance_for(&mut self, name: &str) -> Result<EventId, SimError> {
        if let Some(id) = self.bound.get(name) {
            return Ok(*id);
        }
        if self.book.instance_ids().is_empty() {
            self.refresh_workflow()?;
        }
        let taken: Vec<EventId> = self.bound.values().copied().collect();
        let mut free: Vec<(Option<_>, EventId)> =
            self.book.instance_ids().into_iter().filter(|id| !taken.contains(id)).map(|id| (self.book.instance(id).and_then(|i| i.date), id)).collect();
        free.sort_by_key(|(date, id)| (*date, id.as_u128()));
        let (_, id) = free.first().copied().ok_or_else(|| SimError::Refused(format!("the checklist {name:?} is not published for this household yet")))?;
        self.bound.insert(name.to_owned(), id);
        Ok(id)
    }

    /// Plays a scenario; stops at the first step that fails.
    pub fn play(&mut self, scenario: &Scenario, options: &PlayOptions) -> Result<PlayReport, SimError> {
        self.start_ms = options.start_ms;
        let mut report = PlayReport::default();
        let mut at_ms = options.start_ms;
        for step in &scenario.steps {
            report.steps += 1;
            match step {
                Step::Write { writer, args, at } => {
                    if let Some(offset) = at {
                        at_ms = options.start_ms.saturating_add(i64::try_from(offset.0).unwrap_or(i64::MAX));
                    }
                    self.write(writer, args, at_ms)?;
                    report.written += 1;
                }
                Step::Upload => report.uploaded += self.upload()?,
                Step::Wait { ms } => std::thread::sleep(Duration::from_millis((*ms).min(options.max_wait_ms))),
            }
        }
        Ok(report)
    }

    /// One driver writer of K5, at time `at_ms`.
    pub fn write(&mut self, writer: &str, args: &Value, at_ms: i64) -> Result<(), SimError> {
        self.ensure_log()?;
        let actor = self.actor()?;
        let at = Timestamp::from_unix_millis(at_ms);
        let times = self.times(at_ms);
        let w = |e: &dyn std::fmt::Display| write_err(writer, e);
        let bytes = match writer {
            "terms_accept" => cx::build_terms(&actor, self.log_ref(writer)?, &self.keys, times, at).map_err(|e| w(&e))?,
            "contract_sign" => cx::build_contract(&actor, self.log_ref(writer)?, &self.keys, times, at).map_err(|e| w(&e))?,
            "consent_decide" => {
                let purpose = cx::purpose_of(u8_of(args, writer, "purpose")?).map_err(|e| w(&e))?;
                let given = field(args, writer, "given")?.as_bool().ok_or_else(|| write_err(writer, "given is not true or false"))?;
                let decision = if given { Decision::Given } else { Decision::Withdrawn };
                cx::build_consent(&actor, self.log_ref(writer)?, &self.keys, times, purpose, decision, at).map_err(|e| w(&e))?
            }
            "duty_start_check" => {
                cx::check_duty_start(&actor, self.log_ref(writer)?, at).map_err(|e| w(&e))?;
                return Ok(());
            }
            "write_duty_started" => {
                let pos = position_of(args, writer)?;
                let accuracy = args.get("accuracy_m").and_then(Value::as_u64).map(|m| u32::try_from(m).map(Metres::new)).transpose().map_err(|_| write_err(writer, "accuracy_m is out of range"))?;
                let is_mock = args.get("is_mock").and_then(Value::as_bool).unwrap_or(false);
                let bssid = args.get("bssid").and_then(Value::as_str);
                let warning = match args.get("warning") {
                    None | Some(Value::Null) => None,
                    Some(v) => Some((Metres::new(u32_of(v, writer, "distance_m")?), Metres::new(u32_of(v, writer, "radius_m")?))),
                };
                let kind = duty_started_kind(at, pos, accuracy, is_mock, bssid, warning).map_err(|e| w(&e))?;
                build_duty_started(&actor, self.log_ref(writer)?, &self.keys, times, &kind).map_err(|e| w(&e))?
            }
            "write_duty_event" => {
                let data = fix_data(field(args, writer, "fix")?, writer, at_ms)?;
                let fix = loc::clean_fix(&data, self.elapsed_ms(at_ms)).map_err(|e| w(&e))?;
                let bssid = match args.get("bssid").and_then(Value::as_str) {
                    None => None,
                    Some(text) => Some(parse_bssid(text).ok_or_else(|| write_err(writer, "bssid is not six colon-separated hex pairs"))?),
                };
                loc::duty_event(&actor, self.log_ref(writer)?, &self.keys, times, &fix, bssid).map_err(|e| w(&e))?
            }
            "write_parked_fix" => {
                let trip = id_of_name(field(args, writer, "trip")?.as_str().ok_or_else(|| write_err(writer, "trip is not a name"))?);
                let stop_start = u64::try_from(int_of(args, writer, "stop_start_elapsed_ms")?).map_err(|_| write_err(writer, "stop_start_elapsed_ms is negative"))?;
                let trail_args = field(args, writer, "trail")?.as_array().ok_or_else(|| write_err(writer, "trail is not a list"))?;
                let mut trail = Vec::with_capacity(trail_args.len());
                for (i, item) in trail_args.iter().enumerate() {
                    // The trail's fixes are taken in the stop's first minutes, one second apart.
                    let offset = u64::try_from(i).unwrap_or(0).saturating_add(1).saturating_mul(1_000);
                    let data = fix_data(item, writer, at_ms)?;
                    trail.push(loc::clean_fix(&data, stop_start.saturating_add(offset)).map_err(|e| w(&e))?);
                }
                match loc::parked_fix(&actor, self.log_ref(writer)?, &self.keys, times, trip, &trail, stop_start, None).map_err(|e| w(&e))? {
                    Some(bytes) => bytes,
                    // A stop with no usable fix in its first minutes writes nothing (as md-ffi's `write_parked_fix`, which answers false).
                    None => return Ok(()),
                }
            }
            "write_instance_answer" => {
                let name = field(args, writer, "instance")?.as_str().ok_or_else(|| write_err(writer, "instance is not a name"))?.to_owned();
                let instance = self.instance_for(&name)?;
                let step = u32_of(args, writer, "step")?;
                let answer = xw::answer_from_parts(u8_of(args, writer, "kind")?, int_of(args, writer, "value")?).map_err(|e| w(&e))?;
                xw::build_instance_answer(&actor, self.log_ref(writer)?, &self.keys, times, &self.book, instance, step, &answer, at).map_err(|e| w(&e))?
            }
            "write_instance_finished" => {
                let name = field(args, writer, "instance")?.as_str().ok_or_else(|| write_err(writer, "instance is not a name"))?.to_owned();
                let instance = self.instance_for(&name)?;
                xw::build_instance_finished(&actor, self.log_ref(writer)?, &self.keys, times, &self.book, instance, at).map_err(|e| w(&e))?
            }
            "write_errand_transition" => {
                let errand = id_of_name(field(args, writer, "errand")?.as_str().ok_or_else(|| write_err(writer, "errand is not a name"))?);
                let state = xw::state_from_code(u8_of(args, writer, "state")?).ok_or_else(|| write_err(writer, "unknown errand state"))?;
                let reason = match args.get("reason") {
                    None | Some(Value::Null) => None,
                    Some(_) => Some(xw::reason_from_code(u8_of(args, writer, "reason")?).ok_or_else(|| write_err(writer, "unknown errand reason"))?),
                };
                xw::build_errand_transition(&actor, self.log_ref(writer)?, &self.keys, times, &self.book, errand, state, reason, at).map_err(|e| w(&e))?
            }
            other => return Err(write_err(other, "this writer is not played by md-driver-sim (it needs more than the log)")),
        };
        self.adopt(writer, &bytes)?;
        if matches!(writer, "write_instance_answer" | "write_instance_finished" | "write_errand_transition") {
            self.book.ingest(&bytes).map_err(|e| write_err(writer, e))?;
        }
        Ok(())
    }

    fn log_ref(&self, writer: &str) -> Result<&HouseholdStore<MemLog>, SimError> {
        self.log.as_ref().ok_or_else(|| write_err(writer, "no log"))
    }
}

fn parse_bssid(text: &str) -> Option<[u8; 6]> {
    let mut out = [0u8; 6];
    let mut parts = text.split(':');
    for slot in &mut out {
        *slot = u8::from_str_radix(parts.next()?, 16).ok()?;
    }
    parts.next().is_none().then_some(out)
}
