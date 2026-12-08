//! Owner unit: md-x-server-access
//! Module `x_access` of md-core: the owner's approval of a new driver phone (PROF-010, UR-28, INT-16) and the driver export
//! across a replaced phone (PRV-017). The owner device writes two records, both signed by it: `NewDeviceApproval` (the new
//! device, its key, the old device) and `NewDeviceChain` (old device, new device, the head of the old chain this owner
//! device holds). The server adds the device and links the chains (md-server `x_server_access`). Role rule, before anything
//! is signed: only an owner device approves.

use md_consent::exports::{Export, driver_export};
pub use md_consent::minors::DriverAgeError;
pub use md_consent::monitoring::DutyRefusal;
use md_consent::x_consent::export_record;
use md_identity::x_record_kinds::NewDeviceApproval;
use md_integrity::x_record_kinds::NewDeviceChain;
use md_records::chain::GENESIS;
use md_records::envelope::{Envelope, TimeFields};
use md_records::ports::Store;
use md_types::ids::{DeviceId, RecordId};
use md_types::time::Timestamp;
use p256::ecdsa::VerifyingKey;

use crate::ports::SecureKeyStore;
use crate::session::SessionError;
use crate::store::HouseholdStore;
use crate::x_consent::ExportError;
use crate::x_records::{Actor, DeviceRole, RecordWriteError, build, log};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AccessError {
    #[error("{0}")]
    Write(RecordWriteError),
    #[error("the new device's key is not a P-256 public key")]
    BadKey,
    #[error("a device cannot replace itself")]
    SameDevice,
}

/// The phone an owner approves: its id and SEC1 key, the phone it replaces (if any) and the time of the approval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewDevice {
    pub device: DeviceId,
    pub key: Vec<u8>,
    pub replaces: Option<DeviceId>,
    pub at: Timestamp,
}

/// The hash of the newest record of `device` in this store; `GENESIS` when the store holds none of its records.
pub fn chain_head<S: Store>(store: &HouseholdStore<S>, device: DeviceId) -> Result<[u8; 32], AccessError> {
    let raw = store.store();
    let w = AccessError::Write;
    let Some(last) = raw.last_seq(device).map_err(|e| w(log(SessionError::Store(e))))? else { return Ok(GENESIS) };
    let id = RecordId::new(device, last);
    let bytes = raw.get(id).map_err(|e| w(log(SessionError::Store(e))))?.ok_or(w(RecordWriteError::MissingLast(id)))?;
    Envelope::decode(&bytes).map_err(|e| w(RecordWriteError::Envelope(e)))?.hash().map_err(|e| w(RecordWriteError::Cbor(e)))
}

/// Owner: the signed approval of `new_device` (with its key); `old_device` is the phone it replaces, if any.
pub fn build_new_device_approval<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    nd: &NewDevice,
) -> Result<Vec<u8>, AccessError> {
    if a.role != DeviceRole::Owner {
        return Err(AccessError::Write(RecordWriteError::RoleRefused { role: a.role, what: "a new-device approval" }));
    }
    if nd.replaces == Some(nd.device) {
        return Err(AccessError::SameDevice);
    }
    VerifyingKey::from_sec1_bytes(&nd.key).map_err(|_| AccessError::BadKey)?;
    let rec = NewDeviceApproval { new_device: nd.device.as_u128(), new_device_key: nd.key.clone(), old_device: nd.replaces.map(DeviceId::as_u128), at: nd.at };
    build(a, store, keys, times, None, &rec, false).map_err(AccessError::Write)
}

/// Owner: the signed chain link, second record of a replacement: the new device's chain follows the head of the old one that
/// this device holds (INT-16). Build it after the approval is applied.
pub fn build_new_device_chain<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    new_device: DeviceId,
    old_device: DeviceId,
    at: Timestamp,
) -> Result<Vec<u8>, AccessError> {
    if a.role != DeviceRole::Owner {
        return Err(AccessError::Write(RecordWriteError::RoleRefused { role: a.role, what: "a new-device chain record" }));
    }
    let rec = NewDeviceChain { at, old_device: old_device.as_u128(), new_device: new_device.as_u128(), old_head: chain_head(store, old_device)? };
    build(a, store, keys, times, None, &rec, false).map_err(AccessError::Write)
}

/// Both records of an approval, applied one after the other (a phone without a session queue); the chain link only when a
/// phone is replaced.
pub fn approve_new_device<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    nd: &NewDevice,
) -> Result<(), AccessError> {
    let apply = |b: &[u8]| store.apply(b).map(drop).map_err(|e| AccessError::Write(log(e)));
    apply(&build_new_device_approval(a, store, keys, times, nd)?)?;
    if let Some(old) = nd.replaces {
        apply(&build_new_device_chain(a, store, keys, times, nd.device, old, nd.at)?)?;
    }
    Ok(())
}

/// The (old, new) device pairs of the owner-signed chain records among `envs`; a chain record signed by a device `is_owner`
/// does not vouch for is ignored (a driver cannot link another driver's phone to its own).
pub fn device_links(envs: &[Envelope], is_owner: impl Fn(DeviceId) -> bool) -> Vec<(DeviceId, DeviceId)> {
    use md_records::kind::RecordKind;
    envs.iter()
        .filter(|e| e.tag == NewDeviceChain::TAG && is_owner(e.id.device()))
        .filter_map(|e| e.payload_as::<NewDeviceChain>().ok())
        .map(|c| (DeviceId::from_u128(c.old_device), DeviceId::from_u128(c.new_device)))
        .collect()
}

/// `device` and every phone it replaced, directly or through earlier replacements.
pub fn devices_of_driver(device: DeviceId, links: &[(DeviceId, DeviceId)]) -> Vec<DeviceId> {
    let mut out = vec![device];
    let mut i = 0;
    while let Some(&d) = out.get(i) {
        for (old, new) in links {
            if *new == d && !out.contains(old) {
                out.push(*old);
            }
        }
        i += 1;
    }
    out
}

/// PRV-017: the export of `device` and the phones it replaced, from `records` (any household records; those of other devices
/// are left out). `owner_devices` are the owner devices whose chain records are believed.
pub fn driver_export_with_history(device: DeviceId, owner_devices: &[DeviceId], records: &[Vec<u8>]) -> Result<Export, ExportError> {
    let envs: Vec<Envelope> = records.iter().map(|b| Envelope::decode(b).map_err(|e| ExportError::Record(e.to_string()))).collect::<Result<_, _>>()?;
    let mine = devices_of_driver(device, &device_links(&envs, |d| owner_devices.contains(&d)));
    let own: Vec<Vec<u8>> = envs.iter().zip(records).filter(|(e, _)| mine.contains(&e.id.device())).map(|(_, b)| b.clone()).collect();
    let own: Vec<Envelope> = own.iter().map(|b| Envelope::decode(b).map_err(|e| ExportError::Record(e.to_string()))).collect::<Result<_, _>>()?;
    Ok(driver_export(&own.iter().map(export_record).collect::<Vec<_>>()))
}
