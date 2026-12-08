//! Owner unit: md-x-int-client
//! K8: the bytes of one `NetTransport::send`. The request is UTF-8 JSON
//! `{"method":"GET|POST|PUT|DELETE","path":"/v1/...","headers":{..},"body":"<base64 or empty>"}`; the response is
//! `{"status":<int>,"headers":{..},"body":"<base64>"}`. The path is always relative: the base URL belongs to the shell.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::error::ClientError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetRequest {
    pub method: Method,
    pub path: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Base64 of the body bytes; empty for no body.
    #[serde(default)]
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetResponse {
    pub status: u16,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Base64 of the body bytes; empty for no body.
    #[serde(default)]
    pub body: String,
}

impl NetRequest {
    pub fn new(method: Method, path: &str) -> Self {
        Self { method, path: path.to_owned(), headers: BTreeMap::new(), body: String::new() }
    }

    pub fn with_body(mut self, bytes: &[u8]) -> Self {
        self.body = STANDARD.encode(bytes);
        self
    }

    pub fn body_bytes(&self) -> Result<Vec<u8>, ClientError> {
        STANDARD.decode(&self.body).map_err(|e| ClientError::Malformed(format!("request body is not base64: {e}")))
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, ClientError> {
        serde_json::to_vec(self).map_err(|e| ClientError::Malformed(format!("request does not serialise: {e}")))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ClientError> {
        serde_json::from_slice(bytes).map_err(|e| ClientError::Malformed(format!("request is not an envelope: {e}")))
    }
}

impl NetResponse {
    pub fn new(status: u16) -> Self {
        Self { status, headers: BTreeMap::new(), body: String::new() }
    }

    pub fn with_body(mut self, bytes: &[u8]) -> Self {
        self.body = STANDARD.encode(bytes);
        self
    }

    pub fn body_bytes(&self) -> Result<Vec<u8>, ClientError> {
        STANDARD.decode(&self.body).map_err(|e| ClientError::Malformed(format!("response body is not base64: {e}")))
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, ClientError> {
        serde_json::to_vec(self).map_err(|e| ClientError::Malformed(format!("response does not serialise: {e}")))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ClientError> {
        serde_json::from_slice(bytes).map_err(|e| ClientError::Malformed(format!("response is not an envelope: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_round_trips_with_its_body() -> Result<(), ClientError> {
        let request = NetRequest::new(Method::Post, "/v1/auth/nonce").with_body(b"{}");
        let bytes = request.to_bytes()?;
        assert!(String::from_utf8_lossy(&bytes).contains("\"method\":\"POST\""));
        let back = NetRequest::from_bytes(&bytes)?;
        assert_eq!(back, request);
        assert_eq!(back.body_bytes()?, b"{}");
        Ok(())
    }

    #[test]
    fn a_response_without_headers_or_body_parses() -> Result<(), ClientError> {
        let response = NetResponse::from_bytes(br#"{"status":204}"#)?;
        assert_eq!(response, NetResponse::new(204));
        assert!(response.body_bytes()?.is_empty());
        Ok(())
    }

    #[test]
    fn bad_bytes_are_an_error_not_a_panic() {
        assert!(matches!(NetResponse::from_bytes(b"not json"), Err(ClientError::Malformed(_))));
        assert!(matches!(NetRequest::from_bytes(br#"{"method":"TRACE","path":"/"}"#), Err(ClientError::Malformed(_))));
    }
}
