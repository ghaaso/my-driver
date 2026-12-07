//! Owner unit: md-notify-outbox
//! Module `message` of md-notify: the notices `md-notify` builds (ARCH F7) and their rendering to a local `Notification`.
//! A `Notice` has no reply or free-text field by construction (RL-07).

use md_types::time::Timestamp;

use crate::ports::Notification;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MessageError {
    #[error("the explanation is missing in {0}")]
    MissingExplanation(&'static str),
}

/// Whether the driver is on duty (duty starts and stops only by the driver's tap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    On,
    Off,
}

/// The full evidence bundle of a confirmed deduction, with the generated plain explanation in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
    evidence: String,
    explanation_en: String,
    explanation_ur: String,
}

impl Bundle {
    /// Both explanations must be present: the driver gets English and Urdu (RL-06).
    pub fn new(evidence: &str, explanation_en: &str, explanation_ur: &str) -> Result<Self, MessageError> {
        if explanation_en.trim().is_empty() {
            return Err(MessageError::MissingExplanation("English"));
        }
        if explanation_ur.trim().is_empty() {
            return Err(MessageError::MissingExplanation("Urdu"));
        }
        Ok(Self {
            evidence: evidence.to_owned(),
            explanation_en: explanation_en.to_owned(),
            explanation_ur: explanation_ur.to_owned(),
        })
    }

    pub fn evidence(&self) -> &str {
        &self.evidence
    }

    pub fn explanation_en(&self) -> &str {
        &self.explanation_en
    }

    pub fn explanation_ur(&self) -> &str {
        &self.explanation_ur
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// MOV-041: reminds the driver to start duty at shift start.
    ShiftStart,
    /// MOV-041: an arrival prompt; only built on duty.
    ArrivalPrompt,
    /// FUEL-014: the driver is told of a confirmed deduction with the full bundle.
    DeductionConfirmed(Bundle),
    /// WATCH-006: an urgent item for an owner; `raised_at` is when its record reached the relay.
    Urgent { raised_at: Timestamp },
}

impl Notice {
    pub fn shift_start() -> Self {
        Notice::ShiftStart
    }

    /// `None` with duty off: arrival prompts fire only on duty.
    pub fn arrival_prompt(duty: Duty) -> Option<Self> {
        (duty == Duty::On).then_some(Notice::ArrivalPrompt)
    }

    pub fn deduction_confirmed(bundle: Bundle) -> Self {
        Notice::DeductionConfirmed(bundle)
    }

    pub fn urgent(raised_at: Timestamp) -> Self {
        Notice::Urgent { raised_at }
    }

    pub fn render(&self) -> Notification {
        let (title, body) = match self {
            Notice::ShiftStart => ("Shift start", "Time to start duty.".to_owned()),
            Notice::ArrivalPrompt => ("Arrived", "You have arrived.".to_owned()),
            Notice::DeductionConfirmed(b) => {
                ("Deduction confirmed", format!("{}\n{}\n{}", b.evidence, b.explanation_en, b.explanation_ur))
            }
            Notice::Urgent { .. } => ("Urgent", "An urgent item needs your attention.".to_owned()),
        };
        Notification { title: title.to_owned(), body }
    }
}
