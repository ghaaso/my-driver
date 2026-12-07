//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-workflow (`TagOwner::Workflow`, offsets 0-4, version 1): every workflow fact is an append-only
//! event (DEFINITION.md:380 WF-01). Fields follow `Template`/`TemplateVersion` (templates.rs, WF-17), `Instance` and
//! `Answer` (instances.rs), `Errand`/`ErrandState` (errands.rs) and `Waiver`/`Target` (waivers.rs).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::ids::EventId;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn event(r: &mut Reader<'_>) -> Result<EventId, CborError> {
    r.u128().map(EventId::from_u128)
}

fn at(r: &mut Reader<'_>) -> Result<Timestamp, CborError> {
    r.i64().map(Timestamp::from_unix_millis)
}

/// A template published at a version: title and steps (step kind code and label; no free-text answer exists, WF-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplatePublished {
    pub template: EventId,
    pub version: u32,
    pub title: String,
    pub steps: Vec<(u8, String)>,
    pub at: Timestamp,
}

record_kind!(TemplatePublished, owner: TagOwner::Workflow, offset: 0, version: 1, requires_place: false,
    encode: |c: &TemplatePublished, w: &mut Writer| {
        w.array(5)?.u128(c.template.as_u128())?.u64(u64::from(c.version))?.text(&c.title)?;
        put_list(w, &c.steps, |w, (k, label)| w.array(2)?.u64(u64::from(*k))?.text(label).map(drop))?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let template = event(r)?;
        let version = r.u32()?;
        let title = r.text()?.to_owned();
        let steps = get_list(r, |r| {
            r.array(2)?;
            let k = u8::try_from(r.u64()?).map_err(|_| CborError::Range("step kind"))?;
            Ok((k, r.text()?.to_owned()))
        })?;
        Ok(TemplatePublished { template, version, title, steps, at: at(r)? })
    });

/// One answer: kind 0 check (value 0 or 1), 1 choice, 2 number, 3 place (value = accuracy in metres),
/// 4 time (value = unix ms), 5 photos (value = how many; the photos are media records).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstanceAnswer {
    pub instance: EventId,
    pub step: u32,
    pub kind: u8,
    pub value: i64,
    pub at: Timestamp,
}

record_kind!(InstanceAnswer, owner: TagOwner::Workflow, offset: 1, version: 1, requires_place: false,
    encode: |c: &InstanceAnswer, w: &mut Writer| {
        w.array(5)?.u128(c.instance.as_u128())?.u64(u64::from(c.step))?.u64(u64::from(c.kind))?.i64(c.value)?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let instance = event(r)?;
        let (step, kind) = (r.u32()?, r.u64()?);
        if kind > 5 {
            return Err(BAD("unknown answer kind"));
        }
        let value = r.i64()?;
        if kind == 0 && !(0..=1).contains(&value) {
            return Err(BAD("a check answer is 0 or 1"));
        }
        Ok(InstanceAnswer { instance, step, kind: kind as u8, value, at: at(r)? })
    });

/// An instance closed: status 0 complete, 1 expired, 2 abandoned. Names its template and version (WF-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstanceFinished {
    pub instance: EventId,
    pub template: EventId,
    pub version: u32,
    pub status: u8,
    pub at: Timestamp,
}

record_kind!(InstanceFinished, owner: TagOwner::Workflow, offset: 2, version: 1, requires_place: false,
    encode: |c: &InstanceFinished, w: &mut Writer| {
        w.array(5)?.u128(c.instance.as_u128())?.u128(c.template.as_u128())?.u64(u64::from(c.version))?;
        w.u64(u64::from(c.status))?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let (instance, template, version) = (event(r)?, event(r)?, r.u32()?);
        let status = r.u64()?;
        if status > 2 {
            return Err(BAD("unknown instance status"));
        }
        Ok(InstanceFinished { instance, template, version, status: status as u8, at: at(r)? })
    });

/// `ErrandState` as 0 requested, 1 accepted, 2 en route, 3 at place, 4 waiting, 5 done, 6 abandoned, 7 cancelled;
/// a reason code only for waiting and abandoned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrandTransition {
    pub errand: EventId,
    pub state: u8,
    pub reason: Option<u8>,
    pub at: Timestamp,
}

record_kind!(ErrandTransition, owner: TagOwner::Workflow, offset: 3, version: 1, requires_place: false,
    encode: |c: &ErrandTransition, w: &mut Writer| {
        w.array(4)?.u128(c.errand.as_u128())?.u64(u64::from(c.state))?;
        put_opt(w, c.reason.as_ref(), |w, x| w.u64(u64::from(*x)).map(drop))?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let errand = event(r)?;
        let state = r.u64()?;
        if state > 7 {
            return Err(BAD("unknown errand state"));
        }
        let reason = get_opt(r, |r| u8::try_from(r.u64()?).map_err(|_| CborError::Range("reason")))?;
        if reason.is_some() && !matches!(state, 4 | 6) {
            return Err(BAD("only waiting and abandoned carry a reason"));
        }
        Ok(ErrandTransition { errand, state: state as u8, reason, at: at(r)? })
    });

/// A waiver of a whole instance (step `None`) or one step; the reason is not empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaiverRecord {
    pub instance: EventId,
    pub step: Option<u32>,
    pub reason: String,
    pub at: Timestamp,
}

record_kind!(WaiverRecord, owner: TagOwner::Workflow, offset: 4, version: 1, requires_place: false,
    encode: |c: &WaiverRecord, w: &mut Writer| {
        w.array(4)?.u128(c.instance.as_u128())?;
        put_opt(w, c.step.as_ref(), |w, s| w.u64(u64::from(*s)).map(drop))?;
        w.text(&c.reason)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let instance = event(r)?;
        let step = get_opt(r, |r| r.u32())?;
        let reason = r.text()?.to_owned();
        if reason.trim().is_empty() {
            return Err(BAD("a waiver needs a reason"));
        }
        Ok(WaiverRecord { instance, step, reason, at: at(r)? })
    });
