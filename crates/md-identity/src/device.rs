//! Owner unit: md-identity-enrol
//! Module `device` of md-identity: device enrolment (INT-01, PROF-009), the household key registry, the owner's approval of a new phone (PROF-010) and its chain link (INT-16). Pure handshake records; signing is behind the `SecureKeyStore` port, so every signature here is only verified.

use std::collections::BTreeMap;

use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::{Minutes, Timestamp};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use crate::invite::{Invite, InviteError};
use crate::revocation::{Revocation, RevocationLog, RevocationReason};

pub const MIN_CHALLENGE_LEN: usize = 16;
const MAX_OPEN_CHALLENGES: usize = 1024;
const APPROVAL_VALIDITY: Minutes = Minutes::new(10);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EnrolError {
    #[error("challenge must be at least {MIN_CHALLENGE_LEN} bytes and not constant")]
    WeakChallenge,
    #[error("too many open challenges")]
    TooManyChallenges,
    #[error("challenge unknown or already used")]
    ChallengeNotOpen,
    #[error("public key is not a valid P-256 point")]
    BadPublicKey,
    #[error("signature refused")]
    BadSignature,
    #[error(transparent)]
    Invite(#[from] InviteError),
    #[error("household does not match")]
    WrongHousehold,
    #[error("device already known")]
    DeviceExists,
    #[error("device unknown")]
    UnknownDevice,
    #[error("device not enrolled or approved")]
    NotApproved,
    #[error("device revoked")]
    Revoked,
    #[error("only an active owner device may do this")]
    NotOwner,
    #[error("approval too old or from the future")]
    ApprovalStale,
    #[error("an owner device cannot be revoked here")]
    OwnerProtected,
}

pub(crate) fn verify_sig(key: &VerifyingKey, msg: &[u8], sig: &[u8]) -> Result<(), EnrolError> {
    let sig = Signature::from_slice(sig).map_err(|_| EnrolError::BadSignature)?;
    key.verify(msg, &sig).map_err(|_| EnrolError::BadSignature)
}

fn parse_key(sec1: &[u8]) -> Result<VerifyingKey, EnrolError> {
    VerifyingKey::from_sec1_bytes(sec1).map_err(|_| EnrolError::BadPublicKey)
}

/// Verifier-issued challenges: each is valid for one enrolment only.
#[derive(Clone, Debug, Default)]
pub struct ChallengeBook(Vec<Vec<u8>>);

impl ChallengeBook {
    /// Registers a challenge; `bytes` come from the verifier's random source.
    pub fn issue(&mut self, bytes: &[u8]) -> Result<(), EnrolError> {
        if bytes.len() < MIN_CHALLENGE_LEN || bytes.iter().all(|b| *b == bytes[0]) {
            return Err(EnrolError::WeakChallenge);
        }
        if self.0.len() >= MAX_OPEN_CHALLENGES {
            return Err(EnrolError::TooManyChallenges);
        }
        if self.0.iter().any(|c| c == bytes) {
            return Err(EnrolError::WeakChallenge);
        }
        self.0.push(bytes.to_vec());
        Ok(())
    }

    pub fn is_open(&self, bytes: &[u8]) -> bool {
        self.0.iter().any(|c| c == bytes)
    }

    fn consume(&mut self, bytes: &[u8]) -> Result<(), EnrolError> {
        let i = self.0.iter().position(|c| c == bytes).ok_or(EnrolError::ChallengeNotOpen)?;
        self.0.swap_remove(i);
        Ok(())
    }
}

/// The bytes a new device signs to prove it holds the key it enrols.
pub fn enrol_message(household: HouseholdId, device: DeviceId, challenge: &[u8]) -> Vec<u8> {
    let mut m = b"md-enrol-v1".to_vec();
    m.extend_from_slice(&household.as_u128().to_be_bytes());
    m.extend_from_slice(&device.as_u128().to_be_bytes());
    m.extend_from_slice(challenge);
    m
}

/// An enrolled driver phone waiting for the owner's approval (the join request, PROF-001, opens from it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinRequest {
    pub household: HouseholdId,
    pub device: DeviceId,
    pub public_key: Vec<u8>,
}

/// What a new phone presents: its id, its key and its proof of holding that key over the challenge.
#[derive(Clone, Copy, Debug)]
pub struct EnrolClaim<'a> {
    pub device: DeviceId,
    pub public_key_sec1: &'a [u8],
    pub challenge: &'a [u8],
    pub proof: &'a [u8],
}

/// Enrols a driver phone with an invite code or the code read from a QR. Nothing is spent unless the key proof verifies; the
/// invite and challenge are spent together only when both pass.
pub fn join_with_invite(
    invite: &mut Invite,
    presented_code: &str,
    now: Timestamp,
    challenges: &mut ChallengeBook,
    claim: EnrolClaim<'_>,
) -> Result<JoinRequest, EnrolError> {
    if !challenges.is_open(claim.challenge) {
        return Err(EnrolError::ChallengeNotOpen);
    }
    let key = parse_key(claim.public_key_sec1)?;
    verify_sig(&key, &enrol_message(invite.household(), claim.device, claim.challenge), claim.proof)?;
    let household = invite.redeem(presented_code, now)?;
    challenges.consume(claim.challenge)?;
    Ok(JoinRequest { household, device: claim.device, public_key: claim.public_key_sec1.to_vec() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceRole {
    Owner,
    Driver,
}

#[derive(Clone, Debug)]
enum State {
    Pending,
    Active,
}

#[derive(Clone, Debug)]
struct Entry {
    key: VerifyingKey,
    role: DeviceRole,
    state: State,
}

/// The owner's approval of a device, signed by an owner device. `replaces` carries the old device and the last witnessed head of its chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub household: HouseholdId,
    pub owner_device: DeviceId,
    pub new_device: DeviceId,
    pub new_public_key: Vec<u8>,
    pub replaces: Option<(DeviceId, [u8; 32])>,
    pub approved_at: Timestamp,
}

impl Approval {
    /// Canonical bytes the owner's device signs.
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut m = b"md-approve-v1".to_vec();
        m.extend_from_slice(&self.household.as_u128().to_be_bytes());
        m.extend_from_slice(&self.owner_device.as_u128().to_be_bytes());
        m.extend_from_slice(&self.new_device.as_u128().to_be_bytes());
        m.extend_from_slice(&(self.new_public_key.len() as u32).to_be_bytes());
        m.extend_from_slice(&self.new_public_key);
        match self.replaces {
            Some((old, head)) => {
                m.push(1);
                m.extend_from_slice(&old.as_u128().to_be_bytes());
                m.extend_from_slice(&head);
            }
            None => m.push(0),
        }
        m.extend_from_slice(&self.approved_at.unix_millis().to_be_bytes());
        m
    }
}

/// The owner's order to revoke a device.
pub fn revoke_signing_bytes(household: HouseholdId, owner_device: DeviceId, target: DeviceId, at: Timestamp) -> Vec<u8> {
    let mut m = b"md-revoke-v1".to_vec();
    m.extend_from_slice(&household.as_u128().to_be_bytes());
    m.extend_from_slice(&owner_device.as_u128().to_be_bytes());
    m.extend_from_slice(&target.as_u128().to_be_bytes());
    m.extend_from_slice(&at.unix_millis().to_be_bytes());
    m
}

/// A new chain starts for the new device, linked to the old chain's last witnessed head (INT-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewDeviceChain {
    pub old_device: DeviceId,
    pub new_device: DeviceId,
    pub old_head: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    DeviceApproved,
    DeviceRevoked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub to: DeviceId,
    pub kind: NoticeKind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalOutcome {
    pub new_device_chain: Option<NewDeviceChain>,
    pub revocation: Option<Revocation>,
    pub notices: Vec<Notice>,
}

/// The household's device keys: who may sign records, and who is revoked.
#[derive(Clone, Debug)]
pub struct HouseholdKeys {
    household: HouseholdId,
    entries: BTreeMap<DeviceId, Entry>,
    revocations: RevocationLog,
}

impl HouseholdKeys {
    /// Starts a household with its first owner device (enrolled like any device: INT-01).
    pub fn found(household: HouseholdId, owner_device: DeviceId, owner_key_sec1: &[u8]) -> Result<Self, EnrolError> {
        let key = parse_key(owner_key_sec1)?;
        let mut entries = BTreeMap::new();
        entries.insert(owner_device, Entry { key, role: DeviceRole::Owner, state: State::Active });
        Ok(Self { household, entries, revocations: RevocationLog::default() })
    }

    pub fn revocations(&self) -> &RevocationLog {
        &self.revocations
    }

    /// Records the join request: the key is known but its records stay refused until the owner approves.
    pub fn open_join(&mut self, req: &JoinRequest) -> Result<(), EnrolError> {
        if req.household != self.household {
            return Err(EnrolError::WrongHousehold);
        }
        if self.entries.contains_key(&req.device) {
            return Err(EnrolError::DeviceExists);
        }
        let key = parse_key(&req.public_key)?;
        self.entries.insert(req.device, Entry { key, role: DeviceRole::Driver, state: State::Pending });
        Ok(())
    }

    fn owner_key(&self, owner_device: DeviceId) -> Result<&VerifyingKey, EnrolError> {
        match self.entries.get(&owner_device) {
            Some(Entry { key, role: DeviceRole::Owner, state: State::Active }) if !self.revocations.is_revoked(owner_device) => Ok(key),
            _ => Err(EnrolError::NotOwner),
        }
    }

    /// Applies the owner's in-person approval: verifies the owner's signature, adds the new key, revokes the replaced key
    /// and reports the chain link and the notices. Nothing changes unless every check passes.
    pub fn approve_new_device(&mut self, approval: &Approval, signature: &[u8], now: Timestamp) -> Result<ApprovalOutcome, EnrolError> {
        if approval.household != self.household {
            return Err(EnrolError::WrongHousehold);
        }
        verify_sig(self.owner_key(approval.owner_device)?, &approval.signing_bytes(), signature)?;
        let fresh_until = approval.approved_at.checked_add(APPROVAL_VALIDITY).map_err(|_| EnrolError::ApprovalStale)?;
        if approval.approved_at > now || now > fresh_until {
            return Err(EnrolError::ApprovalStale);
        }
        let new_key = parse_key(&approval.new_public_key)?;
        match self.entries.get(&approval.new_device) {
            None => {}
            Some(Entry { key, state: State::Pending, .. }) if *key == new_key => {}
            Some(_) => return Err(EnrolError::DeviceExists),
        }
        if let Some((old, _)) = approval.replaces {
            match self.entries.get(&old) {
                None => return Err(EnrolError::UnknownDevice),
                Some(e) if e.role == DeviceRole::Owner => return Err(EnrolError::OwnerProtected),
                Some(_) if self.revocations.is_revoked(old) => return Err(EnrolError::Revoked),
                Some(_) => {}
            }
        }
        self.entries.insert(approval.new_device, Entry { key: new_key, role: DeviceRole::Driver, state: State::Active });
        let mut out = ApprovalOutcome::default();
        out.notices.push(Notice { to: approval.new_device, kind: NoticeKind::DeviceApproved });
        if let Some((old, head)) = approval.replaces {
            let rev = Revocation { device: old, revoked_by: approval.owner_device, at: now, reason: RevocationReason::Replaced { by: approval.new_device } };
            self.revocations.append(rev);
            out.revocation = Some(rev);
            out.new_device_chain = Some(NewDeviceChain { old_device: old, new_device: approval.new_device, old_head: head });
            out.notices.push(Notice { to: old, kind: NoticeKind::DeviceRevoked });
        } else {
            out.notices.push(Notice { to: approval.owner_device, kind: NoticeKind::DeviceApproved });
        }
        Ok(out)
    }

    /// Revokes a non-owner device on the owner's signed order.
    pub fn revoke(&mut self, owner_device: DeviceId, target: DeviceId, now: Timestamp, signature: &[u8]) -> Result<Revocation, EnrolError> {
        let msg = revoke_signing_bytes(self.household, owner_device, target, now);
        verify_sig(self.owner_key(owner_device)?, &msg, signature)?;
        match self.entries.get(&target) {
            None => return Err(EnrolError::UnknownDevice),
            Some(e) if e.role == DeviceRole::Owner => return Err(EnrolError::OwnerProtected),
            Some(_) => {}
        }
        let rev = Revocation { device: target, revoked_by: owner_device, at: now, reason: RevocationReason::OwnerAction };
        if !self.revocations.append(rev) {
            return Err(EnrolError::Revoked);
        }
        Ok(rev)
    }

    /// Verifies a record's signature for the household: refused for an unknown, pending or revoked device, or a bad signature.
    pub fn verify_record(&self, device: DeviceId, message: &[u8], signature: &[u8]) -> Result<(), EnrolError> {
        let entry = self.entries.get(&device).ok_or(EnrolError::UnknownDevice)?;
        if self.revocations.is_revoked(device) {
            return Err(EnrolError::Revoked);
        }
        match entry.state {
            State::Pending => Err(EnrolError::NotApproved),
            State::Active => verify_sig(&entry.key, message, signature),
        }
    }
}
