//! Owner unit: md-x-android-lib
//! The UniFFI bindings generator for this workspace (Kotlin for the Android shell).
//!
//! Built only with the `bindgen` feature, on the build host, by `ops/android/build-lib.ps1`; it is never part of the phone library.
//! It runs uniffi 0.33's own command line over the built `libmd_ffi.so` (library mode).

fn main() {
    uniffi::uniffi_bindgen_main();
}
