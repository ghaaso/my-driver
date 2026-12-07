//! R1 tests of md-workflow-errands: errands, transitions, waivers, pending review.

use std::error::Error;

use md_types::time::Timestamp;
use md_workflow::errands::{Errand, ErrandError, ErrandId, ErrandState as S, Reason};
use md_workflow::instances::{GapFlag, Status};
use md_workflow::review::{ItemKind, ItemState, ReviewBook, ReviewError, ReviewEvent};
use md_workflow::transitions::{errand_allowed, instance_allowed, replay_errand};
use md_workflow::waivers::{InstanceRef, Target, WaiverError, Waivers};

type R = Result<(), Box<dyn Error>>;

const T: Timestamp = Timestamp::from_unix_millis(1_000);

fn errand() -> Errand {
    Errand::request(ErrandId::from_u128(1), T)
}

/// Instance and errand transitions follow a transition table; a forbidden transition is refused on the device and on merge.
#[test]
fn wf_22() {
    assert!(errand_allowed(S::Requested, S::Accepted).is_ok());
    assert!(errand_allowed(S::Requested, S::Done).is_err());
    assert!(errand_allowed(S::Done, S::AtPlace).is_err());
    assert!(instance_allowed(Status::Open, Status::DoneWithGaps).is_ok());
    assert!(instance_allowed(Status::Done, Status::Open).is_err());
    // On the device the errand stays unchanged.
    let mut e = errand();
    assert!(e.advance(S::Done, None, T).is_err());
    assert_eq!(e.state, S::Requested);
    // On merge a replayed history with a forbidden step is refused.
    assert!(replay_errand(&[S::Requested, S::Accepted, S::EnRoute, S::AtPlace, S::Done]).is_ok());
    let err = replay_errand(&[S::Requested, S::Accepted, S::Done]).err();
    assert_eq!(err.map(|e| (e.from, e.to)), Some((S::Accepted, S::Done)));
}

/// Errands follow requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled, and wait and abandon take a reason from a fixed list.
#[test]
fn wf_28() -> R {
    let mut e = errand();
    e.advance(S::Accepted, None, T)?;
    e.advance(S::EnRoute, None, T)?;
    e.advance(S::AtPlace, None, T)?;
    assert_eq!(e.advance(S::Waiting, None, T), Err(ErrandError::ReasonRequired(S::Waiting)));
    assert_eq!(e.state, S::AtPlace);
    e.advance(S::Waiting, Some(Reason::QueueOrCrowd), T)?;
    assert_eq!(e.reason, Some(Reason::QueueOrCrowd));
    assert_eq!(e.advance(S::Abandoned, None, T), Err(ErrandError::ReasonRequired(S::Abandoned)));
    assert_eq!(e.advance(S::Done, Some(Reason::Other), T), Err(ErrandError::ReasonNotAllowed(S::Done)));
    e.advance(S::Abandoned, Some(Reason::PlaceClosed), T)?;
    assert!(e.state.is_terminal());
    let mut d = errand();
    for to in [S::Accepted, S::EnRoute, S::AtPlace, S::Done] {
        d.advance(to, None, T)?;
    }
    let mut c = errand();
    c.advance(S::Cancelled, None, T)?;
    Ok(())
}

/// No driver-side field of type free text or voice exists on steps, errands or flags.
#[test]
fn wf_29() {
    // Typed destructuring with no `..`: adding a String or audio field breaks compilation here.
    let Errand { id, state, reason, updated_at } = errand();
    let _: (ErrandId, S, Option<Reason>, Timestamp) = (id, state, reason, updated_at);
    let GapFlag { step } = GapFlag { step: 0 };
    let _: usize = step;
}

/// A waived step with a reason raises no flag.
#[test]
fn wf_38() -> R {
    let inst = InstanceRef(5);
    let flags = vec![GapFlag { step: 0 }, GapFlag { step: 2 }];
    let mut w = Waivers::default();
    assert_eq!(w.waive(Target::Step(inst, 0), "  ", T), Err(WaiverError::EmptyReason));
    assert_eq!(w.without_waived(inst, flags.clone()), flags);
    w.waive(Target::Step(inst, 0), "driver was on leave", T)?;
    assert_eq!(w.without_waived(inst, flags.clone()), vec![GapFlag { step: 2 }]);
    w.waive(Target::Instance(inst), "holiday", T)?;
    assert!(w.without_waived(inst, flags).is_empty());
    assert!(w.without_waived(InstanceRef(6), vec![GapFlag { step: 0 }]).len() == 1);
    Ok(())
}

/// A driver-added item is pending_review until approval; a duplicate is merged by an event and no record is deleted.
#[test]
fn wf_39() -> R {
    let mut b = ReviewBook::default();
    let a = b.add(ItemKind::Place, T);
    let dup = b.add(ItemKind::Place, T);
    assert_eq!(b.get(a).map(|i| i.state), Some(ItemState::PendingReview));
    assert_eq!(b.merge(dup, a), Err(ReviewError::BadTarget));
    b.approve(a)?;
    assert_eq!(b.approve(a), Err(ReviewError::NotPending));
    let other_kind = b.add(ItemKind::FuelStation, T);
    assert_eq!(b.merge(other_kind, a), Err(ReviewError::BadTarget));
    b.merge(dup, a)?;
    assert_eq!(b.get(dup).map(|i| i.state), Some(ItemState::MergedInto(a)));
    assert_eq!(b.len(), 3);
    assert!(b.events().contains(&ReviewEvent::Merged { duplicate: dup, into: a }));
    Ok(())
}
