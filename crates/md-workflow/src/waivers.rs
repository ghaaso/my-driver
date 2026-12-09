//! Owner unit: md-workflow-errands
//! Employer waivers (WF-38): an instance or a step is waived with a reason and then raises no flag.

use md_types::time::Timestamp;

use crate::instances::GapFlag;

/// The caller's id for an instance (instances carry none of their own).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InstanceRef(pub u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Instance(InstanceRef),
    Step(InstanceRef, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiver {
    pub target: Target,
    pub reason: String,
    pub at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WaiverError {
    #[error("a waiver needs a reason")]
    EmptyReason,
}

/// Append-only; only the employer's side calls `waive` (role checks live in md-identity).
#[derive(Clone, Debug, Default)]
pub struct Waivers(Vec<Waiver>);

impl Waivers {
    pub fn waive(&mut self, target: Target, reason: &str, at: Timestamp) -> Result<(), WaiverError> {
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(WaiverError::EmptyReason);
        }
        self.0.push(Waiver { target, reason: reason.to_owned(), at });
        Ok(())
    }

    pub fn is_waived(&self, instance: InstanceRef, step: Option<usize>) -> bool {
        self.0.iter().any(|w| match w.target {
            Target::Instance(i) => i == instance,
            Target::Step(i, s) => i == instance && step == Some(s),
        })
    }

    /// The flags that remain once waived instances and steps are excluded.
    pub fn without_waived(&self, instance: InstanceRef, flags: Vec<GapFlag>) -> Vec<GapFlag> {
        flags.into_iter().filter(|f| !self.is_waived(instance, Some(f.step))).collect()
    }
}
