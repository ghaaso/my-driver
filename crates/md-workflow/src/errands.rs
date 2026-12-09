//! Owner unit: md-workflow-errands
//! Errands (WF-28, WF-29): requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled.
//! Wait and abandon take a reason from a fixed list; no field here holds free text or voice (WF-29).

use md_types::time::Timestamp;

use crate::transitions::{TransitionError, errand_allowed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ErrandId(u128);

impl ErrandId {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrandState {
    Requested,
    Accepted,
    EnRoute,
    AtPlace,
    Waiting,
    Done,
    Abandoned,
    Cancelled,
}

impl ErrandState {
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Abandoned | Self::Cancelled)
    }

    const fn needs_reason(self) -> bool {
        matches!(self, Self::Waiting | Self::Abandoned)
    }
}

/// The fixed list of reasons for waiting or abandoning; the driver picks one, never types one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    PersonNotReady,
    QueueOrCrowd,
    PlaceClosed,
    RoadOrTraffic,
    VehicleProblem,
    ItemUnavailable,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ErrandError {
    #[error("moving to {0:?} needs a reason from the list")]
    ReasonRequired(ErrandState),
    #[error("moving to {0:?} takes no reason")]
    ReasonNotAllowed(ErrandState),
    #[error(transparent)]
    Transition(#[from] TransitionError<ErrandState>),
}

/// Every field is an id, a state, a list reason or a time: there is nowhere to put an explanation (WF-29).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Errand {
    pub id: ErrandId,
    pub state: ErrandState,
    /// The reason of the latest wait or abandon.
    pub reason: Option<Reason>,
    pub updated_at: Timestamp,
}

impl Errand {
    pub const fn request(id: ErrandId, now: Timestamp) -> Self {
        Self { id, state: ErrandState::Requested, reason: None, updated_at: now }
    }

    /// Move to `to`; a forbidden move or a missing/extra reason leaves the errand unchanged.
    pub fn advance(&mut self, to: ErrandState, reason: Option<Reason>, now: Timestamp) -> Result<(), ErrandError> {
        errand_allowed(self.state, to)?;
        match (to.needs_reason(), reason) {
            (true, None) => return Err(ErrandError::ReasonRequired(to)),
            (false, Some(_)) => return Err(ErrandError::ReasonNotAllowed(to)),
            _ => {}
        }
        self.state = to;
        self.reason = reason;
        self.updated_at = now;
        Ok(())
    }
}
