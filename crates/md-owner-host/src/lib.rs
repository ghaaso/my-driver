//! md-owner-host: the TEST VEHICLE of the integration checks, never shipped. It holds what the phone shell supplies in the product:
//! a key store over a key file and a transport over reqwest, plus three binaries (`md-owner-host`, `md-driver-sim`, `md-loadsim`).
//! Skeleton of unit md-x-int-skel; bodies are filled by md-x-int-host.

pub mod file_key_store;
pub mod net_reqwest;

pub use file_key_store::FileKeyStore;
pub use net_reqwest::ReqwestTransport;
