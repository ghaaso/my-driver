//! md-client: the owner's and the driver's side of the `/v1` protocol, compiled into the phone library (ADR-001:79-82).
//! It is synchronous and moves bytes only through md-core's `NetTransport` and `SecureKeyStore` ports: no HTTP, TLS or async crate here.
//! Skeleton of unit md-x-int-skel (contracts K6' and K8 of docs/plan/INTEGRATION-PLAN.md section 0.2); bodies are filled by md-x-int-client.

pub mod archive_move;
pub mod device;
pub mod envelope;
pub mod error;
pub mod folder;
pub mod packs;
pub mod scenario;

pub use device::{Device, Notice};
pub use envelope::{Method, NetRequest, NetResponse};
pub use error::ClientError;
pub use folder::Role;
pub use scenario::Scenario;
