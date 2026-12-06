//! Owner unit: md-c-ports
//! Module `testkit` of md-sync (feature `testkit`, additive): in-memory fake of `NetTransport` with its contract function.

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

/// Replies are scripted; with none left the network is "down".
#[derive(Debug, Default)]
pub struct FakeNetTransport {
    pub replies: Scripted<Vec<u8>>,
    requests: Mutex<Vec<Vec<u8>>>,
}

impl FakeNetTransport {
    pub fn requests(&self) -> Vec<Vec<u8>> {
        lock(&self.requests).clone()
    }
}

impl NetTransport for FakeNetTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        lock(&self.requests).push(request.to_vec());
        self.replies.pop().ok_or(NetTransportError::Unavailable)
    }
}

pub fn contract_net_transport<T: NetTransport>(net: &T, reply: impl Fn(Vec<u8>), requests: impl Fn() -> Vec<Vec<u8>>) {
    assert_eq!(net.send(b"down"), Err(NetTransportError::Unavailable));
    reply(b"pong".to_vec());
    assert_eq!(net.send(b"ping"), Ok(b"pong".to_vec()));
    assert_eq!(requests(), vec![b"down".to_vec(), b"ping".to_vec()]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_passes_its_contract() {
        let net = FakeNetTransport::default();
        contract_net_transport(&net, |r| net.replies.push(r), || net.requests());
    }
}
