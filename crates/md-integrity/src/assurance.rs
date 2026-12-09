//! Owner unit: md-integrity
//! Assurance levels (INT-04), flags and the never-block rule (INT-24, INT-15, INT-17).
//! Integrity is evidence, not a gate: nothing here can deny an action, every failed check yields a `Flag`.

use std::collections::HashMap;

use md_types::ids::{DeviceId, RecordId};

/// The assurance level of a device key (D2). Recorded and shown, never enforced.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// The device cannot attest.
    None,
    /// Software-level attestation, or no Google root.
    Software,
    /// Valid chain, but the bootloader is unlocked or the boot state is not Verified.
    Unlocked,
    /// Passes every attestation check.
    Hardware,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grade {
    Hard,
    Soft,
}

/// A scattered client-side signal (INT-15). It can only ever be soft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoftSignal {
    Root,
    Hook,
    Emulator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlagKind {
    /// The attestation did not verify (hard at shift start, D7).
    AttestationFailure,
    /// The attestation verified, but below L-hardware.
    LowerAssurance,
    MockLocation,
    ClockDrift,
    ClockOutsideWindow,
    TimeGap,
    StaleSampler,
    Signal(SoftSignal),
}

/// One flag, with the level current when its records were made (INT-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Flag {
    pub kind: FlagKind,
    pub grade: Grade,
    pub level: Level,
}

impl Flag {
    pub const fn new(kind: FlagKind, grade: Grade, level: Level) -> Self {
        Self { kind, grade, level }
    }

    /// A root, hook or emulator signal: soft, never hard (INT-15).
    pub const fn soft_signal(signal: SoftSignal, level: Level) -> Self {
        Self::new(FlagKind::Signal(signal), Grade::Soft, level)
    }

    /// The mock-location flag: hard on L-hardware, soft below, never a block (INT-33).
    pub const fn mock_location(level: Level) -> Self {
        let grade = match level {
            Level::Hardware => Grade::Hard,
            _ => Grade::Soft,
        };
        Self::new(FlagKind::MockLocation, grade, level)
    }
}

/// The result of an integrity check. It has no "deny" shape: the action always proceeds (INT-24).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub level: Level,
    pub os_patch_level: Option<u32>,
    pub flags: Vec<Flag>,
}

impl Assessment {
    /// Always true: no integrity or geofence check blocks a field action (INT-24).
    pub const fn allows_action(&self) -> bool {
        true
    }
}

/// What the employer sees at enrolment (INT-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnrolmentResult {
    pub device: DeviceId,
    pub level: Level,
    pub os_patch_level: Option<u32>,
}

/// One level per device key.
#[derive(Debug, Default)]
pub struct KeyRegistry {
    keys: HashMap<DeviceId, EnrolmentResult>,
}

impl KeyRegistry {
    /// Stores the assessment's level for the key, replacing any earlier one; returns what the employer is shown.
    pub fn record(&mut self, device: DeviceId, assessment: &Assessment) -> EnrolmentResult {
        let result = EnrolmentResult { device, level: assessment.level, os_patch_level: assessment.os_patch_level };
        self.keys.insert(device, result);
        result
    }

    pub fn level(&self, device: DeviceId) -> Option<Level> {
        self.keys.get(&device).map(|r| r.level)
    }
}

/// Integrity data attached to one record. It lives and dies with the record (INT-17):
/// there is no field for an ID attestation or a `uniqueId`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordIntegrity {
    pub level: Level,
    pub flags: Vec<Flag>,
}

#[derive(Debug, Default)]
pub struct IntegrityStore {
    by_record: HashMap<RecordId, RecordIntegrity>,
}

impl IntegrityStore {
    pub fn attach(&mut self, record: RecordId, data: RecordIntegrity) {
        self.by_record.insert(record, data);
    }

    pub fn get(&self, record: RecordId) -> Option<&RecordIntegrity> {
        self.by_record.get(&record)
    }

    /// Called when the record is deleted: its integrity data goes with it.
    pub fn delete_record(&mut self, record: RecordId) -> bool {
        self.by_record.remove(&record).is_some()
    }

    pub fn len(&self) -> usize {
        self.by_record.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_record.is_empty()
    }
}
