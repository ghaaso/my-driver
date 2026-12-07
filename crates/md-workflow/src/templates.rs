//! Owner unit: md-workflow-checklists
//! Checklist templates (WF-16..WF-19): ordered typed steps, immutable published versions, pause-point or schedule binding, starters.

use std::collections::BTreeMap;

use crate::schedules::Schedule;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TemplateId(u128);

impl TemplateId {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }
}

/// Version numbers start at 1; every publish makes the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TemplateVersion(u32);

impl TemplateVersion {
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// What one step asks for (WF-16). No free-text step exists: the driver never explains (WF-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepKind {
    Check,
    Choice { options: Vec<String> },
    Number { unit: String, min: i64, max: i64 },
    Photo { min_count: u8, camera_only: bool },
    Place { accuracy_m: u32 },
    Time,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub label: String,
    pub kind: StepKind,
    pub required: bool,
    /// A missing answer raises a flag when the instance finishes.
    pub flag_if_missing: bool,
}

impl Step {
    pub fn new(label: &str, kind: StepKind, required: bool) -> Self {
        Self { label: label.to_owned(), kind, required, flag_if_missing: required }
    }
}

/// The moment a template runs (WF-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PausePoint {
    DutyStart,
    BeforeTrip,
    OnArrival,
    ParkAndLock,
    DutyEnd,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    PausePoint(PausePoint),
    Schedule(Schedule),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("a template needs a name and at least one step")]
    Empty,
    #[error("step {0} is malformed (choice needs 2 options, number min <= max, photo min_count >= 1)")]
    BadStep(usize),
    #[error("published versions are immutable: publish a new version instead")]
    VersionImmutable,
    #[error("no such template version")]
    NotFound,
    #[error("template id already exists")]
    Duplicate,
}

/// An unpublished draft; the only editable form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateDraft {
    pub name: String,
    pub steps: Vec<Step>,
    pub binding: Binding,
}

/// A published version. It has no `&mut` API and private fields, so it cannot change (WF-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTemplate {
    id: TemplateId,
    version: TemplateVersion,
    name: String,
    steps: Vec<Step>,
    binding: Binding,
}

impl PublishedTemplate {
    pub fn id(&self) -> TemplateId {
        self.id
    }
    pub fn version(&self) -> TemplateVersion {
        self.version
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }
    pub fn binding(&self) -> &Binding {
        &self.binding
    }
    /// A draft that starts from this version, to be published as the next one.
    pub fn to_draft(&self) -> TemplateDraft {
        TemplateDraft { name: self.name.clone(), steps: self.steps.clone(), binding: self.binding.clone() }
    }
}

impl TemplateDraft {
    fn validate(&self) -> Result<(), TemplateError> {
        if self.name.trim().is_empty() || self.steps.is_empty() {
            return Err(TemplateError::Empty);
        }
        for (i, step) in self.steps.iter().enumerate() {
            let ok = match &step.kind {
                StepKind::Choice { options } => options.len() >= 2,
                StepKind::Number { min, max, .. } => min <= max,
                StepKind::Photo { min_count, .. } => *min_count >= 1,
                StepKind::Check | StepKind::Place { .. } | StepKind::Time => true,
            };
            if !ok {
                return Err(TemplateError::BadStep(i));
            }
        }
        Ok(())
    }
}

/// All template versions of one household.
#[derive(Clone, Debug, Default)]
pub struct TemplateCatalog {
    versions: BTreeMap<TemplateId, Vec<PublishedTemplate>>,
}

impl TemplateCatalog {
    /// A new household's catalog holds the six starters under ids 1..=6 (WF-18).
    pub fn new_household() -> Self {
        let mut catalog = Self::default();
        for (n, draft) in (1u128..).zip(starter_templates()) {
            // Starters are valid by construction (checked by a test).
            let _ = catalog.publish(TemplateId::from_u128(n), draft);
        }
        catalog
    }

    /// Publish a draft as the next version of `id` (version 1 for a new id).
    pub fn publish(&mut self, id: TemplateId, draft: TemplateDraft) -> Result<TemplateVersion, TemplateError> {
        draft.validate()?;
        let list = self.versions.entry(id).or_default();
        let version = TemplateVersion(u32::try_from(list.len()).unwrap_or(u32::MAX).saturating_add(1));
        list.push(PublishedTemplate { id, version, name: draft.name, steps: draft.steps, binding: draft.binding });
        Ok(version)
    }

    /// Editing a published version in place is always refused (WF-17).
    pub fn replace_version(&mut self, id: TemplateId, version: TemplateVersion, _edit: TemplateDraft) -> Result<(), TemplateError> {
        match self.get(id, version) {
            Some(_) => Err(TemplateError::VersionImmutable),
            None => Err(TemplateError::NotFound),
        }
    }

    pub fn get(&self, id: TemplateId, version: TemplateVersion) -> Option<&PublishedTemplate> {
        self.versions.get(&id)?.iter().find(|t| t.version == version)
    }

    pub fn latest(&self, id: TemplateId) -> Option<&PublishedTemplate> {
        self.versions.get(&id)?.last()
    }

    pub fn latest_all(&self) -> impl Iterator<Item = &PublishedTemplate> {
        self.versions.values().filter_map(|v| v.last())
    }
}

fn photo(label: &str, min_count: u8) -> Step {
    Step::new(label, StepKind::Photo { min_count, camera_only: true }, true)
}

/// The six starter templates (WF-18). Their length and order are untested guesses (design risk D-G1).
pub fn starter_templates() -> Vec<TemplateDraft> {
    let yes = |l: &str| Step::new(l, StepKind::Check, true);
    let mk = |name: &str, point, steps| TemplateDraft { name: name.to_owned(), steps, binding: Binding::PausePoint(point) };
    vec![
        mk(
            "Morning vehicle check",
            PausePoint::DutyStart,
            vec![yes("Tyres look fine"), yes("Lights work"), yes("Fuel is enough"), photo("Photo of the car", 1)],
        ),
        mk("School run", PausePoint::BeforeTrip, vec![yes("Children seated"), yes("Belts on"), photo("Drop-off photo", 1)]),
        mk("Office drop", PausePoint::OnArrival, vec![yes("Passenger dropped"), Step::new("Time dropped", StepKind::Time, false)]),
        mk("Wait", PausePoint::OnArrival, vec![yes("Waiting started"), Step::new("Where", StepKind::Place { accuracy_m: 100 }, false)]),
        mk("Evening return", PausePoint::DutyEnd, vec![yes("Car cleaned"), yes("Belongings checked"), photo("Photo of the car", 1)]),
        mk(
            "Park and lock",
            PausePoint::ParkAndLock,
            vec![
                Step::new("Odometer", StepKind::Number { unit: "km".to_owned(), min: 0, max: 9_999_999 }, true),
                photo("Odometer photo", 1),
                yes("Car locked"),
            ],
        ),
    ]
}
