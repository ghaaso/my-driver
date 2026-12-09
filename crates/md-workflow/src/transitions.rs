//! Owner unit: md-workflow-errands
//! Transition tables (WF-22) for errands and checklist instances, and the merge-time replay check.

use crate::errands::ErrandState::{self, AtPlace, Abandoned, Accepted, Cancelled, Done, EnRoute, Requested, Waiting};
use crate::instances::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("transition {from:?} -> {to:?} is forbidden")]
pub struct TransitionError<S: std::fmt::Debug> {
    pub from: S,
    pub to: S,
}

const ERRAND_TABLE: &[(ErrandState, ErrandState)] = &[
    (Requested, Accepted),
    (Requested, Cancelled),
    (Accepted, EnRoute),
    (Accepted, Cancelled),
    (Accepted, Abandoned),
    (EnRoute, AtPlace),
    (EnRoute, Cancelled),
    (EnRoute, Abandoned),
    (AtPlace, Waiting),
    (AtPlace, Done),
    (AtPlace, Abandoned),
    (Waiting, AtPlace),
    (Waiting, Done),
    (Waiting, Abandoned),
];

/// Refuse any move not in the table; used on the device and again on merge.
pub fn errand_allowed(from: ErrandState, to: ErrandState) -> Result<(), TransitionError<ErrandState>> {
    if ERRAND_TABLE.contains(&(from, to)) { Ok(()) } else { Err(TransitionError { from, to }) }
}

/// An instance starts open and finishes once, as done or done with gaps.
pub fn instance_allowed(from: Status, to: Status) -> Result<(), TransitionError<Status>> {
    match (from, to) {
        (Status::Open, Status::Done | Status::DoneWithGaps) => Ok(()),
        _ => Err(TransitionError { from, to }),
    }
}

/// Merge check: replay an errand's state history (first entry is the start); the first forbidden step is refused.
pub fn replay_errand(history: &[ErrandState]) -> Result<(), TransitionError<ErrandState>> {
    history.windows(2).try_for_each(|w| errand_allowed(w[0], w[1]))
}
