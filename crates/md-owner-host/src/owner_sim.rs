//! Owner unit: md-x-int-host
//! `OwnerSim`: a simulated owner's phone over md-client's `Device`: sign-up with a software passkey, invites, the sync step (upload,
//! pull, rebuild the `Replica`, then the owner cycle writes the flags the rule found), the K1 `query` and K2 `handle` of md-owner, and
//! the writes a command asks for (signed and uploaded by `md_owner::cycle`, the same code as the phone's `OwnerApp`).
//!
//! The software passkey is a P-256 key that lives only in this object: it signs the server's nonce as a raw 64-byte `r || s`
//! (what md-server's `PasskeyPolicy` expects). The device key is the `SecureKeyStore`'s (a `FileKeyStore` in the test vehicle), so
//! a flag closure signed with it is soft: a software key has no hardware attestation.

use md_client::{ClientError, Device, Role};
use md_core::ports::{NetTransport, SecureKeyStore};
use md_core::store::HouseholdStore;
use md_core::x_records::{Actor, DeviceRole};
use md_core::x_workflow::{self as xw, Time, WorkflowBook, WorkflowConfig};
use md_owner::cycle::{self, CycleDevice, CycleError, MemLog};
use md_owner::{CmdResult, CommandCtx, Replica};
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::elliptic_curve::Generate;
use serde_json::{Value, json};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::sim::{SimError, hex_of, media_get, media_put, now_ms};

/// The relying party the passkey belongs to (md-server's `MD_PASSKEY_RP_ID` default).
pub const RP_ID: &str = "mydriver.cc";
const RECOVERY_CODES: usize = 8;
const RECOVERY_CODE_CHARS: usize = 12;
/// Letters and digits without the look-alikes: 32 of them, so one random byte (low five bits) picks one uniformly.
const CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// What one sync did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncReport {
    /// Records the server accepted (own records, including the flags the cycle wrote).
    pub uploaded: usize,
    /// Other devices' records that were new here.
    pub pulled: usize,
    /// Flags the rule found that the cycle wrote as `FlagRaised` records.
    pub raised: usize,
}

/// The owner device as the owner cycle sees it.
struct Link<'a, T: NetTransport, K: SecureKeyStore>(&'a mut Device<T, K>);

fn dev_err(e: &ClientError) -> CycleError {
    CycleError::Device(e.to_string())
}

impl<T: NetTransport, K: SecureKeyStore> CycleDevice for Link<'_, T, K> {
    fn device_id(&self) -> Result<DeviceId, CycleError> {
        self.0.device_id().map_err(|e| dev_err(&e))
    }

    fn household(&self) -> Result<HouseholdId, CycleError> {
        self.0.household().ok_or_else(|| CycleError::Device("this device is not enrolled".to_owned()))
    }

    fn own_records(&self) -> Result<Vec<Vec<u8>>, CycleError> {
        let me = self.0.device_id().map_err(|e| dev_err(&e))?;
        self.0.records_of(me).map_err(|e| dev_err(&e))
    }

    fn append_record(&mut self, bytes: &[u8]) -> Result<(), CycleError> {
        self.0.append_record(bytes).map(drop).map_err(|e| dev_err(&e))
    }

    fn upload(&mut self) -> Result<usize, CycleError> {
        self.0.upload().map_err(|e| dev_err(&e))
    }

    /// md-x-int-own-home2: FIND-001, the server opens the find session and tells the driver's phone. The household's one car is
    /// named by the household id (R1 has one car per household).
    fn open_find(&mut self, _session: md_types::ids::EventId) -> Result<(), CycleError> {
        let household = self.0.household().ok_or_else(|| CycleError::Device("this device is not enrolled".to_owned()))?;
        let id = format!("{:032x}", household.as_u128());
        self.0.post_json(&format!("/v1/households/{id}/cars/{id}/find"), &serde_json::json!({})).map(drop).map_err(|e| dev_err(&e))
    }
}

pub struct OwnerSim<T: NetTransport, K: SecureKeyStore + Clone> {
    device: Device<T, K>,
    keys: K,
    passkey: SigningKey,
    replica: Replica,
}

fn random_bytes() -> p256::FieldBytes {
    p256::SecretKey::generate().to_bytes()
}

fn recovery_codes() -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    while codes.len() < RECOVERY_CODES {
        let bytes = random_bytes();
        for chunk in bytes.chunks_exact(RECOVERY_CODE_CHARS.min(16)) {
            let code: String = chunk.iter().filter_map(|b| CODE_ALPHABET.get(usize::from(b & 31)).copied()).map(char::from).collect();
            if code.len() == chunk.len() && !codes.contains(&code) && codes.len() < RECOVERY_CODES {
                codes.push(code);
            }
        }
    }
    codes
}

impl<T: NetTransport, K: SecureKeyStore + Clone> OwnerSim<T, K> {
    /// Opens (or starts) the owner's device folder. A folder that holds a driver's device is refused.
    pub fn open(folder: impl Into<std::path::PathBuf>, transport: T, keys: K) -> Result<Self, SimError> {
        let device = Device::open(folder, transport, keys.clone()).map_err(SimError::client)?;
        if device.role().is_some_and(|r| r != Role::Owner) {
            return Err(SimError::Refused("this folder belongs to a driver's device".to_owned()));
        }
        let passkey = SigningKey::from_slice(random_bytes().as_slice()).map_err(|_| SimError::Refused("no passkey could be made".to_owned()))?;
        let mut sim = Self { device, keys, passkey, replica: Replica::default() };
        if sim.device.household().is_some() {
            sim.rebuild()?;
        }
        Ok(sim)
    }

    pub fn device(&self) -> &Device<T, K> {
        &self.device
    }

    pub fn device_mut(&mut self) -> &mut Device<T, K> {
        &mut self.device
    }

    pub fn replica(&self) -> &Replica {
        &self.replica
    }

    pub fn household(&self) -> Option<HouseholdId> {
        self.device.household()
    }

    pub fn device_id(&self) -> Result<DeviceId, SimError> {
        self.device.device_id().map_err(SimError::client)
    }

    /// The owner's replica from everything `records.db` holds (its own chain and every pulled one).
    fn build_replica(&self, at_ms: i64) -> Result<Replica, SimError> {
        let owner = self.device_id()?;
        let household = self.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
        let mut records = Vec::new();
        for d in self.device.known_devices().map_err(SimError::client)? {
            records.extend(self.device.records_of(d).map_err(SimError::client)?);
        }
        Replica::from_records(owner, household, &records, Timestamp::from_unix_millis(at_ms)).map_err(|e| SimError::Refused(format!("the replica: {e}")))
    }

    /// Rebuilds the read model from the folder.
    pub fn rebuild(&mut self) -> Result<(), SimError> {
        self.replica = self.build_replica(now_ms())?;
        Ok(())
    }

    /// Owner sign-up: the nonce first, the passkey signs it (raw `r || s`), then the credential with eight recovery codes.
    /// Returns the household id (32 hex digits).
    pub fn sign_up(&mut self) -> Result<String, SimError> {
        let nonce = self.device.begin_owner_enrolment().map_err(SimError::client)?;
        let signature: Signature = self.passkey.sign(&nonce);
        let credential_id = random_bytes();
        let credential = json!({
            "credential_id": STANDARD.encode(credential_id.as_slice().get(..16).unwrap_or_default()),
            "public_key": STANDARD.encode(self.passkey.verifying_key().to_sec1_point(false).as_bytes()),
            "recovery_codes": recovery_codes(),
            "nonce": STANDARD.encode(&nonce),
            "assertion": STANDARD.encode(signature.to_bytes()),
        });
        let bytes = serde_json::to_vec(&credential).map_err(|e| SimError::Refused(format!("the credential: {e}")))?;
        self.device.enrol_owner(&bytes).map_err(SimError::client)?;
        self.rebuild()?;
        self.household().map(|h| hex_of(h.as_u128())).ok_or_else(|| SimError::Refused("the server did not enrol this device".to_owned()))
    }

    /// A new driver invite code (`mdinv1.<household>.<code>`).
    pub fn invite(&mut self) -> Result<String, SimError> {
        self.device.invite().map_err(SimError::client)
    }

    fn register_key(&self) -> Result<VerifyingKey, SimError> {
        let public = self.keys.public_key().map_err(|e| SimError::Client(ClientError::Key(e)))?;
        VerifyingKey::from_sec1_bytes(&public).map_err(|_| SimError::Refused("the key store's public key is not a P-256 point".to_owned()))
    }

    /// One round with the server: upload the own records, pull the others', rebuild the replica, write and upload the flags the
    /// owner's rule found, rebuild again when it did.
    pub fn sync(&mut self) -> Result<SyncReport, SimError> {
        if self.household().is_none() {
            return Err(SimError::Refused("this device is not signed up".to_owned()));
        }
        let mut uploaded = self.device.upload().map_err(SimError::client)?;
        let pulled = self.device.pull().map_err(SimError::client)?;
        let at = now_ms();
        let replica = self.build_replica(at)?;
        let key = self.register_key()?;
        let outcome = cycle::after_sync(
            &mut Link(&mut self.device),
            &self.keys,
            &|log: &mut HouseholdStore<MemLog>, id| {
                log.register_device(id, key);
                Ok(())
            },
            &replica,
            at,
        );
        match outcome {
            Ok(report) if report.written > 0 => {
                uploaded += report.uploaded;
                self.rebuild()?;
                Ok(SyncReport { uploaded, pulled, raised: report.written })
            }
            Ok(_) => {
                self.replica = replica;
                Ok(SyncReport { uploaded, pulled, raised: 0 })
            }
            Err(e) => {
                self.replica = replica;
                Err(SimError::cycle(e))
            }
        }
    }

    /// K1: the view `view` as JSON; `None` for an id outside the 34, and while the replica is not built (nothing synced yet).
    pub fn query(&self, view: &str, params: &Value) -> Option<Value> {
        if !self.replica.built {
            return None;
        }
        md_owner::query(view, params, &self.replica)
    }

    /// Runs `writes` through the owner cycle (signed with the owner's key, uploaded), then rebuilds the replica.
    pub fn write_all(&mut self, writes: Vec<Value>) -> Result<(), SimError> {
        let ctx = CommandCtx { now_ms: now_ms(), writes };
        self.apply_ctx(&ctx)
    }

    fn apply_ctx(&mut self, ctx: &CommandCtx) -> Result<(), SimError> {
        let key = self.register_key()?;
        let outcome = cycle::after_handle(
            &mut Link(&mut self.device),
            &self.keys,
            &|log: &mut HouseholdStore<MemLog>, id| {
                log.register_device(id, key);
                Ok(())
            },
            &self.replica,
            ctx,
        );
        self.rebuild()?;
        outcome.map(drop).map_err(SimError::cycle)
    }

    /// K2: one command as the pages send it. The answer is `{"ok","error"?,"effects","id"?}`; a refused write is `write_failed`.
    pub fn handle(&mut self, command: &Value) -> Result<Value, SimError> {
        let name = md_owner::command_name(command).ok_or_else(|| SimError::Usage("the command has no name".to_owned()))?.to_owned();
        if !self.replica.built {
            return Ok(CmdResult::refused("not_built").to_json());
        }
        let mut ctx = CommandCtx { now_ms: now_ms(), writes: Vec::new() };
        let answer = md_owner::handle(&name, command, &self.replica, &mut ctx).unwrap_or_else(CmdResult::not_built);
        if !answer.ok || ctx.writes.is_empty() {
            return Ok(answer.to_json());
        }
        match self.apply_ctx(&ctx) {
            Ok(()) => Ok(answer.to_json()),
            Err(SimError::Cycle(e)) => Ok(json!({ "ok": false, "error": "write_failed", "detail": e.to_string(), "effects": [] })),
            Err(e) => Err(e),
        }
    }

    /// Posts the driver's wages to the pay book: the household's wages expense debited, the driver's wages payable credited by
    /// `minor` (paisa). Wages come before a deduction can be confirmed (the book refuses to take wages payable below zero).
    pub fn post_wages(&mut self, driver: DeviceId, id: u128, minor: i64, note: &str) -> Result<(), SimError> {
        self.write_all(vec![json!({
            "write": "pay_transaction",
            "id": hex_of(id),
            "driver": hex_of(driver.as_u128()),
            "occurred_unix_ms": now_ms(),
            "entries": [ { "account": 0, "side": 0, "minor": minor }, { "account": 7, "side": 1, "minor": minor } ],
            "note": note,
        })])
    }

    /// Publishes the next version of a checklist template made of `steps` (`(step kind code, label)`: 0 check, 1 choice, 2 number,
    /// 3 place, 4 time, 5 photo) and uploads it. `id` names the template; the same id again makes its next version.
    pub fn publish_template(&mut self, id: u128, title: &str, steps: &[(u8, String)]) -> Result<(), SimError> {
        let me = self.device_id()?;
        let household = self.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
        let key = self.register_key()?;
        let mut log = HouseholdStore::new(MemLog::default(), household);
        for bytes in self.device.records_of(me).map_err(SimError::client)? {
            let env = md_records::envelope::Envelope::decode(&bytes).map_err(|e| SimError::Refused(format!("an own record does not decode: {e}")))?;
            md_records::ports::Store::append(log.store(), env.id, &bytes).map_err(|e| SimError::Refused(format!("own chain: {e}")))?;
        }
        log.register_device(me, key);
        let actor = Actor { role: DeviceRole::Owner, device: me, household, author: AuthorId(me.as_u128()), key: KeyId(1), rule_version: 1 };
        let at_ms = now_ms();
        let times = TimeFields { elapsed_realtime_ms: u64::try_from(at_ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(at_ms), gnss: None, last_anchor: None };
        let empty;
        let book = match &self.replica.workflow {
            Some(book) => book,
            None => {
                let at = Time::new(8, 0, 0, 0).map_err(|e| SimError::Refused(format!("the checklist hour: {e}")))?;
                empty = WorkflowBook::new(WorkflowConfig { zone: "Asia/Karachi".to_owned(), at, horizon_days: 3 });
                &empty
            }
        };
        let bytes = xw::build_template_from_parts(&actor, &log, &self.keys, times, book, md_types::ids::EventId::from_u128(id), title, steps, Timestamp::from_unix_millis(at_ms))
            .map_err(|e| SimError::Refused(format!("the template: {e}")))?;
        self.device.append_record(&bytes).map_err(SimError::client)?;
        self.device.upload().map_err(SimError::client)?;
        self.rebuild()
    }

    /// Reads a media object the household stored.
    pub fn media_get(&mut self, content_id: &str) -> Result<(String, Vec<u8>), SimError> {
        media_get(&mut self.device, content_id)
    }

    pub fn media_put(&mut self, kind: &str, bytes: &[u8]) -> Result<String, SimError> {
        media_put(&mut self.device, kind, bytes)
    }
}
