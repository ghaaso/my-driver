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

pub fn contract_notifier<N: Notifier>(notifier: &N, sent: impl Fn() -> Vec<Notification>) {
    let n = Notification { title: "t".into(), body: "b".into() };
    assert_eq!(notifier.notify(&n), Ok(()));
    assert_eq!(sent().last(), Some(&n));
}

pub fn contract_wake_channel<W: WakeChannel>(channel: &W, woken: impl Fn() -> Vec<DeviceId>) {
    let d = DeviceId::from_u128(9);
    assert_eq!(channel.wake(d), Ok(()));
    assert_eq!(woken(), vec![d]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_pass_their_contracts() {
        let n = FakeNotifier::default();
        contract_notifier(&n, || n.sent());
        let w = FakeWakeChannel::default();
        contract_wake_channel(&w, || w.woken());
    }
}
