//! Owner unit: md-identity-enrol
//! Module `revocation` of md-identity: the revocation records of the household log (PROF-010). Append-only; a revoked key is never restored.

use md_types::ids::DeviceId;
use md_types::time::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevocationReason {
    /// The device was replaced by a new phone the owner approved.
    Replaced { by: DeviceId },
    /// The owner revoked it directly.
    OwnerAction,
}

/// One revocation record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revocation {
    pub device: DeviceId,
    pub revoked_by: DeviceId,
    pub at: Timestamp,
    pub reason: RevocationReason,
}

#[derive(Clone, Debug, Default)]
pub struct RevocationLog(Vec<Revocation>);

impl RevocationLog {
    /// Appends; returns false (and appends nothing) if the device is already revoked.
    pub(crate) fn append(&mut self, r: Revocation) -> bool {
        if self.is_revoked(r.device) {
            return false;
        }
        self.0.push(r);
        true
    }

    pub fn is_revoked(&self, device: DeviceId) -> bool {
        self.0.iter().any(|r| r.device == device)
    }

    pub fn records(&self) -> &[Revocation] {
        &self.0
    }
}
