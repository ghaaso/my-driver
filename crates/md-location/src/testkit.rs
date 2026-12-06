//! Owner unit: md-c-ports
//! Module `testkit` of md-location (feature `testkit`, additive): in-memory fake of `LocationSource` with its contract function.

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

macro_rules! scripted_fake {
    ($fake:ident, $item:ty, $trait:ident, $err:ty, $method:ident) => {
        #[derive(Debug, Default)]
        pub struct $fake(pub Scripted<$item>);

        impl $trait for $fake {
            fn $method(&self) -> Result<Option<$item>, $err> {
                Ok(self.0.pop())
            }
        }
    };
}

scripted_fake!(FakeLocationSource, LocationFix, LocationSource, LocationSourceError, poll);

/// `feed` scripts the next fix into the port under test.
pub fn contract_location_source<S: LocationSource>(src: &S, feed: impl Fn(LocationFix), a: LocationFix, b: LocationFix) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    feed(b);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(Some(b)));
    assert_eq!(src.poll(), Ok(None));
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
    use md_types::time::Timestamp;

    fn fix(ms: i64) -> LocationFix {
        let position = LatLon::new(Latitude::from_e7(1).unwrap(), Longitude::from_e7(2).unwrap());
        LocationFix { at: Timestamp::from_unix_millis(ms), position, accuracy: Metres::default() }
    }

    #[test]
    fn fake_passes_its_contract() {
        let src = FakeLocationSource::default();
        contract_location_source(&src, |f| src.0.push(f), fix(1), fix(2));
    }
}
