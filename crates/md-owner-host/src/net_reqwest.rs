//! Owner unit: md-x-int-host
//! `ReqwestTransport`: md-core's `NetTransport` over HTTP for the test vehicle. It sends a K8 envelope (`md_client::envelope`) to
//! `--server` and returns the response envelope. Skeleton: every call answers `Unavailable` until md-x-int-host fills it.

use md_core::ports::{NetTransport, NetTransportError};

#[derive(Clone, Debug)]
pub struct ReqwestTransport {
    base_url: String,
}

impl ReqwestTransport {
    /// A transport that sends to `base_url` (the test vehicle's `--server` flag).
    pub fn new(base_url: &str) -> Self {
        Self { base_url: base_url.to_owned() }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl NetTransport for ReqwestTransport {
    fn send(&self, _request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        Err(NetTransportError::Unavailable)
    }
}
