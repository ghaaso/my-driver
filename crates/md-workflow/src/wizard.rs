//! Owner unit: md-workflow-checklists
//! The forward-only, resumable checklist wizard (WF-24, WF-26).

use crate::instances::{Answer, PhotoSource, is_satisfied};
use crate::templates::{PublishedTemplate, Step, StepKind};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WizardError {
    #[error("the wizard is at step {at}; step {asked} is ahead of it")]
    AheadOfCursor { at: usize, asked: usize },
    #[error("no such step")]
    NoSuchStep,
    #[error("a gallery photo is refused: this step takes camera photos only")]
    GalleryRefused,
    #[error("the saved draft does not fit this template")]
    BadDraft,
}

/// What `answer` did with the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Stored and the wizard moved past the step.
    Advanced,
    /// Stored but the step is not satisfied yet (for example 1 of 2 photos); the wizard stays.
    Stayed,
    /// The step was already passed: the call changed nothing (replay guard).
    Replayed,
}

/// The part of the wizard that survives process death; the caller persists it after every call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub cursor: usize,
    pub answers: Vec<Option<Answer>>,
}

#[derive(Clone, Debug)]
pub struct Wizard {
    steps: Vec<Step>,
    draft: Draft,
}

impl Wizard {
    pub fn new(t: &PublishedTemplate) -> Self {
        let steps = t.steps().to_vec();
        let answers = vec![None; steps.len()];
        Self { steps, draft: Draft { cursor: 0, answers } }
    }

    /// Resume from a saved draft at the same step.
    pub fn resume(t: &PublishedTemplate, draft: Draft) -> Result<Self, WizardError> {
        if draft.answers.len() != t.steps().len() || draft.cursor > draft.answers.len() {
            return Err(WizardError::BadDraft);
        }
        Ok(Self { steps: t.steps().to_vec(), draft })
    }

    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    pub fn cursor(&self) -> usize {
        self.draft.cursor
    }

    /// Answer step `index`. Earlier steps are replay-guarded and never overwritten; later ones are refused.
    pub fn answer(&mut self, index: usize, answer: Answer) -> Result<Outcome, WizardError> {
        let step = self.steps.get(index).ok_or(WizardError::NoSuchStep)?;
        if index < self.draft.cursor {
            return Ok(Outcome::Replayed);
        }
        if index > self.draft.cursor {
            return Err(WizardError::AheadOfCursor { at: self.draft.cursor, asked: index });
        }
        if let (StepKind::Photo { camera_only: true, .. }, Answer::Photos(photos)) = (&step.kind, &answer)
            && photos.iter().any(|p| p.source == PhotoSource::Gallery)
        {
            return Err(WizardError::GalleryRefused);
        }
        let done = is_satisfied(step, &answer);
        self.draft.answers[index] = Some(answer);
        if done {
            self.draft.cursor += 1;
            Ok(Outcome::Advanced)
        } else {
            Ok(Outcome::Stayed)
        }
    }

    /// Leave the current step blank and move on; the gap is flagged at finish.
    pub fn skip(&mut self) -> bool {
        let can = self.draft.cursor < self.steps.len();
        if can {
            self.draft.cursor += 1;
        }
        can
    }
}
