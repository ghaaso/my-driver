//! Owner unit: md-c-ports
//! Module `testkit` of md-attendance (feature `testkit`, additive): in-memory fakes of `GeofenceSource` and `Clock` with contract functions.

use std::sync::atomic::{AtomicI64, Ordering};

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A scripted queue: the test pushes readings, the port pops them.
#[derive(Debug)]
pub struct Scripted<T>(Mutex<VecDeque<T>>);

impl<T> Default for Scripted<T> {
    fn default() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }
}

impl<T> Scripted<T> {
    pub fn push(&self, item: T) {
        lock(&self.0).push_back(item);
    }

    pub fn pop(&self) -> Option<T> {
        lock(&self.0).pop_front()
    }
}

use crate::ports::*;
use md_types::time::{Minutes, Timestamp};

#[derive(Debug, Default)]
pub struct FakeGeofenceSource {
    pub events: Scripted<GeofenceEvent>,
    fences: Mutex<Vec<Fence>>,
}

impl FakeGeofenceSource {
    pub fn fences(&self) -> Vec<Fence> {
        lock(&self.fences).clone()
    }
}

impl GeofenceSource for FakeGeofenceSource {
    fn register(&self, fence: Fence) -> Result<(), GeofenceSourceError> {
        lock(&self.fences).push(fence);
        Ok(())
    }

    fn poll(&self) -> Result<Option<GeofenceEvent>, GeofenceSourceError> {
        Ok(self.events.pop())
    }
}

/// A clock that moves only when the test says so.
#[derive(Debug)]
pub struct FakeClock(AtomicI64);

impl FakeClock {
    pub fn new(start: Timestamp) -> Self {
        Self(AtomicI64::new(start.unix_millis()))
    }

    pub fn advance_millis(&self, millis: i64) {
        self.0.fetch_add(millis, Ordering::SeqCst);
    }

    pub fn advance(&self, span: Minutes) {
        self.advance_millis(i64::from(span.get()) * 60_000);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst)))
    }
}

pub fn contract_geofence_source(fake: &FakeGeofenceSource, fence: Fence, event: GeofenceEvent) {
    assert_eq!(fake.poll(), Ok(None));
    assert_eq!(fake.register(fence), Ok(()));
    assert_eq!(fake.fences(), vec![fence]);
    fake.events.push(event);
    assert_eq!(fake.poll(), Ok(Some(event)));
    assert_eq!(fake.poll(), Ok(None));
}

/// Time is the same until the test advances it, and then moves by exactly that much.
pub fn contract_clock(fake: &FakeClock) {
    let t0 = fake.now().expect("fake clock never fails");
    assert_eq!(fake.now(), Ok(t0));
    fake.advance(Minutes::new(2));
    assert_eq!(fake.now(), Ok(Timestamp::from_unix_millis(t0.unix_millis() + 120_000)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_types::geometry::{LatLon, Latitude, Longitude, Metres};

    #[test]
    fn fakes_pass_their_contracts() {
        let centre = LatLon::new(Latitude::from_e7(1).unwrap(), Longitude::from_e7(2).unwrap());
        let fence = Fence { id: 1, centre, radius: Metres::default() };
        let event = GeofenceEvent { at: Timestamp::from_unix_millis(1), fence_id: 1, entered: true };
        contract_geofence_source(&FakeGeofenceSource::default(), fence, event);
        contract_clock(&FakeClock::new(Timestamp::from_unix_millis(1_000)));
    }
}
