//! md-owner-host: the TEST VEHICLE of the integration checks, never shipped. It holds what the phone shell supplies in the product:
//! a key store over a key file (`FileKeyStore`) and a transport over reqwest (`ReqwestTransport`), the simulated owner and driver
//! phones built on md-client and md-owner (`OwnerSim`, `DriverSim`), the multi-user simulation (`loadsim`), and three binaries
//! (`md-owner-host`, which only prints its usage, `md-driver-sim` and `md-loadsim`). No browser UI server: the owner pages reach the
//! core through the phone shell's `MDNative` interface (K9), never through this crate.

pub mod checks;
pub mod cli;
pub mod driver_sim;
pub mod file_key_store;
pub mod loadsim;
pub mod modelsim;
pub mod net_reqwest;
pub mod owner_sim;
pub mod sim;

pub use driver_sim::{DriverSim, PlayOptions, PlayReport};
pub use file_key_store::FileKeyStore;
pub use net_reqwest::ReqwestTransport;
pub use owner_sim::{OwnerSim, SyncReport};
pub use sim::SimError;
