//! md-ffi: the single UniFFI cdylib and staticlib; the only crate that knows UniFFI (MODULE-MAP section 3).
//!
//! UNSAFE STATEMENT (the crate's one statement of `unsafe` use): this crate writes no `unsafe` block of its own.
//! The only `unsafe` is the `extern "C"` scaffolding that the `uniffi` macros expand into, so `unsafe_code` is
//! allowed once, here at the crate root, and nowhere else (the workspace default is `forbid`; checked by `ffi_inv_004`).
#![allow(unsafe_code)]

pub mod bindings;
pub mod bridge;
pub mod errors;
pub mod x_archive;
pub mod x_consent;
pub mod x_driver_cycle;
pub mod x_fuel;
pub mod x_location;
pub mod x_packs;
pub mod x_pay;
pub mod x_workflow;

uniffi::setup_scaffolding!();
pub mod x_app;
