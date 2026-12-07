//! Owner unit: md-x-core-fuel
//! Module `x_fuel` of md-server: the server's reader of the fuel records and the stations route. The server writes no
//! household record. A fill (`FuelEventRecord`) and its evidence bundle (`FuelEvidenceBundle`) are the driver device's; a
//! station mark (`FuelStationMarked`) is the owner device's; a record of the wrong role, or one that does not decode, is stored
//! and skipped with a count, never refused (the same rule as the evidence reader in `routes::evidence`). A bundle becomes one
//! `FuelBundle` observation citing the fill's record (FUEL-011, FUEL-012); the flag pass turns it into one flag, once per fill.
//! `GET /v1/households/{id}/fuel-stations` gives any device of the household the stations the owner has marked (FUEL-038): the
//! driver phone cannot read the whole log, so this is its scoped projection.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use md_core::x_fuel::{FuelStationMarked, record_to_event};
use md_flags::engine::{FlagKind, IntegrityLevel, Observation};
use md_fuel::x_record_kinds::{FuelEventRecord, FuelEvidenceBundle};
use md_identity::roles::Role;
use md_records::{envelope::Envelope, kind::RecordKind};
use md_types::ids::{DeviceId, EventId, RecordId};
use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::{
    edge::problem,
    routes::{Api, ApiError, Caller, flags::{RecordEvidence, Skipped}},
};

/// The payload of `rec` as kind `K`, if the signing device has the role `want`. `Ok(None)`: a newer version, stored and skipped
/// without a count. `Err`: counted.
fn take<K: RecordKind>(rec: &Envelope, role: Option<Role>, want: Role) -> Result<Option<K>, &'static str> {
    if role != Some(want) {
        return Err("signed by a device of the wrong role");
    }
    match rec.schema_version.cmp(&K::SCHEMA_VERSION) {
        Ordering::Greater => Ok(None),
        Ordering::Less => Err("an older version with no reader"),
        Ordering::Equal => rec.payload_as::<K>().map(Some).map_err(|_| "the payload does not decode"),
    }
}

/// Reads the fuel records of the household's log into the flag pass's evidence. Called by `routes::evidence::read_evidence`.
pub fn read(envs: &[Envelope], roles: &HashMap<DeviceId, Role>, out: &mut RecordEvidence) {
    let mut fills: HashMap<EventId, RecordId> = HashMap::new();
    let mut bundles: Vec<(RecordId, FuelEvidenceBundle)> = Vec::new();
    for rec in envs {
        let role = roles.get(&rec.id.device()).copied();
        let seen = if rec.tag == FuelEventRecord::TAG {
            take::<FuelEventRecord>(rec, role, Role::Driver).and_then(|k| match k {
                // A fill that fails md-fuel's own checks (no litres, no amount) is not evidence of anything.
                Some(k) => record_to_event(&k, rec.times.elapsed_realtime_ms).map(|_| {
                    fills.entry(k.id).or_insert(rec.id);
                }).map_err(|_| "the fill does not pass the fuel checks"),
                None => Ok(()),
            })
        } else if rec.tag == FuelEvidenceBundle::TAG {
            take::<FuelEvidenceBundle>(rec, role, Role::Driver).map(|k| bundles.extend(k.map(|b| (rec.id, b))))
        } else if rec.tag == FuelStationMarked::TAG {
            take::<FuelStationMarked>(rec, role, Role::Owner).map(drop)
        } else {
            continue;
        };
        if let Err(why) = seen {
            out.skipped.push(Skipped { record: rec.id, why });
        }
    }
    let mut cited = BTreeSet::new();
    for (bundle_record, b) in bundles {
        match fills.get(&b.event) {
            // A device's bundle cites only that device's own fill.
            Some(fill) if fill.device() == bundle_record.device() => {
                if cited.insert(*fill) {
                    out.evidence.observations.push(Observation::new(FlagKind::FuelBundle, b.raised_at, IntegrityLevel::None, vec![*fill]));
                }
            }
            _ => out.skipped.push(Skipped { record: bundle_record, why: "a fuel bundle with no fill of the same device" }),
        }
    }
}

/// One marked station as the driver phone reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelStationDto {
    pub place: u32,
    pub name: String,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub radius_m: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelStationsResponse {
    pub stations: Vec<FuelStationDto>,
}

/// The stations in force: for each place the last mark of an owner device wins, and a place whose last mark is off is dropped.
pub fn stations_of(envs: &[Envelope], roles: &HashMap<DeviceId, Role>) -> Vec<FuelStationDto> {
    let mut by_place: BTreeMap<u32, FuelStationMarked> = BTreeMap::new();
    for rec in envs.iter().filter(|r| r.tag == FuelStationMarked::TAG) {
        if let Ok(Some(k)) = take::<FuelStationMarked>(rec, roles.get(&rec.id.device()).copied(), Role::Owner) {
            by_place.insert(k.place, k);
        }
    }
    by_place
        .into_values()
        .filter(|s| s.active)
        .map(|s| FuelStationDto { place: s.place, name: s.name, lat_e7: s.lat_e7, lon_e7: s.lon_e7, radius_m: s.radius_m })
        .collect()
}

/// `GET /v1/households/{household_id}/fuel-stations`: any device of the household (its own household only).
pub async fn stations(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Result<Response, ApiError> {
    let household = codec::household_id_from_hex(&h)?;
    if household != caller.household {
        return Ok(problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller"));
    }
    let envs = api.state.records(household).await?;
    let mut roles = HashMap::new();
    for device in envs.iter().filter(|r| r.tag == FuelStationMarked::TAG).map(|r| r.id.device()).collect::<BTreeSet<_>>() {
        if let Some(role) = api.directory.device_role(household, device).await {
            roles.insert(device, role);
        }
    }
    Ok(Json(FuelStationsResponse { stations: stations_of(&envs, &roles) }).into_response())
}
