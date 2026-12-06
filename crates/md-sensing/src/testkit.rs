//! Owner unit: md-c-ports
//! Module `testkit` of md-sensing (feature `testkit`, additive): in-memory fakes of `MotionSensorSource` and `ActivitySource` with contract functions.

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

scripted_fake!(FakeMotionSensorSource, MotionSample, MotionSensorSource, MotionSensorSourceError, poll);
scripted_fake!(FakeActivitySource, ActivityReading, ActivitySource, ActivitySourceError, poll);

pub fn contract_motion_sensor_source<S: MotionSensorSource>(src: &S, feed: impl Fn(MotionSample), a: MotionSample) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(None));
}

pub fn contract_activity_source<S: ActivitySource>(src: &S, feed: impl Fn(ActivityReading), a: ActivityReading) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(None));
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_types::time::Timestamp;

    #[test]
    fn fakes_pass_their_contracts() {
        let at = Timestamp::from_unix_millis(5);
        let m = FakeMotionSensorSource::default();
        contract_motion_sensor_source(&m, |s| m.0.push(s), MotionSample { at, x_mg: 1, y_mg: 2, z_mg: 3 });
        let a = FakeActivitySource::default();
        contract_activity_source(&a, |r| a.0.push(r), ActivityReading { at, activity: Activity::InVehicle });
    }
}
