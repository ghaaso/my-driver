//! Owner unit: md-x-ffi-session
//! `DriverDuty`: the stateful session object that runs one duty through Rust (MOV-006, OA-11, WATCH-009). It holds the
//! `DutySession` and md-core's `Tracker`, and drives the sampler through the shell's foreign location port: on duty and moving it
//! asks every second and keeps a fix about every five; the kept fixes are sealed into trail chunks the shell uploads. Duty start
//! goes through the consent check; the emergency uses the real duty state, so the app passes no on-duty flag. One object is one
//! duty: a second start, or any duty call after the end, is an `FfiError`, never a panic.

use std::sync::{Arc, Mutex};

use md_attendance::duty::DutySession;
use md_attendance::geofence::Fix as DutyFix;
use md_core::driver::live_tap;
use md_core::x_consent as cx;
use md_core::x_location::{self as loc, EmergencyKind, Step, Tracker};
use md_core::ports::Clock;
use md_location::chunks::ChunkBuilder;
use md_location::sampler::SamplerState;
use md_records::envelope::TimeFields;
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiTimes, Session, actor, bad, core_err, id128};
use crate::bridge::{ClockBridge, ClockFfi, LocationSourceBridge, LocationSourceFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    On,
    Ended,
}

struct Inner {
    phase: Phase,
    duty: DutySession,
    tracker: Tracker,
    chunks: ChunkBuilder,
    sealed: Vec<Vec<u8>>,
}

impl Inner {
    /// Files the fix a step kept into the open trail chunk; a full chunk is sealed and waits for `take_chunks`.
    fn feed(&mut self, step: Step) -> Result<(), FfiError> {
        if let Step::Polled { kept: true, .. } = step
            && let Some(fix) = self.tracker.trail().last()
            && let Some(chunk) = self.chunks.push(*fix).map_err(core_err)?
        {
            self.sealed.push(chunk.payload().to_vec());
        }
        Ok(())
    }
}

/// What one `tick` did.
#[derive(uniffi::Record)]
pub struct FfiTick {
    /// The location port was asked.
    pub asked: bool,
    /// The port gave a fix.
    pub got_fix: bool,
    /// The fix went into the stored trail.
    pub kept: bool,
}

#[derive(uniffi::Object)]
pub struct DriverDuty {
    session: Arc<Session>,
    source: Arc<dyn LocationSourceFfi>,
    clock: Arc<dyn ClockFfi>,
    inner: Mutex<Inner>,
}

fn times_of(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id)?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

#[uniffi::export]
impl DriverDuty {
    /// `session` is the phone's session (its records and uploads); `source` and `clock` are the shell's ports.
    #[uniffi::constructor]
    pub fn new(session: Arc<Session>, source: Arc<dyn LocationSourceFfi>, clock: Arc<dyn ClockFfi>) -> Arc<Self> {
        let inner = Inner { phase: Phase::Idle, duty: DutySession::default(), tracker: Tracker::new(SamplerState::Moving), chunks: ChunkBuilder::default(), sealed: Vec::new() };
        Arc::new(Self { session, source, clock, inner: Mutex::new(inner) })
    }

    pub fn on_duty(&self) -> bool {
        crate::bindings::lock(&self.inner).phase == Phase::On
    }

    /// Driver: starts duty. Refused (nothing signed, no position asked) unless monitoring consent is given, the contract is signed and the terms are
    /// accepted; refused when duty already started or ended. Takes the first fix from the port, writes the signed duty-start record and queues its upload.
    pub fn start(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let mut g = crate::bindings::lock(&self.inner);
            if g.phase != Phase::Idle {
                return Err(bad("duty has already started"));
            }
            let clock = ClockBridge::new(self.clock.clone());
            let now = clock.now().map_err(core_err)?;
            self.session.with_store(|s| cx::check_duty_start(&a, s, now)).map_err(core_err)?;
            let step = g.tracker.step(true, false, times.elapsed_realtime_ms, &LocationSourceBridge::new(self.source.clone()), &clock).map_err(core_err)?;
            let fix = *g.tracker.latest().ok_or_else(|| bad("no position yet; duty did not start"))?;
            let mut next = g.duty.clone();
            let place = DutyFix { at: fix.captured_at, pos: fix.position, accuracy: Some(fix.accuracy), is_mock: fix.is_mock, bssid: None };
            let started = next.start(live_tap(&clock).map_err(core_err)?, place, None).map_err(core_err)?;
            let bytes = self.session.with_store(|s| cx::build_duty_started_checked(&a, s, &SecureKeyStoreBridge::new(keys), times, &started)).map_err(core_err)?;
            let new = self.session.apply(bytes)?;
            g.duty = next;
            g.phase = Phase::On;
            g.feed(step)?;
            Ok(new)
        })
    }

    /// Runs the sampler once at the phone's monotonic time: the port is asked when the sampler's interval has passed (every second
    /// on duty and moving) and a fix is stored about every five seconds. Off duty nothing is asked. Refused after duty ended.
    pub fn tick(&self, times: FfiTimes) -> Result<FfiTick, FfiError> {
        guard(|| {
            let mut g = crate::bindings::lock(&self.inner);
            if g.phase == Phase::Ended {
                return Err(bad("duty has ended"));
            }
            let on = g.phase == Phase::On;
            let step = g.tracker.step(on, false, times.elapsed_realtime_ms, &LocationSourceBridge::new(self.source.clone()), &ClockBridge::new(self.clock.clone())).map_err(core_err)?;
            g.feed(step)?;
            Ok(match step {
                Step::Polled { got, kept } => FfiTick { asked: true, got_fix: got, kept },
                Step::Idle | Step::Waiting => FfiTick { asked: false, got_fix: false, kept: false },
            })
        })
    }

    /// The sealed trail chunks not taken yet (each is the bytes to upload to the household's chunk route).
    pub fn take_chunks(&self) -> Vec<Vec<u8>> {
        std::mem::take(&mut crate::bindings::lock(&self.inner).sealed)
    }

    /// Driver: the one-tap emergency of kind 0 accident, 1 breakdown, 2 other. Only on duty, judged by this object's own duty state;
    /// refused before the start and after the end with nothing signed or appended (WATCH-009).
    pub fn emergency(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, kind: u8) -> Result<bool, FfiError> {
        guard(|| {
            let kind = match kind {
                0 => EmergencyKind::Accident,
                1 => EmergencyKind::Breakdown,
                2 => EmergencyKind::Other,
                _ => return Err(bad("an unknown emergency kind")),
            };
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let g = crate::bindings::lock(&self.inner);
            let on_duty = g.duty.open_since().is_some();
            let bytes = self.session.with_store(|s| loc::emergency(&a, s, &SecureKeyStoreBridge::new(keys), times, on_duty, kind, g.tracker.latest())).map_err(core_err)?;
            self.session.apply(bytes)
        })
    }

    /// Driver: ends duty. Writes the stop event fix, seals the open trail chunk and ends this object's duty for good.
    pub fn end(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let mut g = crate::bindings::lock(&self.inner);
            if g.phase != Phase::On {
                return Err(bad("duty is not on"));
            }
            let fix = *g.tracker.latest().ok_or_else(|| bad("no position yet"))?;
            let mut next = g.duty.clone();
            let place = DutyFix { at: fix.captured_at, pos: fix.position, accuracy: Some(fix.accuracy), is_mock: fix.is_mock, bssid: None };
            next.stop(live_tap(&ClockBridge::new(self.clock.clone())).map_err(core_err)?, place).map_err(core_err)?;
            let bytes = self.session.with_store(|s| loc::duty_event(&a, s, &SecureKeyStoreBridge::new(keys), times, &fix, None)).map_err(core_err)?;
            let new = self.session.apply(bytes)?;
            g.duty = next;
            g.phase = Phase::Ended;
            if let Some(chunk) = g.chunks.seal() {
                g.sealed.push(chunk.payload().to_vec());
            }
            Ok(new)
        })
    }
}
