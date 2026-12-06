//! Owner unit: md-c-wire
//! Module `problem` of md-wire: the error shape of every `/v1` failure, RFC 9457 problem+json.

use serde::{Deserialize, Serialize};

/// Media type of an error response.
pub const MEDIA_TYPE: &str = "application/problem+json";

/// The error body: `type`, `title`, `status`, `detail`, `instance`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{status} {title}: {detail}")]
pub struct Problem {
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    pub instance: String,
}

impl Problem {
    /// A problem of type `about:blank`, whose title is the status text.
    pub fn new(status: u16, title: &str, detail: &str, instance: &str) -> Self {
        Self {
            type_uri: "about:blank".to_owned(),
            title: title.to_owned(),
            status,
            detail: detail.to_owned(),
            instance: instance.to_owned(),
        }
    }
}
