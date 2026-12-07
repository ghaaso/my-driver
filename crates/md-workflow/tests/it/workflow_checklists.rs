//! R1 tests of md-workflow-checklists: templates, schedules, instances, wizard.

use std::error::Error;

use jiff::civil::{Date, Time, Weekday, date, time};
use md_types::time::Timestamp;
use md_workflow::instances::{
    Answer, DEFAULT_HORIZON_DAYS, Instance, PhotoCapture, PhotoSource, PhotoState, Status, is_satisfied, materialise,
};
use md_workflow::schedules::{End, Recurrence, Schedule};
use md_workflow::templates::{
    Binding, PausePoint, Step, StepKind, TemplateCatalog, TemplateDraft, TemplateError, TemplateId, starter_templates,
};
use md_workflow::wizard::{Outcome, Wizard, WizardError};

type R = Result<(), Box<dyn Error>>;

const ZONE: &str = "Asia/Karachi";

fn sched(rule: Recurrence, start: Date, interval: u32, end: End) -> Result<Schedule, Box<dyn Error>> {
    Ok(Schedule::new(start, time(7, 30, 0, 0), ZONE, rule, interval, end)?)
}

fn stored(source: PhotoSource) -> PhotoCapture {
    PhotoCapture { source, state: PhotoState::Stored { hash: [7; 32] } }
}

fn pending() -> PhotoCapture {
    PhotoCapture { source: PhotoSource::Camera, state: PhotoState::Pending }
}

fn photo_step(min: u8, camera_only: bool) -> Step {
    Step::new("photo", StepKind::Photo { min_count: min, camera_only }, true)
}

fn draft_of(steps: Vec<Step>) -> TemplateDraft {
    TemplateDraft { name: "t".to_owned(), steps, binding: Binding::PausePoint(PausePoint::DutyStart) }
}

fn one_template(steps: Vec<Step>) -> Result<md_workflow::templates::PublishedTemplate, Box<dyn Error>> {
    let mut c = TemplateCatalog::default();
    let id = TemplateId::from_u128(99);
    let v = c.publish(id, draft_of(steps))?;
    Ok(c.get(id, v).ok_or("missing")?.clone())
}

/// A template with one step of each type, in order, saves and returns with required flags.
#[test]
fn wf_16() -> R {
    let steps = vec![
        Step::new("check", StepKind::Check, true),
        Step::new("choice", StepKind::Choice { options: vec!["a".into(), "b".into()] }, false),
        Step::new("number", StepKind::Number { unit: "km".into(), min: 0, max: 10 }, true),
        photo_step(1, true),
        Step::new("place", StepKind::Place { accuracy_m: 50 }, false),
        Step::new("time", StepKind::Time, true),
    ];
    let t = one_template(steps.clone())?;
    assert_eq!(t.steps(), steps.as_slice());
    let required: Vec<bool> = t.steps().iter().map(|s| s.required).collect();
    assert_eq!(required, [true, false, true, true, false, true]);
    let mut c = TemplateCatalog::default();
    assert_eq!(c.publish(TemplateId::from_u128(1), draft_of(vec![])), Err(TemplateError::Empty));
    Ok(())
}

/// Editing a published version is refused; an instance shows its template version.
#[test]
fn wf_17() -> R {
    let mut c = TemplateCatalog::default();
    let id = TemplateId::from_u128(5);
    let v1 = c.publish(id, draft_of(vec![Step::new("a", StepKind::Check, true)]))?;
    assert_eq!(c.replace_version(id, v1, draft_of(vec![Step::new("b", StepKind::Check, true)])), Err(TemplateError::VersionImmutable));
    assert_eq!(c.get(id, v1).ok_or("v1")?.steps()[0].label, "a");
    let instance = Instance::at_pause_point(c.get(id, v1).ok_or("v1")?, PausePoint::DutyStart, Timestamp::from_unix_millis(0)).ok_or("bound")?;
    let mut next = c.get(id, v1).ok_or("v1")?.to_draft();
    next.steps.push(Step::new("c", StepKind::Time, false));
    let v2 = c.publish(id, next)?;
    assert_eq!((instance.version, v2.get()), (v1, 2));
    assert_eq!(c.get(id, v1).ok_or("v1")?.steps().len(), 1);
    Ok(())
}

/// The six named starter templates exist on a new household.
#[test]
fn wf_18() {
    let catalog = TemplateCatalog::new_household();
    let names: Vec<&str> = catalog.latest_all().map(|t| t.name()).collect();
    let want = ["Morning vehicle check", "School run", "Office drop", "Wait", "Evening return", "Park and lock"];
    assert_eq!(names.len(), 6);
    for w in want {
        assert!(names.contains(&w), "{w}");
    }
    let park = starter_templates().pop().map(|t| t.steps.iter().any(|s| matches!(s.kind, StepKind::Photo { .. })));
    assert_eq!(park, Some(true));
}

/// A template bound to each of the five pause points or a schedule creates instances at that point.
#[test]
fn wf_19() -> R {
    let points = [PausePoint::DutyStart, PausePoint::BeforeTrip, PausePoint::OnArrival, PausePoint::ParkAndLock, PausePoint::DutyEnd];
    let now = Timestamp::from_unix_millis(1_000);
    for p in points {
        let mut d = draft_of(vec![Step::new("a", StepKind::Check, true)]);
        d.binding = Binding::PausePoint(p);
        let mut c = TemplateCatalog::default();
        let id = TemplateId::from_u128(1);
        let v = c.publish(id, d)?;
        let t = c.get(id, v).ok_or("t")?;
        let i = Instance::at_pause_point(t, p, now).ok_or("instance")?;
        assert_eq!(i.pause_point, Some(p));
        let other = points.iter().find(|q| **q != p).ok_or("other")?;
        assert!(Instance::at_pause_point(t, *other, now).is_none());
    }
    let mut d = draft_of(vec![Step::new("a", StepKind::Check, true)]);
    d.binding = Binding::Schedule(sched(Recurrence::Daily, date(2026, 12, 1), 1, End::Never)?);
    let mut c = TemplateCatalog::default();
    let v = c.publish(TemplateId::from_u128(2), d)?;
    let t = c.get(TemplateId::from_u128(2), v).ok_or("t")?;
    assert!(!materialise(t, Timestamp::from_unix_millis(1_796_000_000_000), 7, &[])?.is_empty());
    Ok(())
}

fn dates(s: &Schedule, from: Date, to: Date) -> Vec<Date> {
    s.occurrences(from, to)
}

/// Each recurrence form expands to the expected dates on fixtures, honouring exception and extra dates.
#[test]
fn wf_20() -> R {
    let (from, to) = (date(2026, 1, 1), date(2026, 12, 31));
    // 2026-12-07 is a Monday.
    let daily = sched(Recurrence::Daily, date(2026, 12, 7), 2, End::Count(3))?;
    assert_eq!(dates(&daily, from, to), [date(2026, 12, 7), date(2026, 12, 9), date(2026, 12, 11)]);

    let weekly = sched(Recurrence::Weekly(vec![Weekday::Monday, Weekday::Friday]), date(2026, 12, 7), 2, End::Until(date(2026, 12, 31)))?;
    assert_eq!(dates(&weekly, from, to), [date(2026, 12, 7), date(2026, 12, 11), date(2026, 12, 21), date(2026, 12, 25)]);

    let last_day = sched(Recurrence::MonthlyDay(-1), date(2026, 1, 1), 1, End::Count(3))?;
    assert_eq!(dates(&last_day, from, to), [date(2026, 1, 31), date(2026, 2, 28), date(2026, 3, 31)]);

    // The 31st does not exist in February or April: skipped, not shifted.
    let day31 = sched(Recurrence::MonthlyDay(31), date(2026, 1, 1), 1, End::Never)?;
    assert_eq!(&dates(&day31, from, date(2026, 5, 31)), &[date(2026, 1, 31), date(2026, 3, 31), date(2026, 5, 31)]);

    let ordinal = sched(Recurrence::MonthlyOrdinal { ordinal: 2, weekday: Weekday::Tuesday }, date(2026, 1, 1), 3, End::Count(2))?;
    assert_eq!(dates(&ordinal, from, to), [date(2026, 1, 13), date(2026, 4, 14)]);

    let last_fri = sched(Recurrence::MonthlyOrdinal { ordinal: -1, weekday: Weekday::Friday }, date(2026, 1, 1), 1, End::Count(1))?;
    assert_eq!(dates(&last_fri, from, to), [date(2026, 1, 30)]);

    let tweaked = sched(Recurrence::Daily, date(2026, 12, 7), 1, End::Count(3))?
        .with_exdates(vec![date(2026, 12, 8)])
        .with_rdates(vec![date(2026, 12, 20)]);
    assert_eq!(dates(&tweaked, from, to), [date(2026, 12, 7), date(2026, 12, 9), date(2026, 12, 20)]);

    // Local time with a zone id: 07:30 in Karachi (UTC+5) is 02:30 UTC.
    let open = daily.window_open(date(2026, 12, 7))?;
    assert_eq!(open.unix_millis(), 1_796_610_600_000);
    assert!(Schedule::new(date(2026, 1, 1), Time::midnight(), "Nowhere/Land", Recurrence::Daily, 1, End::Never).is_err());
    Ok(())
}

/// With the default horizon, instances for the next 7 days exist on the driver's phone before each window opens.
#[test]
fn wf_21() -> R {
    let s = sched(Recurrence::Daily, date(2026, 12, 1), 1, End::Never)?;
    let mut d = draft_of(vec![Step::new("a", StepKind::Check, true)]);
    d.binding = Binding::Schedule(s.clone());
    let mut c = TemplateCatalog::default();
    let id = TemplateId::from_u128(3);
    let v = c.publish(id, d)?;
    let t = c.get(id, v).ok_or("t")?;
    // 2026-12-07 00:00 Karachi = 2026-12-06 19:00 UTC.
    let now = s.window_open(date(2026, 12, 7))?;
    let now = Timestamp::from_unix_millis(now.unix_millis() - 7 * 3_600_000 - 1);
    let made = materialise(t, now, DEFAULT_HORIZON_DAYS, &[])?;
    assert_eq!(made.len(), 7);
    for i in &made {
        assert!(i.created_at <= i.window_open.ok_or("window")?);
    }
    assert_eq!(made.first().and_then(|i| i.date), Some(date(2026, 12, 7)));
    assert_eq!(made.last().and_then(|i| i.date), Some(date(2026, 12, 13)));
    assert!(materialise(t, now, DEFAULT_HORIZON_DAYS, &made)?.is_empty());
    Ok(())
}

/// Finishing with a required step blank gives done_with_gaps and a flag, and is accepted.
#[test]
fn wf_23() -> R {
    let t = one_template(vec![Step::new("a", StepKind::Check, true), Step::new("b", StepKind::Time, false)])?;
    let mut i = Instance::at_pause_point(&t, PausePoint::DutyStart, Timestamp::from_unix_millis(0)).ok_or("i")?;
    let flags = i.finish(&t);
    assert_eq!(i.status, Status::DoneWithGaps);
    assert_eq!(flags.iter().map(|f| f.step).collect::<Vec<_>>(), [0]);
    let mut j = Instance::at_pause_point(&t, PausePoint::DutyStart, Timestamp::from_unix_millis(0)).ok_or("j")?;
    j.answers[0] = Some(Answer::Check(true));
    assert!(j.finish(&t).is_empty());
    assert_eq!(j.status, Status::Done);
    Ok(())
}

/// After a forced process kill the wizard resumes at the same step; a replayed earlier step does not change a later answer.
#[test]
fn wf_24() -> R {
    let t = one_template(vec![Step::new("a", StepKind::Check, true), Step::new("b", StepKind::Number { unit: "km".into(), min: 0, max: 99 }, true)])?;
    let mut w = Wizard::new(&t);
    assert_eq!(w.answer(0, Answer::Check(true))?, Outcome::Advanced);
    assert_eq!(w.answer(1, Answer::Number(40))?, Outcome::Advanced);
    let saved = w.draft().clone();
    drop(w);
    let mut w = Wizard::resume(&t, saved.clone())?;
    assert_eq!(w.cursor(), 2);
    assert_eq!(w.answer(0, Answer::Check(false))?, Outcome::Replayed);
    assert_eq!(w.answer(1, Answer::Number(5))?, Outcome::Replayed);
    assert_eq!(w.draft(), &saved);
    let mut fresh = Wizard::new(&t);
    assert_eq!(fresh.answer(1, Answer::Number(1)), Err(WizardError::AheadOfCursor { at: 0, asked: 1 }));
    Ok(())
}

/// A step with missing bytes or no hash is not satisfied.
#[test]
fn wf_25() {
    let step = photo_step(1, true);
    assert!(!is_satisfied(&step, &Answer::Photos(vec![pending()])));
    assert!(!is_satisfied(&step, &Answer::Photos(vec![])));
    assert!(is_satisfied(&step, &Answer::Photos(vec![stored(PhotoSource::Camera)])));
}

/// A step requiring 2 photos stays unsatisfied with 1; a gallery photo is refused.
#[test]
fn wf_26() -> R {
    let t = one_template(vec![photo_step(2, true)])?;
    let mut w = Wizard::new(&t);
    assert_eq!(w.answer(0, Answer::Photos(vec![stored(PhotoSource::Camera)]))?, Outcome::Stayed);
    assert_eq!(w.cursor(), 0);
    assert_eq!(w.answer(0, Answer::Photos(vec![stored(PhotoSource::Camera), stored(PhotoSource::Gallery)])), Err(WizardError::GalleryRefused));
    assert_eq!(w.answer(0, Answer::Photos(vec![stored(PhotoSource::Camera), stored(PhotoSource::Camera)]))?, Outcome::Advanced);
    Ok(())
}
