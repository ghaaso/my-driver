//! Invariant tests of md-ffi (MODULE-MAP section 5): ffi_inv_001..006.

use std::sync::Arc;

use md_core::ports as p;
use md_ffi::UniFfiTag;
use md_ffi::bindings::*;
use md_ffi::bridge::*;
use md_ffi::errors::*;
use uniffi::UnexpectedUniFFICallbackError;

const SRC: [(&str, &str); 7] = [
    ("lib.rs", include_str!("../../src/lib.rs")),
    ("bindings.rs", include_str!("../../src/bindings.rs")),
    ("bridge.rs", include_str!("../../src/bridge.rs")),
    ("errors.rs", include_str!("../../src/errors.rs")),
    ("x_location.rs", include_str!("../../src/x_location.rs")),
    ("x_session.rs", include_str!("../../src/x_session.rs")),
    ("x_session_pay.rs", include_str!("../../src/x_session_pay.rs")),
];

struct FixedClock(i64);
impl ClockFfi for FixedClock {
    fn now_unix_ms(&self) -> Result<i64, ClockFfiError> {
        Ok(self.0)
    }
}

struct PanicClock;
impl ClockFfi for PanicClock {
    fn now_unix_ms(&self) -> Result<i64, ClockFfiError> {
        panic!("foreign side blew up")
    }
}

/// A 128-bit integer crosses the UniFFI boundary and comes back equal (or the documented fallback form does).
#[test]
fn ffi_inv_001() {
    // uniffi 0.33 has no u128: the documented fallback is 16 big-endian bytes. Lower and lift go through the real converters.
    let id: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
    let lowered = <Vec<u8> as uniffi::Lower<UniFfiTag>>::lower(id.to_be_bytes().to_vec());
    let lifted = <Vec<u8> as uniffi::Lift<UniFfiTag>>::try_lift(lowered).expect("lifts");
    let back = echo_id128(lifted).expect("16 bytes");
    assert_eq!(u128::from_be_bytes(back.try_into().expect("16 bytes")), id);
    assert_eq!(echo_id128(vec![u8::MAX; 16]).expect("max"), vec![u8::MAX; 16]);
    assert!(matches!(echo_id128(vec![0; 15]), Err(FfiError::InvalidInput(_))));
    assert!(matches!(echo_id128(vec![0; 17]), Err(FfiError::InvalidInput(_))));
}

/// The exported surface (objects `Core`, `Session`, `Store`, the twelve foreign traits, the error types) equals the committed snapshot of the binding surface.
#[test]
fn ffi_inv_002() {
    // A tripwire over the source: it knows only the forms below (a macro-made export is named by its invocation line).
    let mut surface = Vec::new();
    for (file, text) in SRC {
        let (mut marked, mut in_export_impl) = (false, false);
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with("#[uniffi::export") || (t.starts_with("#[derive(") && t.contains("uniffi::")) {
                marked = true;
                in_export_impl |= t == "#[uniffi::export]";
                continue;
            }
            if t.starts_with("foreign_error!(") || t.starts_with("bridge!(") {
                surface.push(format!("{file}: {}", t.trim_end_matches(';')));
            }
            if line.starts_with("pub ") || line.starts_with("impl ") {
                if marked {
                    surface.push(format!("{file}: {}", line.split(['{', '(']).next().unwrap_or("").trim()));
                }
                in_export_impl = in_export_impl && line.starts_with("impl ");
                marked = false;
            } else if in_export_impl && line.starts_with("    pub fn ") {
                surface.push(format!("{file}:   {}", line.trim().split('(').next().unwrap_or("")));
            } else if line.starts_with('}') {
                in_export_impl = false;
            }
        }
    }
    let got = surface.join("\n") + "\n";
    assert_eq!(got, include_str!("surface.snap"), "the binding surface changed: review it, then update tests/it/surface.snap");
}

/// A panic inside an export is caught and returned as an error; nothing unwinds across the boundary.
#[test]
fn ffi_inv_003() {
    assert!(matches!(guard::<()>(|| panic!("boom")), Err(FfiError::Panicked)));
    // a panic in the foreign clock, inside a real export
    let core = Core::new(Arc::new(PanicClock), Store::new(), vec![1; 16]).expect("core");
    let r = core.session().apply(vec![0; 8]);
    assert!(matches!(r, Err(FfiError::Panicked)), "{r:?}");
    // a working clock reaches md-core, which refuses garbage as an error value; oversize input never reaches it
    let core = Core::new(Arc::new(FixedClock(1)), Store::new(), vec![1; 16]).expect("core");
    assert!(matches!(core.clone().session().apply(vec![0; 8]), Err(FfiError::Core(_))));
    assert!(matches!(core.session().apply(vec![0; MAX_RECORD_BYTES + 1]), Err(FfiError::InvalidInput(_))));
}

/// The crate states its `unsafe` use in one crate-level statement.
#[test]
fn ffi_inv_004() {
    let lib = SRC[0].1;
    assert!(lib.contains("UNSAFE STATEMENT"));
    assert_eq!(lib.matches("#![allow(unsafe_code)]").count(), 1);
    for (file, text) in &SRC[1..] {
        assert!(!text.contains("unsafe"), "{file} must not use or allow unsafe");
    }
}

/// Each of the twelve shell traits has one foreign-trait bridge to the matching `md-core::ports` trait.
#[test]
fn ffi_inv_005() {
    fn lo<B: p::LocationSource>() {}
    fn mo<B: p::MotionSensorSource>() {}
    fn cl<B: p::Clock>() {}
    fn sk<B: p::SecureKeyStore>() {}
    fn no<B: p::Notifier>() {}
    fn ne<B: p::NetTransport>() {}
    fn me<B: p::MediaCapture>() {}
    fn te<B: p::Telephony>() {}
    fn ge<B: p::GeofenceSource>() {}
    fn ac<B: p::ActivitySource>() {}
    fn wi<B: p::WifiSource>() {}
    fn ca<B: p::CameraFrames>() {}
    lo::<LocationSourceBridge>();
    mo::<MotionSensorSourceBridge>();
    cl::<ClockBridge>();
    sk::<SecureKeyStoreBridge>();
    no::<NotifierBridge>();
    ne::<NetTransportBridge>();
    me::<MediaCaptureBridge>();
    te::<TelephonyBridge>();
    ge::<GeofenceSourceBridge>();
    ac::<ActivitySourceBridge>();
    wi::<WifiSourceBridge>();
    ca::<CameraFramesBridge>();
    assert_eq!(SRC[2].1.matches("\nbridge!(").count(), 12);

    // foreign data is checked on the way in
    use p::{CameraFrames as _, Clock as _, LocationSource as _};
    assert_eq!(ClockBridge::new(Arc::new(FixedClock(42))).now().expect("now").unix_millis(), 42);
    struct BadFix;
    impl LocationSourceFfi for BadFix {
        fn poll(&self) -> Result<Option<FfiLocationFix>, LocationSourceFfiError> {
            Ok(Some(FfiLocationFix { at_unix_ms: 0, position: FfiPosition { lat_e7: 900_000_001, lon_e7: 0 }, accuracy_m: 5 }))
        }
    }
    assert!(matches!(LocationSourceBridge::new(Arc::new(BadFix)).poll(), Err(p::LocationSourceError::Refused(_))));
    struct BadFrame;
    impl CameraFramesFfi for BadFrame {
        fn next_frame(&self) -> Result<Option<FfiFrame>, CameraFramesFfiError> {
            Ok(Some(FfiFrame { width: u32::MAX, height: u32::MAX, pixels: vec![0; 4] }))
        }
    }
    assert!(matches!(CameraFramesBridge::new(Arc::new(BadFrame)).next_frame(), Err(p::CameraFramesError::Refused(_))));
    assert!(matches!(employer_whatsapp_link("12; drop".into(), true), Err(FfiError::InvalidInput(_))));
    assert_eq!(employer_whatsapp_link("+9715551234".into(), true).expect("ok").as_deref(), Some("https://wa.me/9715551234"));
    assert!(matches!(driver_navigate_intent(900_000_001, 0, FfiPlatform::Android, true), Err(FfiError::InvalidInput(_))));
}

/// Each foreign-trait error type implements `From<UnexpectedUniFFICallbackError>`.
#[test]
fn ffi_inv_006() {
    fn conv<E: From<UnexpectedUniFFICallbackError> + std::fmt::Display>() -> String {
        E::from(UnexpectedUniFFICallbackError::new("lost")).to_string()
    }
    let all = [
        conv::<LocationSourceFfiError>(),
        conv::<MotionSensorSourceFfiError>(),
        conv::<ClockFfiError>(),
        conv::<SecureKeyStoreFfiError>(),
        conv::<NotifierFfiError>(),
        conv::<NetTransportFfiError>(),
        conv::<MediaCaptureFfiError>(),
        conv::<TelephonyFfiError>(),
        conv::<GeofenceSourceFfiError>(),
        conv::<ActivitySourceFfiError>(),
        conv::<WifiSourceFfiError>(),
        conv::<CameraFramesFfiError>(),
    ];
    assert_eq!(all.len(), 12);
    assert!(all.iter().all(|m| m.contains("lost")));
}
