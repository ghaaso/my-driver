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
    "FuelPricesResponse",
    "MediaUploadRequest",
    "MediaUploadResponse",
    "MediaResponse",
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
    /// `YYYY-MM-DD`: the server refuses a driver under 18 on the UTC date (PRV-025).
    pub date_of_birth: String,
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
///
/// `seen_head` (optional, ADR-004 SRV-27): the last tree head this phone got from the server (a `tree_head` of an earlier
/// upload response or of `GET .../tree-head`), kept as the server sent it, signature included. The server refuses the
/// upload with 409 `witness-split-view` (storing nothing) if the head is not signed by it or is not a prefix of this
/// household's log, and the phone then shows the split-view warning. Otherwise the response carries `consistency_proof`
/// from that head to the new `tree_head`. A phone that sends no `seen_head` gets today's response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadRequest {
    pub device_id: String,
    pub first_seq: u64,
    pub records: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_head: Option<TreeHeadDto>,
}

/// How many records the server accepted and the next sequence it expects.
///
/// `consistency_proof` is present only if the request had a `seen_head`: the RFC 9162 consistency proof, hashes as 64 hex
/// digits, from `seen_head` to `tree_head`. The phone checks the server signature on `tree_head`, then
/// `md_records::merkle::verify_consistency(seen, new, proof)`; a failure is a split view, and the phone keeps its old head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadResponse {
    pub accepted: u32,
    pub next_seq: u64,
    pub tree_head: TreeHeadDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consistency_proof: Option<Vec<String>>,
}

/// A page of the household log after a cursor.
///
/// The pull request may carry the query parameter `seen_head`: the JSON text of a [`TreeHeadDto`] as described on
/// [`UploadRequest`] (URL-encoded). Then the response also has `tree_head`, the server-signed head of the whole log now, and
/// `consistency_proof`, the hashes (64 hex digits each) from `seen_head` to it; the phone checks them as described on
/// [`UploadResponse`] before it trusts the page. A bad `seen_head` is refused with 409 `witness-split-view`. Without the
/// parameter both fields are absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullResponse {
    pub records: Vec<String>,
    pub next_cursor: String,
    pub more: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree_head: Option<TreeHeadDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consistency_proof: Option<Vec<String>>,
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

/// One notified fuel price (md-x-server-feeds): `fuel_type` is `petrol`, `high_octane`, `diesel` or `cng`; the price per litre
/// is in paisa and holds from `effective_from_ms` (Unix milliseconds) until the next entry of the same fuel type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelPriceDto {
    pub fuel_type: String,
    pub effective_from_ms: i64,
    pub per_litre_paise: i64,
}

/// The current official fuel-price list (`GET /v1/fuel-prices`) and when the server fetched it. 404 until a list was fetched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelPricesResponse {
    pub fetched_at_ms: i64,
    pub prices: Vec<FuelPriceDto>,
}

/// A photo or document for the household archive (md-x-server-media). `kind` is `selfie`, `document`, `fuel_photo` or
/// `face_check_photo`; `bytes` is the file, base64, at most 5 MiB decoded. A face-check photo may name the record it is
/// evidence for (`record_device_id`, 32 hex digits, with `record_seq`; both or neither): a flag citing that record keeps the
/// photo until 30 days after the flag closes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaUploadRequest {
    pub kind: String,
    pub bytes: String,
    #[serde(default)]
    pub record_device_id: Option<String>,
    #[serde(default)]
    pub record_seq: Option<u64>,
}

/// The object's content id: the SHA-256 of its bytes, 64 lower-case hex digits. The same bytes always give the same id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaUploadResponse {
    pub content_id: String,
}

/// A stored photo or document read back: its kind and its bytes (base64).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaResponse {
    pub kind: String,
    pub bytes: String,
}
