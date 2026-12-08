//! Owner unit: md-x-server-access
//! The md-ffi exports of the server-enforced access rules (PRV-017, PRV-025, PROF-010, UR-28, INT-16): thin calls into
//! `md_core::x_access` and `md_core::x_consent`. `join_driver` is the one way the phone app gets the data of a driver's
//! enrolment: it refuses a date of birth that makes the driver under 18 before anything leaves the phone (the server checks
//! again). Every input is untrusted: ids are 16 big-endian bytes, byte lists are capped, a refusal is an error value.

use std::sync::Arc;

use md_core::x_access as ax;
use md_core::x_consent::{self as cx, Date};
use md_types::ids::DeviceId;
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiTimes, Session};
use crate::bridge::SecureKeyStoreFfi;
use crate::errors::{FfiError, guard};
use crate::x_consent::{FfiExport, bad, core_err, id128, out, records_in, write};

/// A device key is a SEC1 P-256 point, at most 65 bytes.
const MAX_KEY: usize = 65;
const MAX_INVITE: usize = 256;
const MAX_OWNERS: usize = 64;

/// What the phone sends to enrol as a driver: the shell puts these into the `EnrolDriverRequest` body
/// (`device_id` as 32 lower-case hex digits, the key base64url, the date as `date_of_birth`).
#[derive(uniffi::Record)]
pub struct FfiJoinRequest {
    pub device_id: Vec<u8>,
    pub device_public_key: Vec<u8>,
    pub invite_code: String,
    /// `YYYY-MM-DD`.
    pub date_of_birth: String,
}

/// Joining as a driver (PRV-025): `Ok` only for a date of birth that makes the driver 18 or older on `now_unix_ms` (UTC date).
#[uniffi::export]
pub fn join_driver(device_id: Vec<u8>, device_public_key: Vec<u8>, invite_code: String, year: u16, month: u8, day: u8, now_unix_ms: i64) -> Result<FfiJoinRequest, FfiError> {
    guard(|| {
        id128(&device_id)?;
        if device_public_key.is_empty() || device_public_key.len() > MAX_KEY || invite_code.is_empty() || invite_code.len() > MAX_INVITE {
            return Err(bad("the device key or the invite code has a wrong size"));
        }
        let dob = Date::new(year, month, day).map_err(bad)?;
        cx::check_age(dob, Timestamp::from_unix_millis(now_unix_ms)).map_err(core_err)?;
        Ok(FfiJoinRequest { device_id, device_public_key, invite_code, date_of_birth: format!("{year:04}-{month:02}-{day:02}") })
    })
}

/// Owner: approves a new driver phone (its id and SEC1 key), optionally replacing `old_device`: writes the approval, then the
/// chain link (old device, new device, the head of the old chain this phone holds). `true` when both were new.
#[uniffi::export]
#[allow(clippy::too_many_arguments)]
pub fn new_device_approve(
    session: Arc<Session>,
    keys: Arc<dyn SecureKeyStoreFfi>,
    actor_of: FfiActor,
    times_of: FfiTimes,
    new_device: Vec<u8>,
    new_device_key: Vec<u8>,
    old_device: Option<Vec<u8>>,
    at_unix_ms: i64,
) -> Result<bool, FfiError> {
    guard(|| {
        if new_device_key.len() > MAX_KEY {
            return Err(bad("a device key is at most 65 bytes"));
        }
        let new = DeviceId::from_u128(id128(&new_device)?);
        let old = old_device.map(|d| id128(&d).map(DeviceId::from_u128)).transpose()?;
        let at = Timestamp::from_unix_millis(at_unix_ms);
        let nd = ax::NewDevice { device: new, key: new_device_key, replaces: old, at };
        let first = write(&session, keys.clone(), &actor_of, &times_of, |a, s, k, t| ax::build_new_device_approval(a, s, k, t, &nd).map_err(core_err))?;
        match old {
            Some(old) => {
                let second = write(&session, keys, &actor_of, &times_of, |a, s, k, t| ax::build_new_device_chain(a, s, k, t, new, old, at).map_err(core_err))?;
                Ok(first && second)
            }
            None => Ok(first),
        }
    })
}

/// The driver's export of `device` and the phones it replaced (PRV-017): `records` are the household records the phone holds,
/// `owner_devices` the owner devices whose chain records are believed. Records of another driver are left out.
#[uniffi::export]
pub fn driver_export_all(device: Vec<u8>, owner_devices: Vec<Vec<u8>>, records: Vec<Vec<u8>>) -> Result<FfiExport, FfiError> {
    guard(|| {
        records_in(&records)?;
        if owner_devices.len() > MAX_OWNERS {
            return Err(bad(format!("at most {MAX_OWNERS} owner devices")));
        }
        let owners = owner_devices.iter().map(|d| id128(d).map(DeviceId::from_u128)).collect::<Result<Vec<_>, _>>()?;
        ax::driver_export_with_history(DeviceId::from_u128(id128(&device)?), &owners, &records).map(out).map_err(core_err)
    })
}
