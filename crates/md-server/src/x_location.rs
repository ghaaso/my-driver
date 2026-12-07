//! Owner unit: md-x-core-location
//! Server side of the location records. The evidence reader stores and checks the five location kinds (a driver device signed
//! them; anything else is skipped and counted, an undecodable payload likewise, a newer version is stored and skipped). An
//! emergency in an upload gives each owner device one urgent notice carrying the latest fix, through the Watchdog and the
//! outbox and push path (WATCH-009). An owner opening or closing a find session is told to each driver device as an outbox
//! notice of tier `find`, which the phone already polls (FIND-002).

use std::cmp::Ordering;

use md_core::x_location::{FIND_TIER, FindNotice};
use md_identity::roles::Role;
use md_location::x_record_kinds::{EmergencyEvent, FindRecord, HarshDriving, LocationEvent, ParkedFix};
use md_notify::tiers::Kind;
use md_records::{envelope::Envelope, kind::RecordKind};
use md_types::{
    ids::{EventId, HouseholdId, RecordId},
    time::Timestamp,
};

use crate::routes::{Api, ApiError, Caller};

fn check<K: RecordKind>(rec: &Envelope, role: Option<Role>) -> Result<(), &'static str> {
    if role != Some(Role::Driver) {
        return Err("signed by a device of the wrong role");
    }
    match rec.schema_version.cmp(&K::SCHEMA_VERSION) {
        Ordering::Greater => Ok(()),
        Ordering::Less => Err("an older version with no reader"),
        Ordering::Equal => rec.payload_as::<K>().map(drop).map_err(|_| "the payload does not decode"),
    }
}

/// The evidence reader's view of a location record: `None` when the tag is not a location kind, else whether it is usable.
pub fn read(rec: &Envelope, role: Option<Role>) -> Option<Result<(), &'static str>> {
    let tag = rec.tag;
    Some(if tag == LocationEvent::TAG {
        check::<LocationEvent>(rec, role)
    } else if tag == ParkedFix::TAG {
        check::<ParkedFix>(rec, role)
    } else if tag == FindRecord::TAG {
        check::<FindRecord>(rec, role)
    } else if tag == HarshDriving::TAG {
        check::<HarshDriving>(rec, role)
    } else if tag == EmergencyEvent::TAG {
        check::<EmergencyEvent>(rec, role)
    } else {
        return None;
    })
}

/// The emergencies in an upload that the household log does not hold yet, from a driver device. Read before the upload is
/// stored, so a repeated upload of the same record notifies nobody twice. The log is read only when the batch has one.
pub async fn new_emergencies(api: &Api, household: HouseholdId, caller: &Caller, records: &[Envelope]) -> Result<Vec<(RecordId, EmergencyEvent)>, ApiError> {
    if caller.role != Role::Driver {
        return Ok(Vec::new());
    }
    let found: Vec<(RecordId, EmergencyEvent)> = records
        .iter()
        .filter(|r| r.tag == EmergencyEvent::TAG && r.schema_version == EmergencyEvent::SCHEMA_VERSION)
        .filter_map(|r| r.payload_as::<EmergencyEvent>().ok().map(|e| (r.id, e)))
        .collect();
    if found.is_empty() {
        return Ok(found);
    }
    let stored: std::collections::HashSet<RecordId> = api.state.records(household).await?.iter().map(|e| e.id).collect();
    Ok(found.into_iter().filter(|(id, _)| !stored.contains(id)).collect())
}

fn degrees(e7: i32) -> String {
    let sign = if e7 < 0 { "-" } else { "" };
    let a = i64::from(e7).abs();
    format!("{sign}{}.{:07}", a / 10_000_000, a % 10_000_000)
}

/// One urgent notice per owner device for each new emergency (the Watchdog groups repeats within its window).
pub async fn notify_emergencies(api: &Api, household: HouseholdId, driver: &Caller, emergencies: &[(RecordId, EmergencyEvent)]) {
    for (_, e) in emergencies {
        let what = ["accident", "breakdown", "other emergency"].get(usize::from(e.kind)).copied().unwrap_or("emergency");
        let body = format!(
            "Emergency from the driver's phone: {what}. Latest fix {}, {} (accuracy {} m) at {} ms.",
            degrees(e.fix.lat_e7),
            degrees(e.fix.lon_e7),
            e.fix.accuracy_m,
            e.fix.at.unix_millis()
        );
        if let Some(flags) = api.flags() {
            flags.observe(api, household, Kind::DriverEmergency, driver.device, &body).await;
        } else {
            for owner in api.directory.owner_devices(household).await {
                if api.enqueue_notice(household, owner, "urgent", &body).await.is_err() {
                    tracing::warn!("could not queue an emergency notice");
                }
            }
        }
    }
}

/// An owner opened or closed a find session: every driver device of the household that has uploaded gets the notice.
// shortcut: a driver device that never uploaded is not known to the server state, so it hears nothing; list drivers in the directory if that matters.
pub async fn find_changed(api: &Api, household: HouseholdId, open: bool, now: Timestamp) {
    let notice = if open { FindNotice::Open { session: EventId::from_u128(u128::try_from(now.unix_millis()).unwrap_or(0)) } } else { FindNotice::Closed };
    let Ok(devices) = api.state.upload_times(household).await else { return };
    for (device, _) in devices {
        if api.directory.device_role(household, device).await == Some(Role::Driver) && api.enqueue_notice(household, device, FIND_TIER, &notice.body()).await.is_err() {
            tracing::warn!("could not queue a find notice");
        }
    }
}
