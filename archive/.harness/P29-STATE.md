# P29 decision record: client technology (ADR-001)

Session d8b475e7, kind analyse

Form: product-timeline §6.5.8 decision record, used because the window was above 205 K: the hook read 234 K. The learner (P29) made every decision below from its learning record, `docs\learning\P29-learning-record.md`. Numbers "#n" are that record's resource rows; "H-n" are its "What I now hold" lines.

Inputs read:
- `docs\plan\briefs\P29-step2.md` §1-§8 (L1-70);
- `docs\plan\product-timeline.md` §3.0 (L67-93) and §6.5.4/§6.5.8 (L324-403);
- the orchestrator's step-2 message of 2026-12-05 with rulings UR-1 to UR-27.

Not read: the design papers' appendices A-D, the P12 review, and the domain maps. Requirement ids from them are therefore not traced here; the successor traces them. The step-2 brief's review steps are dropped (UR-12). No helper was started.

Paper: `C:\Users\User\OneDrive\Documents\My Driver\docs\architecture\adr\ADR-001-client-technology.md`. Prefix: `CLI-`.

## Decisions

**D1. One Rust core library, native shells.**
- Choice: all domain logic lives in one Rust workspace. That covers ledger and pay calculation (UR-18, UR-19), flags and evidence (UR-10), the trip and duty state machine, the driving-performance scoring pipeline (UR-22, method left to P38), the watchdog ranking (UR-23), local storage and compaction (A10), and the sync protocol. It is exposed to thin native shells: Kotlin with Jetpack Compose on Android (driver and employer apps) and Swift with SwiftUI on iOS (employer app) (A2, A11).
- Rejected:
  - (a) All-Rust UI: Dioxus 0.7 is a WebView by default and its native renderer is experimental (#20); Tauri 2 is a WebView (#19); Slint 1.19 uses Skia, needs NDK r30, and its mobile docs say nothing on accessibility (#18); egui 0.38 has no mobile guide, Android only through feature flags, and "heavy development" with breaking changes (#21). Every one of them still needs Kotlin or Swift plugins, or JNI/objc2, for the foreground service, sensors, camera and location (#19, #20, H-8). A WebView adds memory on 1-2 GB Go phones, where the PSS target is under 90 MB (#14, H-12; inferred).
  - (b) Flutter with flutter_rust_bridge (#24): it adds a second runtime and Dart, and each platform service still needs native plugins. It costs size and memory against X2.
  - (c) Kotlin Multiplatform over Rust: a third language layer with no gain once the logic is in Rust (inferred).
- Reason: X2 efficiency on low-cost phones (#14), direct use of the OS services the product needs (#12, #13, #9), and a mature path (#1, #8).
- UI is not built in this phase (X1). The shells' screens are consumers only.

**D2. The boundary is UniFFI (proc-macros, library mode, one pinned version).**
- Choice: generate Kotlin and Swift bindings with UniFFI (#1, #2). Pin one version for the crate and the generated code, because the RustBuffer format is internal and changes between versions (H-2).
- Rejected:
  - (a) BoltFFI (#22): faster by its own benchmarks, but young, with no stated stability or users. It is kept as the named fallback if measured boundary cost is too high (open risk OR-3).
  - (b) Hand-written JNI plus C/Swift glue (#3, #6): twice the glue to keep correct.
  - (c) Crux as a framework (#11): pre-1.0 with breaking changes, and it has moved to BoltFFI and Facet. Its pattern is adopted in D3, not its crates.
  - (d) swift-bridge (Swift only) and Diplomat (no Swift) (#23, #25).

**D3. Boundary shape: coarse, message-style, few crossings.** This follows JNI tips: "minimize marshalling ... call frequency" and the fewest threads touching JNI (#3, H-5). It is Crux-like (#11, H-1).
- The core exposes a small number of objects (`Core`, `Session`, `Store`). Calls are coarse: `handle(command)`, `query(view-id)`, and `ingest(batch)` for sensor and location samples, which are batched, never one call per sample.
- Results come back as view-state records. The shells hold no business logic.
- Platform services the core needs are UniFFI **foreign traits** implemented by each shell (#2): `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaStore` (capture and pick), `Telephony` (dial or WhatsApp intent, UR-26).
  - Every trait method returns `Result`.
  - Each error type implements `From<UnexpectedUniFFICallbackError>`; without it a foreign exception panics (#2, H-3).
  - Arguments are passed by value only.
  - No foreign/Rust reference cycles, because they leak (#2).

**D4. Networking: the transport is the shell's, the protocol is the core's.**
- The core builds and parses sync messages and owns the retry and backoff state. Bytes move through the `NetTransport` foreign trait: OkHttp/HttpURLConnection on Android, URLSession on iOS.
- Rejected: a Rust HTTP and TLS stack inside the core. It adds size (#7) and sits outside the OS network policy under Doze and standby (#12, #13).
- Inferred: the size gain is not measured (OR-4).

**D5. Threading and async.**
- Core objects are `Send+Sync` with interior locking (#1).
- The API is synchronous and coarse. The shells call it off the main thread (Kotlin coroutines on Dispatchers.IO, Swift Task), because both guides want the main thread free (#8, #9).
- No Tokio runtime in the core (size; UniFFI async has no cancellation, #1).
- Any thread the core starts that calls back into Kotlin is attached to the JVM once and permanently, or JNA pays attach and detach on every call (#1, H-3).

**D6. Android background model for the driver app (UR-22, UR-25, A7, UR-8).**
- While on duty, the app runs one foreground service of type `location`. This needs FOREGROUND_SERVICE plus FOREGROUND_SERVICE_LOCATION, fine location, and ACCESS_BACKGROUND_LOCATION through the Android 11+ settings-page flow with a rationale screen (#12, #13, H-10, H-11).
- The service is started from a visible activity or from a notification action. Since API 31 a background start is banned, and since API 34 a location FGS created in the background throws without background location (#12).
- Location and motion samples (UR-22 accelerometer and gyroscope; method left to P38) are collected inside that same service and handed to the core in batches.
- Not dataSync: dataSync has a 6 h per 24 h limit on Android 15+ (#13).
- WorkManager is used only for deferrable upload and compaction work, with network constraints. WorkManager does not run in Doze (#12).
- No Google push (A7): the server cannot wake the driver app. Live data flows outward from the running service only (UR-25).
- Holding background location exempts the app from the Restricted standby bucket (#13).
- No driver pause control (UR-8). UR-9 removes privacy limits on this.

**D7. Employer app (Android and iOS) background model.**
- "Find my driver" (UR-25) runs with the owner's app in the foreground: the owner's own location and heading (CLLocationUpdate / FusedLocation plus compass) against the driver position relayed by our server.
- Watchdog notifications (UR-23) while the employer app is not running: without Google push or APNs, iOS has no reliable way to wake the app. BGAppRefreshTask timing is not guaranteed (#9, H-13).
- Decision: notifications are delivered by polling when the app is opened, plus best-effort background refresh. The push trade-off is ADR-005's (P33), and this ADR assumes its outcome: "Assumes ADR-005 allows APNs/FCM data messages for the employer app if timely watchdog alerts are required; if not: watchdog alerts are only as fresh as the last app open or background refresh."

**D8. Capture and documents (UR-18, UR-20, face checks).**
- The shells capture or pick through OS facilities: CameraX or the system camera, the Android Photo Picker or the Storage Access Framework for PDFs; on iOS, PHPicker and UIDocumentPicker.
- Bytes go into the core through `MediaStore`. The core hashes, compresses and stores them and links them to the ledger record (receipt handshake UR-18; NIC, licence and selfie UR-20).
- No Google ML or cloud APIs (UR-1, A7). The face-match engine is P24's decision; this ADR only promises a native hosting slot (D3 trait or a separate on-device model call).

**D9. Packaging and build.**
- One Rust workspace with a single FFI crate that builds one library per platform (one `cdylib` for Android, one `staticlib` for iOS). Every core crate links into it, so std is not duplicated (inferred; Mozilla's single-library method was a learning gap, OR-6).
- Android:
  - cargo-ndk → `jniLibs` for arm64-v8a and armeabi-v7a (low-cost 32-bit phones); x86_64 for the emulator only (#3, #4, #5).
  - NDK r28 or later and AGP 8.5.1 or later for the 16 KB rule, which blocks Play updates from 1 Feb 2027. A CI check runs `llvm-objdump -p` for `align 2**14` and `zipalign -c -P 16` (#3, H-7).
  - Uncompressed `.so` (`useLegacyPackaging=false`), an AAB with ABI splits, R8 and resource shrinking (#14, #15).
- iOS: aarch64-apple-ios plus a sim staticlib → `xcodebuild -create-xcframework -library ... -headers ...`, with no lipo of device and simulator together, wrapped as a local Swift package (#4, #10).
- Release profile: `lto`, `codegen-units=1`, `strip`, and `opt-level` "s" or "z", picked by measurement (#7).
  - `panic` stays **unwind**: UniFFI and jni catch panics at the boundary, and `abort` would turn every core panic into a process kill (H-5).
- Native library loaded lazily, off the main thread, after the first frame (#14, inferred).

**D10. Budgets the client is held to (X2, A3 low-cost own phones).**
- Driver app on a Go-class phone: on-device size under 40 MB, PSS under 90 MB, cold start under 5 s (#14).
- The Play vitals "excessive" lines are 5 s cold, 2 s warm and 1.5 s hot (#14).
- Native heap counts in PSS (#14). These are targets, not measurements (OR-1).

**D11. Release toolchain.**
- Android: Play App Signing. Google holds the app key; we hold the upload key in `keystore.properties` outside git. AAB through Gradle `bundleRelease` (#15).
- iOS: archive → TestFlight → App Review with automatic signing (#16).
- fastlane lanes for both (#17).
- iOS builds need a macOS host (#4, #10) (OR-7).

**D12. Two Android apps or one.**
- Decision as A2 states it: a driver app and an employer app. Two Android application modules share one Kotlin shell library and the same core `.aar`. The employer side is also a Swift app.
- Proposal P-1 below offers one role-switched Android app.

## Requirements in outline (CLI-)

- CLI-1 (R1): the core is one Rust library exposing coarse calls and foreign-trait platform services through pinned UniFFI (D1-D3).
- CLI-2 (R1): the driver app's on-duty foreground service of type `location` carries location and motion sampling, batched into the core (D6; UR-22, UR-25).
- CLI-3 (R1): background-location permission flow with a rationale and the Android 11+ settings page; the app stays usable if it is declined (#13).
- CLI-4 (R1): no Google Maps cloud APIs and no Google ML in the client; OS location and sensors only (UR-1, A7).
- CLI-5 (R1): sync transport through the shell's HTTP stack; protocol, queue and backoff in the core (D4).
- CLI-6 (R1): capture and pick of photos and PDFs into the core's media store for receipts, NIC, licence and selfie (D8; UR-18, UR-20).
- CLI-7 (R1): one-tap call and WhatsApp through the OS intents and URL schemes (UR-26).
- CLI-8 (R1): find-my-driver guidance on the employer app (direction and distance, compass) from the relayed driver position (UR-25).
- CLI-9 (R1): watchdog notification delivery as decided in D7, pending ADR-005.
- CLI-10 (R1): 16 KB-aligned native libraries, checked in CI (D9).
- CLI-11 (R1): size, memory and start-up budgets of D10, measured on a low-cost device before release.
- CLI-12 (R1): panics never cross the FFI; foreign-trait errors are typed; unexpected errors map to a core error (D3, D9).
- CLI-13 (R1): Urdu and English strings are handled by the shells; the core carries message keys, not text (A1; inferred).
- CLI-14 (later): a gateway payment SDK slot and in-app calling or chat slots behind the same foreign-trait pattern (UR-18, UR-26, UR-27: keep room).
- CLI-15 (later): an in-car hardware source as another `LocationSource` / `MotionSensorSource` implementation (A4).

## Open risks

- OR-1: No measured size, PSS, start-up or battery figures exist for a Rust core plus native shell on low-cost phones (learning gap). Every D10 budget is to be measured in the build or field test (DOC §6 L157).
- OR-2: The battery cost of an all-shift location FGS plus motion sampling on Go phones is not studied (the power page failed). OEM battery killers are not studied either.
- OR-3: UniFFI boundary cost for high-rate sensor batches is unmeasured. BoltFFI is the fallback, and its benchmarks are its own.
- OR-4: Shell-owned networking versus a Rust HTTP stack: the size and behaviour difference is inferred, not measured.
- OR-5: Whether motion sensors at the rate P38 needs require HIGH_SAMPLING_RATE_SENSORS, or a `health` FGS type alongside `location`. Not studied.
- OR-6: Mozilla's single combined library method ("megazord") was not read (fetch failed). D9's single-library choice is inferred.
- OR-7: iOS builds, signing and TestFlight need macOS and an Apple Developer account. The user's machine is Windows.
- OR-8: Watchdog timeliness on iOS without APNs (D7) depends on ADR-005.
- OR-9: Play policy acceptance of background location for a monitoring app (A12) and the FGS type declarations in the Play Console. Legal and policy risk, medium certainty.
- OR-10: The iOS background-location rules beyond the session API (significant-change, visits) were not studied. The employer iOS app is assumed foreground-only for location.
- OR-11: Makepad and areweguiyet were not read. All-Rust UI is rejected on the toolkits that were read.
- OR-12: The design papers (appendix A ids) and the P12 findings were not read in this step. The successor must check every CLI- line against them and report conflicts in its closing message.

## Proposals (X3)

- P-1: one Android app with a role chosen at sign-up (driver or owner) instead of two apps. One build, one Play listing and one signing flow; the employer's iPhone app stays separate. It changes A2's two-app reading, so it is put to the user, not applied.
- P-2: allow push (FCM/APNs) data-only messages for the employer app only, to make UR-23 watchdog alerts timely. The driver app stays push-free. This is for ADR-005 and the user (A7 allows it if skipping costs more).

## Journal (decisions / ruled out / corrections)

- Decision-record form chosen at 234 K (hook reading).
- Ruled out: all-Rust UI, Flutter, KMP, Crux crates, raw JNI, BoltFFI as primary, Tokio in the core, `panic=abort`, dataSync FGS for tracking.
- Correction: none.

## Next step

A successor writes `docs\architecture\adr\ADR-001-client-technology.md` from this file and changes no decision. It traces the CLI- lines to the design papers' appendix A ids and lists any conflict in its closing message.
