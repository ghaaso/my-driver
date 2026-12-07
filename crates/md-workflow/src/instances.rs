//! Owner unit: md-workflow-checklists
//! Checklist instances (WF-17, WF-19, WF-21, WF-23, WF-25, WF-26): materialised ahead, answers, satisfaction, flag-never-block finish.

use jiff::ToSpan;
use jiff::civil::Date;
use md_types::time::Timestamp;

use crate::schedules::ScheduleError;
use crate::templates::{Binding, PausePoint, PublishedTemplate, Step, StepKind, TemplateId, TemplateVersion};

/// Scheduled instances are made this many days ahead unless configured otherwise (WF-21).
pub const DEFAULT_HORIZON_DAYS: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoSource {
    Camera,
    Gallery,
}

/// A photo is either a pending capture or stored with its hash; there is no third state, so a pending
/// capture cannot satisfy a step (WF-25).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoState {
    Pending,
    Stored { hash: [u8; 32] },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhotoCapture {
    pub source: PhotoSource,
    pub state: PhotoState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Check(bool),
    Choice(usize),
    Number(i64),
    Photos(Vec<PhotoCapture>),
    Place { accuracy_m: u32 },
    Time(Timestamp),
}

/// Does `answer` satisfy `step`? A wrong-kind answer never does.
pub fn is_satisfied(step: &Step, answer: &Answer) -> bool {
    match (&step.kind, answer) {
        (StepKind::Check, Answer::Check(_)) | (StepKind::Time, Answer::Time(_)) => true,
        (StepKind::Choice { options }, Answer::Choice(i)) => *i < options.len(),
        (StepKind::Number { min, max, .. }, Answer::Number(n)) => (*min..=*max).contains(n),
        (StepKind::Place { accuracy_m }, Answer::Place { accuracy_m: got }) => got <= accuracy_m,
        (StepKind::Photo { min_count, camera_only }, Answer::Photos(photos)) => {
            let good = photos
                .iter()
                .filter(|p| matches!(p.state, PhotoState::Stored { .. }) && (!camera_only || p.source == PhotoSource::Camera))
                .count();
            good >= usize::from(*min_count)
        }
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Open,
    Done,
    DoneWithGaps,
}

/// A missed step to flag; the flag is raised, the driver is never blocked (WF-23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GapFlag {
    pub step: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub template: TemplateId,
    /// The template version it was made from (WF-17).
    pub version: TemplateVersion,
    pub pause_point: Option<PausePoint>,
    /// Local date of a scheduled instance.
    pub date: Option<Date>,
    pub window_open: Option<Timestamp>,
    pub created_at: Timestamp,
    pub status: Status,
    pub answers: Vec<Option<Answer>>,
}

impl Instance {
    fn new(t: &PublishedTemplate, created_at: Timestamp) -> Self {
        Self {
            template: t.id(),
            version: t.version(),
            pause_point: None,
            date: None,
            window_open: None,
            created_at,
            status: Status::Open,
            answers: vec![None; t.steps().len()],
        }
    }

    /// The instance a pause point creates when it fires; `None` if the template is not bound to that point.
    pub fn at_pause_point(t: &PublishedTemplate, point: PausePoint, now: Timestamp) -> Option<Self> {
        if *t.binding() != Binding::PausePoint(point) {
            return None;
        }
        Some(Self { pause_point: Some(point), ..Self::new(t, now) })
    }

    /// Finish always succeeds. Required steps without a satisfying answer give `DoneWithGaps` and a flag
    /// for each such step that asks for one (WF-23).
    pub fn finish(&mut self, t: &PublishedTemplate) -> Vec<GapFlag> {
        let gaps: Vec<usize> = t
            .steps()
            .iter()
            .enumerate()
            .filter(|(i, s)| s.required && !self.answers.get(*i).and_then(Option::as_ref).is_some_and(|a| is_satisfied(s, a)))
            .map(|(i, _)| i)
            .collect();
        self.status = if gaps.is_empty() { Status::Done } else { Status::DoneWithGaps };
        gaps.into_iter().filter(|i| t.steps()[*i].flag_if_missing).map(|step| GapFlag { step }).collect()
    }
}

/// Instances for a scheduled template over the next `horizon_days` local days, skipping windows that
/// already opened and instances already in `existing`. `now` comes from the caller's `Clock`.
pub fn materialise(
    t: &PublishedTemplate,
    now: Timestamp,
    horizon_days: u32,
    existing: &[Instance],
) -> Result<Vec<Instance>, ScheduleError> {
    let Binding::Schedule(schedule) = t.binding() else { return Ok(Vec::new()) };
    let today = schedule.local_date(now)?;
    let last = today.checked_add(i64::from(horizon_days.saturating_sub(1)).days()).map_err(|_| ScheduleError::BadLocalTime)?;
    let mut made = Vec::new();
    for date in schedule.occurrences(today, last) {
        let open = schedule.window_open(date)?;
        let dup = existing.iter().any(|i| i.template == t.id() && i.version == t.version() && i.date == Some(date));
        if open >= now && !dup {
            made.push(Instance { date: Some(date), window_open: Some(open), ..Instance::new(t, now) });
        }
    }
    Ok(made)
}
