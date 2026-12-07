//! Owner unit: md-face
//! Module `liveness` of md-face: the per-check nonce challenge, the two-part liveness verdict and the device-signal flags (FACE-06, FACE-13).

use md_types::time::Timestamp;

pub const MIN_ACTIONS: usize = 2;
pub const MAX_ACTIONS: usize = 3;
/// The actions must be seen within this time of the challenge being issued.
pub const CHALLENGE_BUDGET_MS: i64 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nonce(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandmarkAction {
    Blink,
    TurnLeft,
    TurnRight,
    OpenMouth,
    Smile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LivenessError {
    #[error("a challenge needs 2 or 3 landmark actions")]
    BadActionCount,
    #[error("the frame is not bound to this check's nonce")]
    WrongNonce,
    #[error("the frame is outside the challenge's time budget")]
    OutOfTime,
}

/// The nonce a frame was captured under and when (FACE-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameTag {
    pub nonce: Nonce,
    pub at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenge {
    nonce: Nonce,
    actions: Vec<LandmarkAction>,
    issued_at: Timestamp,
}

impl Challenge {
    /// The caller draws the nonce and the action order at random; this only validates them.
    pub fn new(nonce: Nonce, actions: Vec<LandmarkAction>, issued_at: Timestamp) -> Result<Self, LivenessError> {
        if !(MIN_ACTIONS..=MAX_ACTIONS).contains(&actions.len()) {
            return Err(LivenessError::BadActionCount);
        }
        Ok(Self { nonce, actions, issued_at })
    }

    pub fn actions(&self) -> &[LandmarkAction] {
        &self.actions
    }

    /// A frame counts only under this nonce and inside the time budget.
    pub fn accepts(&self, tag: FrameTag) -> Result<(), LivenessError> {
        if tag.nonce != self.nonce {
            return Err(LivenessError::WrongNonce);
        }
        let waited = tag.at.unix_millis().saturating_sub(self.issued_at.unix_millis());
        if !(0..=CHALLENGE_BUDGET_MS).contains(&waited) {
            return Err(LivenessError::OutOfTime);
        }
        Ok(())
    }
}

/// Both parts must pass (FACE-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LivenessOutcome {
    pub actions_passed: bool,
    pub passive_passed: bool,
}

impl LivenessOutcome {
    pub fn passes(self) -> bool {
        self.actions_passed && self.passive_passed
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceSignals {
    pub rooted: bool,
    pub emulator: bool,
    pub virtual_camera: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceFlag {
    Rooted,
    Emulator,
    VirtualCamera,
}

/// Heuristics are recorded as flags, never as blocks (FACE-13).
pub fn device_flags(signals: DeviceSignals) -> Vec<DeviceFlag> {
    [
        (signals.rooted, DeviceFlag::Rooted),
        (signals.emulator, DeviceFlag::Emulator),
        (signals.virtual_camera, DeviceFlag::VirtualCamera),
    ]
    .into_iter()
    .filter_map(|(on, flag)| on.then_some(flag))
    .collect()
}
