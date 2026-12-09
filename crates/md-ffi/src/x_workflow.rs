//! Owner unit: md-x-core-workflow
//! Module `x_workflow` of md-ffi: the exports of md-core's workflow actions (publish a template, merge a record, materialise
//! instances, answer, finish, errand moves). Each write builds and signs through md-core (role rule and errand replay before
//! signing), applies through the session (so an upload is queued) and then updates the workflow book. Inputs are untrusted:
//! ids are 16 bytes, codes are range-checked by md-core, a bad value is `FfiError`, never a panic.

// An export takes the session, key store, actor, times and the record's own parts, as the shell passes them.
#![allow(clippy::too_many_arguments)]

use std::sync::{Arc, Mutex};

use md_core::x_workflow::{self as xw, WorkflowBook, WorkflowConfig, state_from_code, reason_from_code};
use md_records::envelope::TimeFields;
use md_types::ids::EventId;
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiDeviceRole, FfiTimes, Session, actor, bad, core_err, id128, lock};
use crate::bridge::{SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

/// One step of a template as published: the kind code (0 check, 1 choice, 2 number, 3 place, 4 time, 5 photo) and its label.
#[derive(uniffi::Record)]
pub struct FfiTemplateStep {
    pub kind: u8,
    pub label: String,
}

/// Approved leave, inclusive, as (year, month, day) pairs.
#[derive(uniffi::Record)]
pub struct FfiLeaveRange {
    pub from_year: i16,
    pub from_month: i8,
    pub from_day: i8,
    pub to_year: i16,
    pub to_month: i8,
    pub to_day: i8,
}

/// The workflow read model of one phone.
#[derive(uniffi::Object)]
pub struct Workflow(Mutex<WorkflowBook>);

fn times_of(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id)?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

fn event(b: &[u8]) -> Result<EventId, FfiError> {
    Ok(EventId::from_u128(id128(b)?))
}

#[uniffi::export]
impl Workflow {
    /// `zone` is an IANA id; the daily window opens at `window_hour:window_minute` local time.
    #[uniffi::constructor]
    pub fn new(zone: String, window_hour: i8, window_minute: i8, horizon_days: u32) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            let at = jiff_time(window_hour, window_minute).ok_or_else(|| bad("the window time is not a time of day"))?;
            Ok(Arc::new(Self(Mutex::new(WorkflowBook::new(WorkflowConfig { zone, at, horizon_days: horizon_days.min(31) })))))
        })
    }

    /// Tells the book which role a device has; a record from a device with no role is refused.
    pub fn set_role(&self, device: Vec<u8>, role: FfiDeviceRole) -> Result<(), FfiError> {
        guard(|| {
            let role = match role {
                FfiDeviceRole::Driver => md_core::x_records::DeviceRole::Driver,
                FfiDeviceRole::Owner => md_core::x_records::DeviceRole::Owner,
            };
            lock(&self.0).set_role(md_types::ids::DeviceId::from_u128(id128(&device)?), role);
            Ok(())
        })
    }

    /// Merges a record another device wrote (a pull): refused, with nothing changed, when its role or the errand replay says no.
    pub fn merge(&self, session: Arc<Session>, record: Vec<u8>) -> Result<bool, FfiError> {
        guard(|| {
            let core = lock(&session.core.0);
            let done = lock(&self.0).merge(core.store(), &record).map_err(core_err)?;
            Ok(done.outcome == md_records::ports::Appended::New)
        })
    }

    /// WF-21 and WF-15: makes the instances within the horizon, none on an approved leave day; returns their ids.
    pub fn materialise(&self, now_unix_ms: i64, leave: Vec<FfiLeaveRange>) -> Result<Vec<Vec<u8>>, FfiError> {
        guard(|| {
            let ranges: Vec<_> = leave.iter().map(|l| ((l.from_year, l.from_month, l.from_day), (l.to_year, l.to_month, l.to_day))).collect();
            let ids = lock(&self.0).materialise_with_leave(Timestamp::from_unix_millis(now_unix_ms), &ranges).map_err(core_err)?;
            Ok(ids.into_iter().map(|i| i.as_u128().to_be_bytes().to_vec()).collect())
        })
    }

    /// Owner: publishes the next version of a template.
    pub fn write_template_published(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, template: Vec<u8>, title: String, steps: Vec<FfiTemplateStep>, at_unix_ms: i64) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, id) = (actor(&actor_of)?, times_of(&times)?, event(&template)?);
            let steps: Vec<(u8, String)> = steps.into_iter().map(|s| (s.kind, s.label)).collect();
            let bytes = {
                let core = lock(&session.core.0);
                xw::build_template_from_parts(&a, core.store(), &SecureKeyStoreBridge::new(keys), times, &lock(&self.0), id, &title, &steps, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)?
            };
            self.applied(&session, bytes)
        })
    }

    /// Driver: one answer of an instance (`kind` and `value` as on the wire, see md-core x_workflow); the same record `md_core::x_workflow::instance_answer` appends.
    pub fn write_instance_answer(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, instance: Vec<u8>, step: u32, kind: u8, value: i64, at_unix_ms: i64) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, id) = (actor(&actor_of)?, times_of(&times)?, event(&instance)?);
            let answer = xw::answer_from_parts(kind, value).map_err(core_err)?;
            let bytes = {
                let core = lock(&session.core.0);
                xw::build_instance_answer(&a, core.store(), &SecureKeyStoreBridge::new(keys), times, &lock(&self.0), id, step, &answer, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)?
            };
            self.applied(&session, bytes)
        })
    }

    /// Driver: finishes an instance.
    pub fn write_instance_finished(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, instance: Vec<u8>, at_unix_ms: i64) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, id) = (actor(&actor_of)?, times_of(&times)?, event(&instance)?);
            let bytes = {
                let core = lock(&session.core.0);
                xw::build_instance_finished(&a, core.store(), &SecureKeyStoreBridge::new(keys), times, &lock(&self.0), id, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)?
            };
            self.applied(&session, bytes)
        })
    }

    /// An errand move (`state` 0 requested .. 7 cancelled; `reason` only for waiting and abandoned); refused before signing when replay refuses it.
    pub fn write_errand_transition(&self, session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, errand: Vec<u8>, state: u8, reason: Option<u8>, at_unix_ms: i64) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, id) = (actor(&actor_of)?, times_of(&times)?, event(&errand)?);
            let to = state_from_code(state).ok_or_else(|| bad("unknown errand state"))?;
            let reason = reason.map(|r| reason_from_code(r).ok_or_else(|| bad("unknown errand reason"))).transpose()?;
            let bytes = {
                let core = lock(&session.core.0);
                xw::build_errand_transition(&a, core.store(), &SecureKeyStoreBridge::new(keys), times, &lock(&self.0), id, to, reason, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)?
            };
            self.applied(&session, bytes)
        })
    }
}

impl Workflow {
    /// Applies the signed bytes through the session (an upload is queued) and then updates the book.
    fn applied(&self, session: &Session, bytes: Vec<u8>) -> Result<bool, FfiError> {
        let new = session.apply(bytes.clone())?;
        lock(&self.0).ingest(&bytes).map_err(core_err)?;
        Ok(new)
    }
}

fn jiff_time(hour: i8, minute: i8) -> Option<xw::Time> {
    xw::Time::new(hour, minute, 0, 0).ok()
}
