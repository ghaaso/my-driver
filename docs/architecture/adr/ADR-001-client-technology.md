Deliverable: docs\architecture\adr\ADR-001-client-technology.md

# ADR-001: Client technology

## 0. Provenance of this ADR

- Every decision below was made by session P29 (kind analyse, session d8b475e7) from its learning record and is written up here unchanged. The record is `archive\.harness\P29-STATE.md` (cited as `ST:line`). The writer of this ADR is a successor (kind build) with no learned state; it decided nothing.
- Two rulings of the orchestrator on P29's proposals are recorded, as given: P-1 ACCEPTED (one Android app; the user picks driver or owner at sign-up) and P-2 sent to ADR-005 (P33 decides). P-1 amends D12; the amendment is marked where it applies.
- "#n" and "H-n" are rows and holding lines of `docs\learning\P29-learning-record.md`, carried from the state file. The writer did not open that record, so those numbers are unchecked here.
- The traces to the design papers' appendix A ids (section 8), to the P12 findings and to the user's rulings were done by the writer from the sources it read (listed in section 13). Where `docs\product\DEFINITION.md` (cited `DEF:line`) amends a paper's requirement, the amended text is the one cited.
- Marks: **verified** (read in a source in this run), **web** (from the learning record, not re-fetched), **inferred**. Device behaviour is an open risk, never a conclusion (`docs\orchestration\ORCHESTRATION.md` section 6, "Code yields candidates; device evidence yields conclusions").

## 1. Status

Proposed by P29 (decision record `archive\.harness\P29-STATE.md`, session d8b475e7). Written up by a successor on 2026-12-05. Amended by the orchestrator's ruling P-1 (D12). Not reviewed (the user's ruling UR-12: no review sessions). Number: ADR-001. Requirement prefix `CLI-`.

## 2. Context

The problem: choose the client technology for a driver app on Android and an employer app on Android and iPhone, with a Rust core, no UI built in this phase, and efficiency first.

Sources of the problem (verified):
- A2: "Driver app: Android. Employer app: Android **and** iPhone." (`docs\plan\product-timeline.md:78`).
- A3: the driver's own phone only (`product-timeline.md:79`). A4: no device in the car now, room left for hardware later (`:80`).
- A7: data lives on the phones; no big servers; 10,000 to 30,000 users; no third-party cloud APIs; Google push and Play Integrity skipped if possible, acceptable only where skipping costs more and the architects show the trade-off (`:83`).
- A11: "The architects choose the app technology; the core is Rust." (`:87`). The product statement says "built in Rust with little dependence on cloud APIs" (`:17`).
- A12: Google Play, declared as a monitoring app; direct download only as a fallback (`:88`).
- X1: machinery only, no UI built or designed (`:91`). X2: efficiency first (`:92`). X3: improvements are proposals (`:93`).
- The user's rulings UR-1 to UR-27 (`.harness\ORCHESTRATOR-STATE.md:17-38`). Those that bear on the client:
  - UR-1: the phone's own location services are allowed, Google Maps cloud APIs are not.
  - UR-8: no driver location pause. UR-9: no privacy limits.
  - UR-10: every flag goes to the employer.
  - UR-15: our server may fetch Google's public revoked-keys list daily (a server action, not a client one).
  - UR-18: no gateway in R1; bank or wallet receipt handshake, cash acknowledgement. UR-19: advances and loans ledger. UR-20: onboarding asks photos, NIC, licence, selfie.
  - UR-22: driving performance from phone sensors (method left to ADR-008, P38). UR-23: owner watchdog notifications, ranked. UR-24: traffic alerts from public sources via our server. UR-25: find my driver. UR-26: one-tap call and WhatsApp through the phone's apps. UR-27: driver profiles not in R1, keep room.
  - UR-16: the architecture is split for the most parallel building (relevant to D9 and the crate layout).
- Target devices: low-cost phones, including Go-class phones with 1-2 GB of memory (D10; #14, web).

## 3. Options considered

Each option is costed against X2 (efficiency on low-cost phones). Evidence is the record numbers of the state file; none was re-fetched (web).

| Option | Evidence | Cost against X2 | Outcome |
|---|---|---|---|
| A. One Rust core, native shells (Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS), bound with UniFFI | #1, #2, #3, #8, #9, #12, #13; H-1 to H-5 | smallest runtime: no WebView, no second language runtime; direct use of the foreground service, sensors, camera, location | **chosen (D1)** |
| B. All-Rust UI (Dioxus 0.7, Tauri 2, Slint 1.19, egui 0.38) | #18 to #21; H-8 | Dioxus is a WebView by default, its native renderer is experimental (#20); Tauri 2 is a WebView (#19); Slint uses Skia, needs NDK r30, mobile docs silent on accessibility (#18); egui 0.38 has no mobile guide and breaking changes (#21). All still need Kotlin or Swift or JNI/objc2 for the foreground service, sensors, camera and location. A WebView adds memory on 1-2 GB phones against a 90 MB PSS target (#14, H-12; inferred) | rejected |
| C. Flutter with flutter_rust_bridge | #24 | a second runtime and Dart; each platform service still needs native plugins; costs size and memory | rejected |
| D. Kotlin Multiplatform over a Rust core | inferred | a third language layer with no gain once the logic is in Rust | rejected |

Boundary options (D2):

| Option | Evidence | Outcome |
|---|---|---|
| UniFFI, proc-macros, library mode, one pinned version | #1, #2; H-2 | **chosen** |
| BoltFFI | #22 | faster by its own benchmarks; young, no stated stability or users. Named fallback if measured boundary cost is too high (OR-3) |
| Hand-written JNI plus C/Swift glue | #3, #6 | twice the glue to keep correct; rejected |
| Crux as a framework | #11 | pre-1.0 with breaking changes; it moved to BoltFFI and Facet. Its pattern is adopted in D3, not its crates; rejected |
| swift-bridge (Swift only), Diplomat (no Swift) | #23, #25 | rejected |

## 4. Decision

**D1. One Rust core library, native shells.**
- All domain logic lives in one Rust workspace: ledger and pay calculation (UR-18, UR-19), flags and evidence (UR-10), the trip and duty state machine, the driving-performance scoring pipeline (UR-22; method left to P38), the watchdog ranking (UR-23), local storage and compaction (A10), and the sync protocol.
- It is exposed to thin native shells: Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS (employer app) (A2, A11).
- Reason: X2 efficiency on low-cost phones (#14), direct use of the OS services the product needs (#12, #13, #9), and a mature path (#1, #8).
- UI is not built in this phase (X1). The shells' screens are consumers only.

**D2. The boundary is UniFFI** (proc-macros, library mode, one pinned version). Generate Kotlin and Swift bindings (#1, #2). Pin one version for the crate and the generated code, because the RustBuffer format is internal and changes between versions (H-2).

**D3. Boundary shape: coarse, message-style, few crossings** (JNI tips: "minimize marshalling ... call frequency" and the fewest threads touching JNI, #3, H-5; Crux-like, #11, H-1).
- The core exposes a small number of objects (`Core`, `Session`, `Store`). Calls are coarse: `handle(command)`, `query(view-id)`, and `ingest(batch)` for sensor and location samples, which are batched, never one call per sample.
- Results come back as view-state records. The shells hold no business logic.
- Platform services the core needs are UniFFI foreign traits implemented by each shell (#2): `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaCapture` (capture and pick; renamed from `MediaStore` by ruling OR-6, 2026-12-05 20:30-20:32, because `MediaStore` is the storage port of AD-8 in ADR-009), `Telephony` (dial or WhatsApp intent, UR-26).
  - **Orchestrator's ruling (conflicts 1 and 3), added to the list:** `GeofenceSource` (MOV-019), `ActivitySource` (activity-recognition transitions, MOV-008), `WifiSource` (connected BSSID, MOV-001, MOV-021, INT-22), and `CameraFrames` (live frames from the in-app CameraX pipeline for face checks, FACE-04, FACE-06). The frame trait delivers frames in bounded batches to a core call; the core never receives one call per frame without a batch. The trait count is now twelve (see Consequences).
  - Every trait method returns `Result`.
  - Each error type implements `From<UnexpectedUniFFICallbackError>`; without it a foreign exception panics (#2, H-3).
  - Arguments are passed by value only.
  - No foreign/Rust reference cycles, because they leak (#2).

**D4. Networking: the transport is the shell's, the protocol is the core's.**
- The core builds and parses sync messages and owns the retry and backoff state. Bytes move through the `NetTransport` foreign trait: OkHttp or HttpURLConnection on Android, URLSession on iOS.
- Rejected: a Rust HTTP and TLS stack inside the core. It adds size (#7) and sits outside the OS network policy under Doze and standby (#12, #13).
- Inferred: the size gain is not measured (OR-4).

**D5. Threading and async.**
- Core objects are `Send+Sync` with interior locking (#1).
- The API is synchronous and coarse. The shells call it off the main thread (Kotlin coroutines on Dispatchers.IO, Swift Task), because both platform guides want the main thread free (#8, #9).
- No Tokio runtime in the core (size; UniFFI async has no cancellation, #1).
- Any thread the core starts that calls back into Kotlin is attached to the JVM once and permanently, or JNA pays attach and detach on every call (#1, H-3).

**D6. Android background model for the driver app** (UR-22, UR-25, A7, UR-8).
- While on duty, the app runs one foreground service of type `location`. It needs FOREGROUND_SERVICE plus FOREGROUND_SERVICE_LOCATION, fine location, and ACCESS_BACKGROUND_LOCATION through the Android 11+ settings-page flow with a rationale screen (#12, #13, H-10, H-11).
- The service is started from a visible activity or from a notification action. Since API 31 a background start is banned, and since API 34 a location FGS created in the background throws without background location (#12).
- Location and motion samples (UR-22; accelerometer only, at 50 Hz: no gyroscope and no magnetometer, ruled OR-5 as ADR-008 D2 decides; formerly "accelerometer and gyroscope") are collected inside that same service and handed to the core in batches.
- Not dataSync: dataSync has a 6 h per 24 h limit on Android 15+ (#13).
- WorkManager is used only for deferrable upload and compaction work, with network constraints. WorkManager does not run in Doze (#12).
- No Google push (A7): the server cannot wake the driver app. Live data flows outward from the running service only (UR-25).
- Holding background location exempts the app from the Restricted standby bucket (#13).
- No driver pause control (UR-8). UR-9 removes privacy limits on this.

**D7. Employer app (Android and iOS) background model.**
- "Find my driver" (UR-25) runs with the owner's app in the foreground: the owner's own location and heading (CLLocationUpdate or FusedLocation plus compass) against the driver position relayed by our server.
- Watchdog notifications (UR-23) while the employer app is not running: without Google push or APNs, iOS has no reliable way to wake the app. BGAppRefreshTask timing is not guaranteed (#9, H-13).
- Decision: notifications are delivered by polling when the app is opened, plus best-effort background refresh. The push trade-off is ADR-005's (P33), and this ADR assumes its outcome: "Assumes ADR-005 allows APNs/FCM data messages for the employer app if timely watchdog alerts are required; if not: watchdog alerts are only as fresh as the last app open or background refresh."

**D8. Capture and documents** (UR-18, UR-20, face checks).
- The shells capture or pick through OS facilities: CameraX or the system camera, the Android Photo Picker or the Storage Access Framework for PDFs; on iOS, PHPicker and UIDocumentPicker. (P29's text.)
- **Orchestrator's ruling (conflict 1), replaces the line above where it differs:**
  - Evidence photos (fuel, workflow, face checks) use the in-app camera (CameraX) only, and a gallery import is refused (FUEL-001, WF-26, FACE-13). Face checks get live frames through CameraX (FACE-04, FACE-06) via the `CameraFrames` trait of D3.
  - Payment receipts (UR-18) and onboarding documents (UR-20) may come from the camera, the gallery, a PDF or the share sheet (Photo Picker, Storage Access Framework and the share intent on Android; PHPicker, UIDocumentPicker and the share extension on iOS).
- Bytes go into the core through `MediaCapture` (formerly `MediaStore`, OR-6). The core hashes, compresses and stores them and links them to the ledger record (receipt handshake UR-18; NIC, licence and selfie UR-20).
- No Google ML or cloud APIs (UR-1, A7). The face-match engine is P24's decision; this ADR only promises a native hosting slot (a D3 trait or a separate on-device model call).

**D9. Packaging and build.**
- One Rust workspace with a single FFI crate that builds one library per platform (one `cdylib` for Android, one `staticlib` for iOS). Every core crate links into it, so std is not duplicated (inferred; Mozilla's single-library method was a learning gap, OR-6).
- Android:
  - cargo-ndk to `jniLibs` for arm64-v8a and armeabi-v7a (low-cost 32-bit phones); x86_64 for the emulator only (#3, #4, #5).
  - NDK r28 or later and AGP 8.5.1 or later for the 16 KB rule, which blocks Play updates from 1 Feb 2027. A CI check runs `llvm-objdump -p` for `align 2**14` and `zipalign -c -P 16` (#3, H-7).
  - Uncompressed `.so` (`useLegacyPackaging=false`), an AAB with ABI splits, R8 and resource shrinking (#14, #15).
- iOS: aarch64-apple-ios plus a simulator staticlib, combined with `xcodebuild -create-xcframework -library ... -headers ...` (no lipo of device and simulator together), wrapped as a local Swift package (#4, #10).
- Release profile: `lto`, `codegen-units=1`, `strip`, and `opt-level` "s" or "z", picked by measurement (#7).
  - `panic` stays **unwind**: UniFFI and jni catch panics at the boundary, and `abort` would turn every core panic into a process kill (H-5).
- Native library loaded lazily, off the main thread, after the first frame (#14, inferred).

**D10. Budgets the client is held to** (X2, A3 low-cost own phones).
- Driver app on a Go-class phone: on-device size under 40 MB, PSS under 90 MB, cold start under 5 s (#14).
- **Orchestrator's ruling (conflict 5):** the 40 MB line applies to the base install. The face model and the map tiles download after install, on first use. P09 measures all three figures (base install, face model, map tiles); see OR-15.
- The Play vitals "excessive" lines are 5 s cold, 2 s warm and 1.5 s hot (#14).
- Native heap counts in PSS (#14). These are targets, not measurements (OR-1).

**D11. Release toolchain.**
- Android: Play App Signing. Google holds the app key; we hold the upload key in `keystore.properties` outside git. AAB through Gradle `bundleRelease` (#15).
- iOS: archive, TestFlight, App Review with automatic signing (#16).
- fastlane lanes for both (#17).
- iOS builds need a macOS host (#4, #10) (OR-7).

**D12. Number of Android apps (P29's text, then the ruling).**
- P29 decided as A2 reads: a driver app and an employer app. Two Android application modules share one Kotlin shell library and the same core `.aar`. The employer side is also a Swift app.
- **Ruling P-1 (orchestrator): ACCEPTED.** There is **one Android app**; the user picks driver or owner at sign-up. One build, one Play listing, one signing flow (P-1 as proposed, `ST:136`). The employer's iPhone app stays separate. This replaces the two-module reading above; it changes A2's reading of two Android apps (see Conflicts found, item 4).

## 5. Consequences

Stated by P29 (verified in the state file), unless marked as the writer's note.
- All business logic is written once in Rust and tested once; the shells are thin, so the three UIs (Android driver and owner role, iOS employer) share one behaviour.
- The Android and iOS shells must implement twelve foreign traits (D3; eight from P29, four added by the orchestrator's ruling), each with typed errors; every shell bug in those traits is a boundary bug, not a UI bug.
- No WebView and no second runtime: the memory and size cost is the Rust library plus the shell (target in D10, not yet measured, OR-1).
- UniFFI pins the Rust and shell code to one version: upgrades are done together (H-2).
- The driver app cannot be woken by the server (D6); live data and sampling exist only while the on-duty service runs. The employer app on iOS has no reliable background wake (D7, OR-8, OR-10).
- iOS builds need a macOS host and an Apple Developer account; the user's machine is Windows (D11, OR-7).
- From 1 Feb 2027 the Android build must be 16 KB aligned (D9, CLI-10).
- Writer's note (inferred, not a P29 decision): with P-1, one Android package carries both the driver role (foreground location service, permissions) and the owner role; the Play monitoring-app listing (PRV-021, A12), the signing-certificate pin (INT-14) and the 40 MB size line (D10) then apply to one package. This is carried as open risk OR-13.

## 6. Requirements in outline (`CLI-`)

All verified in `ST:103-117`.

- CLI-1 (R1): the core is one Rust library exposing coarse calls and foreign-trait platform services through pinned UniFFI (D1-D3).
- CLI-2 (R1): the driver app's on-duty foreground service of type `location` carries location and motion sampling, batched into the core (D6; UR-22, UR-25).
- CLI-3 (R1): background-location permission flow with a rationale and the Android 11+ settings page; the app stays usable if it is declined (#13).
- CLI-4 (R1): no Google Maps cloud APIs and no Google ML in the client; OS location and sensors only (UR-1, A7). **Orchestrator's ruling (conflict 3):** Google Play services location and activity libraries are allowed; UR-1 forbids only Google Maps cloud APIs.
- CLI-5 (R1): sync transport through the shell's HTTP stack; protocol, queue and backoff in the core (D4).
- CLI-6 (R1): capture and pick of photos and PDFs into the core's media store for receipts, NIC, licence and selfie (D8; UR-18, UR-20).
- CLI-7 (R1): one-tap call and WhatsApp through the OS intents and URL schemes (UR-26).
- CLI-8 (R1): find-my-driver guidance on the employer app (direction and distance, compass) from the relayed driver position (UR-25).
- CLI-9 (R1): watchdog notification delivery as decided in D7, pending ADR-005.
- CLI-10 (R1): 16 KB-aligned native libraries, checked in CI (D9).
- CLI-11 (R1): size, memory and start-up budgets of D10, measured on a low-cost device before release.
- CLI-12 (R1): panics never cross the FFI; foreign-trait errors are typed; unexpected errors map to a core error (D3, D9).
- CLI-13 (R1): Urdu and English strings are handled by the shells; the core carries message keys, not text (A1; inferred). **Orchestrator's ruling (conflict 2):** the core holds the immutable bilingual text bundles wherever a requirement hashes or freezes text (FUEL-012, PRV-004, WF-33); everywhere else it uses message keys.
- CLI-14 (later): a gateway payment SDK slot and in-app calling or chat slots behind the same foreign-trait pattern (UR-18, UR-26, UR-27: keep room).
- CLI-15 (later): an in-car hardware source as another `LocationSource` / `MotionSensorSource` implementation (A4).
- CLI-16 (R1; **added by the orchestrator's ruling**): the driver app receives traffic alerts (UR-24) over its duty-time sync connection, with no push.

## 7. Dependencies on other ADRs

Numbers per `docs\plan\product-timeline.md:177-184` and the orchestrator's state (`ORCHESTRATOR-STATE.md:46,58`). All are assumptions until those ADRs exist.
- ADR-005 (notifications, P33): D7 and CLI-9. P-2 (data-only APNs/FCM messages for the employer app only) is routed there. Assumes ADR-005 allows APNs/FCM data messages for the employer app if timely watchdog alerts are required; if not, watchdog alerts are only as fresh as the last app open or background refresh. The papers also take notification delivery to ADR-005 (`PAY-LEDGER.md:219`, `REWARDS.md:218`, `FACE-CHECKS.md:274`).
- ADR-002 (local-first data, P30): the core's `Store`, local storage, compaction and the sync protocol (D1, D3, D4) follow its record formats and replication rules. Assumes ADR-002 fits the D3 boundary (coarse calls); if not, the `Store` object's calls change, not the decision.
- ADR-003 (offline maps, P31): map data and tiles for the owner's guidance (CLI-8), traffic alerts (UR-24) and speed limits (UR-22). Not covered by a CLI line (see Conflicts found, notes).
- ADR-004 (small server, P32): the relay, the sync endpoint and the archive (UR-8) behind `NetTransport`.
- ADR-006 (money movement, P34): D1's ledger and the payment slot of CLI-14 (UR-14: no payments partner in R1; payments are recorded).
- ADR-007 (identity and keys, P35): `SecureKeyStore` (hardware-backed attested keys, INT-01; template encryption, FACE-07; device signatures, PAY-020) and the per-household keys (PRV-001).
- ADR-008 (driving telematics, P38): the sensor method, rates and thresholds behind `MotionSensorSource` and D6 (OR-5).
- P36 (architecture) integrates this ADR.

## 8. Requirements served (design papers' appendix A ids)

The CLI lines serve and constrain these ids. P29 read no appendix; the trace below is the writer's, from appendix A of each paper (and `DEF` where it amends them). "none" means no appendix A id says it; the line rests on a user ruling or a platform fact.

| CLI | Appendix A ids and user rulings it serves or must satisfy | Source lines |
|---|---|---|
| CLI-1 | The Rust core as the home of the rules: PAY-001 to PAY-005, PAY-026 to PAY-028 (pay book, chain); INT-02 (attestation verifier in the Rust core, run in the employer app, which on iPhone needs D1; INT-02 assumption D-4 holds under D1); INT-12 and INT-21 (one flag engine and one geofence-verdict implementation in Rust); INT-06 (signed hash chain); FUEL-001, FUEL-005 (core records and computes); MOV-014 (one trip-state authority on the phone); WF-22; RWD-09 scoring on the phone; UR-19, UR-22 | `PAY-LEDGER.md:161-165,186-188`; `INTEGRITY.md:182,186,192,201,250`; `FUEL-MILEAGE.md:285,289`; `LOCATION-PRESENCE.md:203`; `WORKFLOW.md:131`; `REWARDS.md:177` |
| CLI-2 | MOV-004, MOV-005 (location-type foreground service started from the driver's tap while visible), MOV-006, MOV-007 (sampler cadence), MOV-008 (Activity Recognition), MOV-019 (geofences registered while on duty), MOV-037; INT-11 (raw signals and GNSS measurements per fix); FUEL-025 (sampler for the whole shift); PRV-008 (persistent notification); UR-22, UR-25. P12: B-LOC-1 CLOSED (`P12:152`) | `LOCATION-PRESENCE.md:193-197,208,226`; `INTEGRITY.md:191`; `FUEL-MILEAGE.md:309`; `PRIVACY.md:263`; `DEF:169-173` |
| CLI-3 | MOV-039 and MOV-040 (permission order; battery exemption last; never blocks); `DEF:189` amends MOV-039: "background location is requested only if the architecture uses it to restart the sampler", so D6 is the architecture's use; OBJ-3 (restart after a kill needs background location); PRV-021 (Play monitoring package, kept under A12), PRV-022 (coarse first) is out under UR-9 (`DEF:102`). P12: OR-3 (`P12:122`) is settled by `DEF:69,189` and D6. | `LOCATION-PRESENCE.md:228-229,313`; `PRIVACY.md:276-277`; `DEF:69,102,189`; `P12-design-review-all.md:122` |
| CLI-4 | MOV-046 and MOV-038 (no Google Maps cloud API; tiles self-hosted or bundled); UR-1 (`DEF:61`); FACE-04 (no ML Kit); INT-01 and INT-C-1 (key attestation, Play Integrity not used); FACE-17 (later). P12: OR-4 (`P12:123`) A7 and Google services. See Conflicts found, item 3 on the words "OS location and sensors only". | `LOCATION-PRESENCE.md:227,235,259-261`; `FACE-CHECKS.md:229,242`; `INTEGRITY.md:181,235`; `DEF:61,196,203` |
| CLI-5 | MOV-035 (live position through the product's own relay only while on duty); INT-07, INT-09 (heads and anchors to the relay); PAY-005, PAY-006 (client-made ids, replicas merge by union of ids); WF-02 (replay changes nothing); FUEL-016 (replicated log); PAY-012 and `PAY-LEDGER.md:218` (sync without a third-party API) | `LOCATION-PRESENCE.md:224`; `INTEGRITY.md:187,189`; `PAY-LEDGER.md:165-166`; `WORKFLOW.md:111`; `FUEL-MILEAGE.md:300` |
| CLI-6 | FUEL-001, FUEL-028 (photo bytes checked, hashed at capture); WF-25, WF-26 (photo steps, camera-only); FACE-01 to FACE-03 (enrolment capture), FACE-12 (evidence photo), FACE-20; UR-18 (receipt into the app), UR-20 (photos, NIC, licence, selfie). See Conflicts found, item 1 (camera). | `FUEL-MILEAGE.md:285,312`; `WORKFLOW.md:134-135`; `FACE-CHECKS.md:226-228,237,245`; `DEF:256,353` |
| CLI-7 | none in appendix A; UR-26. PRV-009 (no access to contacts, microphone or other apps) is met by an intent that needs none (inferred). | `PRIVACY.md:264`; `ORCHESTRATOR-STATE.md:37` |
| CLI-8 | MOV-035 (relay of the driver's live position), MOV-026 (employer place map, screen named only); UR-25; no appendix A id asks for compass guidance | `LOCATION-PRESENCE.md:224,215`; `ORCHESTRATOR-STATE.md:36` |
| CLI-9 | PAY-012 and FUEL-014 (the driver is notified on a confirmed deduction), WF-33 (flag reaches the employer with a confirm prompt), RWD-09 (device-generated notifications), MOV-016 and MOV-041 (local notifications); UR-23. P12: OR-4; product-timeline 6.5.7 (open risk R-2: "ledger marks Google push 'do not port' before ADR-005") | `PAY-LEDGER.md:172`; `FUEL-MILEAGE.md:298`; `WORKFLOW.md:142`; `REWARDS.md:177,218`; `LOCATION-PRESENCE.md:205,230`; `product-timeline.md:357` |
| CLI-10 | none; the Play 16 KB rule (#3, H-7). | `ST:79` |
| CLI-11 | none as a requirement; FACE-14 (model bundle about 15 MB, decision under 1 s, target); device-evidence risks LOCATION R-1 (battery), R-6 (Go phones), INTEGRITY R-13, FACE R-2 | `FACE-CHECKS.md:239,298`; `LOCATION-PRESENCE.md:288,293`; `INTEGRITY.md:268` |
| CLI-12 | none; supports INT-24 only in spirit (no check blocks a field action). | `INTEGRITY.md:204` |
| CLI-13 | A1 (English primary, Urdu available); RWD-09 (template keys with parameters, generated on the device); PRV-004 and FUEL-012 and WF-33 carry text in both languages. See Conflicts found, item 2. | `product-timeline.md:77`; `REWARDS.md:177`; `PRIVACY.md:259`; `FUEL-MILEAGE.md:296`; `WORKFLOW.md:142` |
| CLI-14 | PAY-016, PAY-017 (payout interface, wallet), FACE-17 (later), INT-19 (later); UR-14, UR-18, UR-26, UR-27 | `PAY-LEDGER.md:176-177`; `FACE-CHECKS.md:242`; `INTEGRITY.md:199` |
| CLI-15 | INT-18 (hardware in the car as an attested signer, later), FUEL-021 (OBD-II source adapter, later); A4 | `INTEGRITY.md:198`; `FUEL-MILEAGE.md:305`; `product-timeline.md:80` |

## 9. Open risks

Device claims are open risks for the build or field test, never conclusions. Taken from `ST:121-132` unchanged (OR-1 to OR-12; OR-12 is closed by this trace, see below), plus OR-13 and OR-14 added by the writer from the trace, marked as such.

- OR-1: No measured size, PSS, start-up or battery figures exist for a Rust core plus native shell on low-cost phones (learning gap). Every D10 budget is to be measured in the build or field test (DOC section 6 L157).
- OR-2: The battery cost of an all-shift location FGS plus motion sampling on Go phones is not studied (the power page failed). OEM battery killers are not studied either. Related: `LOCATION-PRESENCE.md:288-289` (R-1, R-2).
- OR-3: UniFFI boundary cost for high-rate sensor batches is unmeasured. BoltFFI is the fallback, and its benchmarks are its own.
- OR-4: Shell-owned networking versus a Rust HTTP stack: the size and behaviour difference is inferred, not measured.
- OR-5: Whether motion sensors at the rate P38 needs require HIGH_SAMPLING_RATE_SENSORS, or a `health` FGS type alongside `location`. Not studied.
- OR-6: Mozilla's single combined library method ("megazord") was not read (fetch failed). D9's single-library choice is inferred.
- OR-7: iOS builds, signing and TestFlight need macOS and an Apple Developer account. The user's machine is Windows.
- OR-8: Watchdog timeliness on iOS without APNs (D7) depends on ADR-005.
- OR-9: Play policy acceptance of background location for a monitoring app (A12) and the FGS type declarations in the Play Console. Legal and policy risk, medium certainty. Related: `PRIVACY.md:352` (L-3, medium), `LOCATION-PRESENCE.md:294` (R-7).
- OR-10: The iOS background-location rules beyond the session API (significant-change, visits) were not studied. The employer iOS app is assumed foreground-only for location.
- OR-11: Makepad and areweguiyet were not read. All-Rust UI is rejected on the toolkits that were read.
- OR-12: The design papers (appendix A ids) and the P12 findings were not read by P29. **Closed in form by this ADR's trace (section 8) and Conflicts found (section 12): five conflicts are listed.** The trace is the writer's, not P29's.
- OR-13 (writer, inferred): P-1 puts both roles in one Android package. The size line (D10), the 16 KB check (CLI-10), the monitoring-app listing and the signing pin (INT-14) now cover the owner role's code as well. Whether the 40 MB line holds for the combined package is not measured.
- OR-14 (writer, inferred): the native libraries other than the core are not in D9's "single library" plan. FACE-04 and FACE-05 name LiteRT through its C API from the Rust core (`FACE-CHECKS.md:229,269`, `AS-6` at `:293`); LiteRT is a second native library and a model bundle of about 15 MB (`:239`) on top of D10's budget. Who links it and where it counts in the 40 MB and the 16 KB check is not settled by the state file. Partly settled by the orchestrator's ruling on conflict 5: the face model downloads after install, so the 40 MB line covers the base install; whether LiteRT itself is in the base install is still open. Left open for P09 (OR-14, OR-15 stay; LiteRT as a second native library and its place in the install-size budget are not decided here).
- OR-15 (open risk for P09; orchestrator's ruling on conflict 5): the 40 MB line applies to the base install, and the face model and map tiles download after install, on first use. P09 measures all three figures: base install size, face model size and map tile size, and the first-use download cost on a low-cost phone and on a slow link.

## 10. Proposals (X3)

- P-1: one Android app with a role chosen at sign-up (driver or owner), instead of two apps. One build, one Play listing and one signing flow; the employer's iPhone app stays separate. It changes A2's two-app reading. **Orchestrator's ruling: ACCEPTED.** Recorded in D12.
- P-2: allow push (FCM/APNs) data-only messages for the employer app only, to make UR-23 watchdog alerts timely. The driver app stays push-free. This is for ADR-005 and the user (A7 allows it if skipping costs more). **Orchestrator's ruling: goes to ADR-005; P33 decides.** This ADR keeps D7 as written until then.

## 11. Journal (decisions / ruled out / corrections)

- P29 (from `ST:139-143`): decision-record form chosen at 234 K (hook reading). Ruled out: all-Rust UI, Flutter, KMP, Crux crates, raw JNI, BoltFFI as primary, Tokio in the core, `panic=abort`, dataSync FGS for tracking. Correction: none.
- Orchestrator, 2026-12-05: P-1 ACCEPTED (D12 amended); P-2 sent to ADR-005 (P33 decides).
- Writer, 2026-12-05: written from `archive\.harness\P29-STATE.md` without changing D1-D12 (D12 as ruled), CLI-1 to CLI-15, OR-1 to OR-12 or the proposals. Traces added from the design papers' appendix A, the P12 review and `DEFINITION.md`. Conflicts found are listed in section 12 and not repaired. The learning record was not opened.

## 12. Conflicts found

Five decisions or lines of the state file differ from a source the writer read. The writer changed none. The orchestrator ruled on each, on the user's delegation (2026-12-05); each ruling is quoted under its item and applied in the body where marked "Orchestrator's ruling".

**1. Camera and gallery: D8 against the evidence-photo requirements.**
- `ST:71` (D8): "The shells capture or pick through OS facilities: CameraX or the system camera, the Android Photo Picker or the Storage Access Framework for PDFs".
- `DEF:256` (FUEL-001): "odometer photo, pump-display photo (receipt photo when issued), in-app camera only, hashed at capture ... a gallery import is refused".
- `DEF:353` (WF-26): "Photo steps can require a minimum count and camera-only capture ... a gallery photo is refused".
- `FACE-CHECKS.md:238` (FACE-13): "Frames come only from the app's camera2/CameraX pipeline, the nonce is bound to frames and timing".
- Why it matters: "the system camera" hands the app a finished file from another app, and a picker is a gallery import. Both are refused for fuel, odometer, checklist and face-check evidence. They fit UR-18 (a bank receipt is brought in from outside) and UR-20 only. Also, FACE-04 and FACE-06 need live frames in the core (`FACE-CHECKS.md:229,231`), and D3's `MediaCapture` (then named `MediaStore`; renamed by OR-6) is "capture and pick" of finished media; no trait or call carries a frame stream. D3 says calls are coarse, never one per sample.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): Fix. Evidence photos (fuel, workflow, face checks) use the in-app camera only, and a gallery import is refused (FUEL-001, WF-26, FACE-13). Face checks get live frames through CameraX (FACE-04/06). Payment receipts (UR-18) and onboarding documents (UR-20) may come from the camera, gallery, a PDF or the share sheet. Applied in D8 and D3.

**2. Text in the core: CLI-13 against bilingual text that the core must hold and hash.**
- `ST:115` (CLI-13): "the core carries message keys, not text (A1; inferred)".
- `FUEL-MILEAGE.md:296` (FUEL-012, `DEF:267`): "Each flag produces an immutable evidence bundle with ... arithmetic and rule text, in English and Urdu".
- `PRIVACY.md:259` (PRV-004, `DEF:440`): "Notice text is versioned and hashed, English primary with Urdu ... the notice, whose version and hash match the stored text".
- `WORKFLOW.md:142` (WF-33): "the driver gets the evidence and a generated plain explanation".
- Why it matters: an immutable bundle and a hashed notice are made of the text itself, so the core must hold the English and Urdu text (or the shell must hand it in as bytes). Under keys-only, the stored bundle's meaning would change with the app's string table, which defeats immutability. `REWARDS.md:177` (RWD-09: "template keys with parameters") is the one place that fits keys-only.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): Fix. The core holds the immutable bilingual text bundles wherever a requirement hashes or freezes text (FUEL-012, PRV-004, WF-33). Everywhere else it uses message keys. Applied in CLI-13.

**3. Platform sources: D3's trait list and CLI-4 against the location requirements.**
- `ST:38` (D3) lists `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaStore` (now `MediaCapture`, OR-6), `Telephony`. It has no geofence source, no activity-recognition source and no source for the connected Wi-Fi BSSID.
- `LOCATION-PRESENCE.md:197` (MOV-008): "Moving/stopped transitions use the Activity Recognition Transition API"; `:208` (MOV-019): "Places are registered with the OS (`GeofencingClient`) only while on duty"; `:210` (MOV-021) and `INTEGRITY.md:202` (INT-22): the connected BSSID; `LOCATION-PRESENCE.md:190` (MOV-001) records "the connected BSSID".
- `ST:106` (CLI-4): "OS location and sensors only". `LOCATION-PRESENCE.md:259-261` (appendix C) recommends the Play services fused provider, `GeofencingClient` and the Transition API, "allowed under A7 by the user's ruling of 2026-12-05"; `DEF:61` (UR-1): "The phone's own location services (fused provider, geofencing, activity recognition) are allowed".
- Why it matters: the three needs are not in D3's list, and "OS location" does not say whether Play services' on-device libraries are meant. Under UR-1 they are allowed; D3 does not host them.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): Fix. D3 gains geofence, activity-recognition and Wi-Fi BSSID sources (MOV-008, MOV-019, MOV-021). CLI-4 allows Google Play services location and activity libraries; UR-1 forbids only Google Maps cloud APIs. Applied in D3 and CLI-4.

**4. Two Android apps against one (A2 and D12, settled by the orchestrator's ruling P-1).**
- `product-timeline.md:78` (A2): "Driver app: Android. Employer app: Android **and** iPhone."
- `ST:98` (D12): "a driver app and an employer app. Two Android application modules share one Kotlin shell library and the same core `.aar`".
- Ruling P-1 (accepted): one Android app, role chosen at sign-up. Recorded in D12 and section 10. Listed here so that the source line is not silently changed. Related: `PRIVACY.md:257` (PRV-002) names three roles (employer, delegate, driver); how the one app treats a delegate is not decided.
- Ruling (orchestrator, 2026-12-05, on the user's delegation): Settled by P-1. A delegate (PRV-002) is an owner-side role that the owner invites in the same app.

**5. Size budget against the content it must hold (D10).**
- `ST:87` (D10): "Driver app on a Go-class phone: on-device size under 40 MB, PSS under 90 MB".
- `FACE-CHECKS.md:239` (FACE-14, `DEF:312`): "The model bundle is no more than about 15 MB"; `LOCATION-PRESENCE.md:227` (MOV-038): "Map tiles come from a self-hosted or bundled offline source".
- Why it matters: the core, the UniFFI shell, LiteRT, a 15 MB face bundle and any bundled map data have to share the 40 MB line, and under P-1 the owner role too (OR-13, OR-14). No source reconciles them; it is a conflict between targets, not a measured failure (OR-1).
- Ruling (orchestrator, 2026-12-05, on the user's delegation): Fix. The 40 MB line applies to the base install. The face model and map tiles download after install, on first use. An open risk for P09 to measure all three figures is added (OR-15). Applied in D10.

**Notes (not conflicts; resolved or outside the CLI lines).**
- Background location: `LOCATION-PRESENCE.md:313` (OBJ-3) and `P12:122` (OR-3) left it open, and `PRIVACY.md:277` asked "coarse first". `DEF:69,102,189` (UR-9, D-23, MOV-039) amend them, so D6 (ACCESS_BACKGROUND_LOCATION) is consistent with the definition. No conflict.
- Where the trail lives: the papers say the product server stores none and the phone holds 90 days (`LOCATION-PRESENCE.md:253`, MOV-036 at `:225`). UR-8 and `DEF:68,92,186` (D-13, MOV-036) add the long-term server archive. D1's local storage and compaction and D4's sync protocol are consistent with both; the archive's endpoint is ADR-002 and ADR-004's.
- UR-24 (traffic alerts) had no CLI line in P29's outline; the orchestrator's ruling adds CLI-16 (duty-time sync connection, no push). UR-22's boundary rate is still open (`ingest(batch)` is named, the rate is OR-3 and OR-5).
- `PAY-LEDGER.md:165` (PAY-005): "client-made 128-bit time-based ids". Whether UniFFI carries a 128-bit integer is not stated in the state file; the writer did not check (inferred: bytes or a string would carry it). Open for the build.
- `INTEGRITY.md:183` (INT-03) was amended by UR-15 (`DEF:205`): the relay, never the phones, fetches Google's revocation list. No client work follows from it for this ADR.

## 13. Sources read by the writer

`docs\orchestration\ORCHESTRATION.md` (whole); `archive\.harness\P29-STATE.md` (whole); `archive\docs\plan\briefs\P29-step2.md` (whole; the form of section 4 of that brief is the form of this ADR); `docs\plan\product-timeline.md` L15-28, L67-93, L324-403, and a search for ADR numbers; `.harness\ORCHESTRATOR-STATE.md` L17-66; `archive\docs\product\work\P37\amendment.md` (whole); `archive\docs\product\reviews\P12-design-review-all.md` (whole); appendix A, C and D (plus journals) of the eight papers in `docs\product\design\` by line range (LOCATION-PRESENCE L186-340, INTEGRITY L177-277, FACE-CHECKS L222-339, FUEL-MILEAGE L281-422, WORKFLOW L106-233, PAY-LEDGER L155-284, REWARDS L165-234, PRIVACY L250-374); `docs\product\DEFINITION.md` by search for the ids and rulings cited (the lines cited as `DEF:n`). Not read: the learning record, the domain maps, the full DEFINITION.
- 20:35 (clock): rulings OR-5 (D6 gyroscope removed), OR-6 (`MediaStore` renamed `MediaCapture` in D3, D8 and conflicts 1 and 3), OR-11 (UR numbers checked against DEFINITION section 1.2, none wrong) applied. Left open for P09: LiteRT as a second native library and the install-size budget.

DONE 2026-12-05 20:16:34 +05:00
