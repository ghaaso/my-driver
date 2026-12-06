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

pub fn contract_motion_sensor_source(fake: &FakeMotionSensorSource, a: MotionSample) {
    assert_eq!(fake.poll(), Ok(None));
    fake.0.push(a);
    assert_eq!(fake.poll(), Ok(Some(a)));
    assert_eq!(fake.poll(), Ok(None));
}

pub fn contract_activity_source(fake: &FakeActivitySource, a: ActivityReading) {
    assert_eq!(fake.poll(), Ok(None));
    fake.0.push(a);
    assert_eq!(fake.poll(), Ok(Some(a)));
    assert_eq!(fake.poll(), Ok(None));
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_types::time::Timestamp;

    #[test]
    fn fakes_pass_their_contracts() {
        let at = Timestamp::from_unix_millis(5);
        contract_motion_sensor_source(&FakeMotionSensorSource::default(), MotionSample { at, x_mg: 1, y_mg: 2, z_mg: 3 });
        contract_activity_source(&FakeActivitySource::default(), ActivityReading { at, activity: Activity::InVehicle });
    }
}
