//! Owner unit: md-c-wire
//! Module `dto` of md-wire: JSON request and response bodies of the `/v1` API. Serde lives here only.
//! Ids are lower-case hex strings, binary values are standard base64, money is integer minor units
//! (converted by hand in md-wire-codec). No struct denies unknown fields: `/v1` changes are additive.

use serde::{Deserialize, Serialize};

/// Every DTO name a route may cite as its request or response; `Empty` is the body of a bodyless message.
pub const NAMES: &[&str] = &[
    "Empty",
    "EnrolOwnerRequest",
    "EnrolDriverRequest",
    "SessionTokens",
    "NonceResponse",
    "RefreshRequest",
    "MinVersionResponse",
    "UploadRequest",
    "UploadResponse",
    "PullResponse",
    "TreeHeadDto",
    "SyncStatusResponse",
    "ChunkUploadRequest",
    "ChunkUploadResponse",
    "OutboxResponse",
    "AckRequest",
    "PushTokenRequest",
    "RevokeDeviceRequest",
    "FixDto",
    "DutyRequest",
    "InviteResponse",
    "WaiverRequest",
    "AnchorRequest",
    "AnchorResponse",
];

/// A body with no members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Empty {}

/// Owner sign-up with a passkey credential.
///
/// Formats (md-server `routes::signin`; all binary values are base64, `device_id` is 32 hex digits):
/// - `device_public_key`: the device's P-256 public key, SEC1 bytes.
/// - `passkey_credential`: a JSON text `{"credential_id", "public_key", "recovery_codes": [..], "nonce", "assertion"}`;
///   `nonce` comes from `POST /v1/auth/nonce`, `assertion` is the passkey's signature over the raw nonce bytes.
/// - `attestation`: a JSON text `{"nonce", "chain": [..]}`, `chain` the leaf-first certificate chain (DER, base64); `nonce`
///   is a fresh nonce from `POST /v1/auth/nonce` that the phone used as the key-attestation challenge. Any other challenge,
///   or a nonce already used, is stored as unverified evidence; evidence never blocks enrolment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrolOwnerRequest {
    pub device_id: String,
    pub device_public_key: String,
    pub passkey_credential: String,
    pub attestation: Option<String>,
}

/// Driver join with an in-person invite code.
///
/// Formats (md-server `routes::signin`): `invite_code` is the text of the QR code the owner's phone shows
/// (`InviteResponse.qr_payload`, `mdinv1.<household hex>.<code>`), never the bare code, because a bare code cannot name its
/// household. `device_public_key` and `attestation` are as in [`EnrolOwnerRequest`]. A household has one live invite at a
/// time: a new one replaces the old.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrolDriverRequest {
    pub device_id: String,
    pub device_public_key: String,
    pub invite_code: String,
    pub attestation: Option<String>,
}

/// Short-lived access token and refresh token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in_s: u32,
    pub household_id: String,
}

/// A server nonce the device signs to refresh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonceResponse {
    pub nonce: String,
}

/// Refresh by a device-key signature over a server nonce.
///
/// `nonce` is from `POST /v1/auth/nonce` (single use, 5 minutes), `signature` the device key's P-256 signature over the raw
/// nonce bytes. The request carries the current refresh token as `Authorization: Bearer`, since this body has no token field;
/// every refusal is the same answer, and a refresh token works once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshRequest {
    pub device_id: String,
    pub nonce: String,
    pub signature: String,
}

/// Minimum app version the server still accepts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MinVersionResponse {
    pub min_app_version: String,
}

/// Records of one device, each canonical CBOR in base64, in sequence order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadRequest {
    pub device_id: String,
    pub first_seq: u64,
    pub records: Vec<String>,
}

/// How many records the server accepted and the next sequence it expects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadResponse {
    pub accepted: u32,
    pub next_seq: u64,
    pub tree_head: TreeHeadDto,
}

/// A page of the household log after a cursor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullResponse {
    pub records: Vec<String>,
    pub next_cursor: String,
    pub more: bool,
}

/// A signed Merkle tree head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeHeadDto {
    pub size: u64,
    pub root: String,
    pub signature: String,
}

/// Time of the last accepted upload per driver device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatusResponse {
    pub devices: Vec<DeviceSyncDto>,
}

/// One device's last accepted upload (Unix milliseconds; absent if none yet).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSyncDto {
    pub device_id: String,
    pub last_upload_ms: Option<i64>,
}

/// A sealed location chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkUploadRequest {
    pub device_id: String,
    pub chunk_id: String,
    pub sealed: String,
}

/// Receipt of a sealed chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkUploadResponse {
    pub chunk_id: String,
    pub stored: bool,
}

/// Notices of the per-recipient outbox after an acked sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxResponse {
    pub notices: Vec<NoticeDto>,
}

/// One outbox notice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeDto {
    pub seq: u64,
    pub tier: String,
    pub body: String,
}

/// Acknowledges every notice up to and including `up_to_seq`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AckRequest {
    pub up_to_seq: u64,
}

/// Registers the wake channel of a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushTokenRequest {
    pub channel: String,
    pub token: String,
}

/// Owner-approved revocation of a device key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevokeDeviceRequest {
    pub approval_record: String,
}

/// The latest relayed fix of a car (find my driver).
///
/// The driver device publishes it with `POST .../cars/{car_id}/fix` (409 while there is no duty and no open find session); an
/// owner device reads it with `GET .../fix` or, live, over the WebSocket `GET .../cars/{car_id}/live`: each text frame is
/// this DTO as JSON, or `null` while the relay is closed. A phone whose WebSocket drops reconnects after a random 0 to 5
/// second delay, then with exponential backoff (doubling up to a cap), and answers the server's pings (a connection that
/// stops answering is closed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixDto {
    pub lat_microdeg: i32,
    pub lon_microdeg: i32,
    pub accuracy_m: u32,
    pub at_ms: i64,
}

/// The driver device opens (`on_duty: true`) or closes duty; positions are relayed only on duty or in an open find session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DutyRequest {
    pub on_duty: bool,
}

/// A fresh invite code for one driver to join the household, and the text of its QR code (the driver presents the QR text
/// as `invite_code`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteResponse {
    pub code: String,
    pub qr_payload: String,
    pub expires_in_s: u32,
}

/// An employer waiver of one workflow instance (or one step of it) with the reason (WF-38). Owner only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaiverRequest {
    pub instance_id: String,
    pub step: Option<u32>,
    pub reason: String,
}

/// The chain-head hash (32 bytes, base64) the caller wants a signed time anchor over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorRequest {
    pub chain_head: String,
}

/// A server-signed time anchor: the chain head as sent, the server time, the clock radius and the Ed25519 signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorResponse {
    pub chain_head: String,
    pub server_time_ms: i64,
    pub radius_ms: u32,
    pub signature: String,
}
