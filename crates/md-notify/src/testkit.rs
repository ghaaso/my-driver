//! Owner unit: md-c-ports
//! Module `testkit` of md-notify (feature `testkit`, additive): in-memory fakes of `Notifier` and `WakeChannel` with contract functions.

use std::sync::{Mutex, MutexGuard, PoisonError};

use md_types::ids::DeviceId;

use crate::ports::*;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub struct FakeNotifier(Mutex<Vec<Notification>>);

impl FakeNotifier {
    pub fn sent(&self) -> Vec<Notification> {
        lock(&self.0).clone()
    }
}

impl Notifier for FakeNotifier {
    fn notify(&self, notification: &Notification) -> Result<(), NotifierError> {
        lock(&self.0).push(notification.clone());
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FakeWakeChannel(Mutex<Vec<DeviceId>>);

impl FakeWakeChannel {
    pub fn woken(&self) -> Vec<DeviceId> {
        lock(&self.0).clone()
    }
}

impl WakeChannel for FakeWakeChannel {
    fn wake(&self, device: DeviceId) -> Result<(), WakeChannelError> {
        lock(&self.0).push(device);
        Ok(())
    }
}

pub fn contract_notifier(fake: &FakeNotifier) {
    let n = Notification { title: "t".into(), body: "b".into() };
    assert_eq!(fake.notify(&n), Ok(()));
    assert_eq!(fake.sent().last(), Some(&n));
}

pub fn contract_wake_channel(fake: &FakeWakeChannel) {
    let d = DeviceId::from_u128(9);
    assert_eq!(fake.wake(d), Ok(()));
    assert_eq!(fake.woken(), vec![d]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_pass_their_contracts() {
        contract_notifier(&FakeNotifier::default());
        contract_wake_channel(&FakeWakeChannel::default());
    }
}
