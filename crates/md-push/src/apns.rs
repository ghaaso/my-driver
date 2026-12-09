//! Owner unit: md-push
//! Module `apns` of md-push: the APNs alert request (ADR-005 D4) and the reading of its answer. The shared types live in `fcm.rs` because `lib.rs` is not this unit's file.

use crate::fcm::{escape_json, HttpRequest, HttpResponse, Notice, PushError};

const MAX_COLLAPSE_ID: usize = 64;

fn graphic(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic())
}

/// A priority 10 (urgent) or 5 alert push with `apns-collapse-id` and `apns-expiration`; the body is the display line and the sequence number only.
pub fn build_request(
    token: &str,
    topic: &str,
    sandbox: bool,
    bearer: &str,
    notice: &Notice,
) -> Result<HttpRequest, PushError> {
    // Token, topic and collapse id go into a URL or a header: nothing but visible ASCII.
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_alphanumeric()) || !graphic(topic) || !graphic(bearer) {
        return Err(PushError::Invalid("token (alphanumeric), topic or bearer is empty or not visible ASCII"));
    }
    if !graphic(&notice.collapse_key) || notice.collapse_key.len() > MAX_COLLAPSE_ID {
        return Err(PushError::Invalid("collapse id must be 1-64 visible ASCII bytes"));
    }
    let host = if sandbox { "api.sandbox.push.apple.com" } else { "api.push.apple.com" };
    let expiration = notice.expires_at.unix_millis().div_euclid(1000);
    let body = format!(
        "{{\"aps\":{{\"alert\":{{\"body\":\"{}\"}}}},\"seq\":{}}}",
        escape_json(&notice.display_line),
        notice.seq.get()
    );
    Ok(HttpRequest {
        url: format!("https://{host}/3/device/{token}"),
        headers: vec![
            ("authorization".into(), format!("bearer {bearer}")),
            ("apns-push-type".into(), "alert".into()),
            ("apns-topic".into(), topic.into()),
            ("apns-priority".into(), if notice.urgent { "10" } else { "5" }.into()),
            ("apns-collapse-id".into(), notice.collapse_key.clone()),
            ("apns-expiration".into(), expiration.to_string()),
        ],
        body: body.into_bytes(),
    })
}

/// 410 (Unregistered) and 400 BadDeviceToken mean the token is dead.
pub fn read_response(response: &HttpResponse) -> Result<(), PushError> {
    match response.status {
        200..=299 => Ok(()),
        410 => Err(PushError::TokenGone),
        400 if String::from_utf8_lossy(&response.body).contains("BadDeviceToken") => Err(PushError::TokenGone),
        status => Err(PushError::Rejected(status)),
    }
}
