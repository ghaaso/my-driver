# P42b backend surface (read helper; facts with citations; no design)

Branch files are read with `git show origin/build:<path>` (cited `origin/build:path:line`). "read" = seen in the file; "inferred" = my reading.
Orchestration document read in full first (hook gate).

## PART A. The callable surface

### A1. Exported functions and methods (md-ffi)

Source of the list: `origin/build:crates/md-ffi/tests/it/surface.snap:1-61` (read) matches the code. md-ffi has 3 src files plus errors.rs; `lib.rs` is 12 lines and only declares modules and `uniffi::setup_scaffolding!()` (origin/build:crates/md-ffi/src/lib.rs:8-12, read). Crate types `["lib","cdylib","staticlib"]` (origin/build:crates/md-ffi/Cargo.toml:9, read).

Free functions (all `#[uniffi::export]`, all wrapped in `guard`):

| Name | Arguments | Returns | Role | File:line |
|---|---|---|---|---|
| echo_id128 | id: Vec<u8> (16 bytes) | Result<Vec<u8>, FfiError> | boundary test, none | origin/build:crates/md-ffi/src/bindings.rs:55-58 |
| driver_navigate_intent | lat_e7 i32, lon_e7 i32, platform FfiPlatform, maps_app_installed bool | Result<Option<String>, FfiError> (map intent text, None if no maps app) | driver (doc comment "Driver:") | bindings.rs:66-77 |
| employer_whatsapp_link | number String, installed bool | Result<Option<String>, FfiError> | employer ("Employer:") | bindings.rs:79-83 |
| employer_call | phone Arc<dyn TelephonyFfi>, number String | Result<(), FfiError> | employer ("Employer: one-tap call") | bindings.rs:85-92 |

Object `Store` (in-memory map; "the SQLite adapter (md-store-sqlite) replaces it in the shell build", bindings.rs:94):
| Store::new (constructor) | none | Arc<Store> | not stated | bindings.rs:101-103 |
| Store::record_count | none | u64 | not stated | bindings.rs:105-107 |

Object `Core`:
| Core::new (constructor) | clock Arc<dyn ClockFfi>, store Arc<Store>, household Vec<u8> (16 bytes) | Result<Arc<Core>, FfiError> | not stated | bindings.rs:141-149 |
| Core::register_device | device Vec<u8>, public_key Vec<u8> (SEC1 P-256, max 65 bytes) | Result<(), FfiError> | not stated ("records from a device with no key are refused") | bindings.rs:151-162 |
| Core::session | self: Arc<Core> | Arc<Session> | not stated | bindings.rs:164-166 |

Object `Session`:
| Session::apply | record Vec<u8> (max 1 MiB) | Result<bool, FfiError> (true = new, an upload is queued) | "one of this device's records"; role not stated | bindings.rs:243-264 |
| Session::write_duty_started | keys Arc<dyn SecureKeyStoreFfi>, actor_of FfiActor, times FfiTimes, duty FfiDutyStarted | Result<bool, FfiError> | driver ("Driver: writes the duty-started record") | bindings.rs:266-287 |
| Session::replay | records Vec<Vec<u8>> (max 100,000) | Result<u64, FfiError> (count replayed; "Rebuilds the read models") | not stated | bindings.rs:289-299 |
| Session::take_uploads | none | Vec<FfiUpload> | not stated | bindings.rs:301-304 |

Total: 4 free functions + 2 Store + 3 Core + 4 Session = 13 callable entries. The only records the FFI can WRITE are duty-started (read: `write_duty_started` is the only builder; no other `x_records::build_*` is called in bindings.rs). `apply` accepts already-built record bytes (origin/build:crates/md-ffi/src/bindings.rs:243-264).

Not present although ADR-001 D3 plans them: `handle(command)`, `query(view-id)`, `ingest(batch)` (docs/architecture/adr/ADR-001-*.md:70 "Calls are coarse: `handle(command)`, `query(view-id)`, and `ingest(batch)`"). A search of bindings.rs shows no such function (read: surface.snap lists none). There is no function that returns a screen's view state.

### A2. Exported types a UI sees

Records / enums crossing the boundary (read):
- FfiPlatform enum: Android, Iphone (bindings.rs:60-64).
- FfiDeviceRole enum: Driver, Owner (bindings.rs:169-173).
- FfiActor record: role, device bytes, household bytes, author bytes, key_id u32, rule_version u32 (bindings.rs:175-184).
- FfiTimes: elapsed_realtime_ms u64, boot_id bytes, wall_unix_ms i64 (bindings.rs:186-192).
- FfiArrivalWarning: distance_m u32, radius_m u32 (bindings.rs:194-198).
- FfiDutyStarted: at_unix_ms, position FfiPosition, accuracy_m Option<u32>, is_mock bool, bssid Option<String>, warning Option<FfiArrivalWarning> (bindings.rs:200-210).
- FfiUpload: device, seq u64, bytes, queued_at_unix_ms (bindings.rs:226-233): "What the shell must carry out after a call".
- FfiPosition (lat_e7, lon_e7), FfiLocationFix, FfiMotionSample, FfiActivity enum (Still, Walking, InVehicle, Unknown), FfiActivityReading, FfiFence, FfiGeofenceEvent, FfiNotification (title, body), FfiMediaKind (Selfie, Document), FfiWifiObservation, FfiFrame (bridge.rs:21-95): these are inputs the shell feeds, not screens.
- FfiError enum, flat error (errors.rs:10-12); one error enum per foreign trait (errors.rs:35-36 macro, listed in surface.snap:63-74).
- Twelve foreign traits the SHELL implements (bridge.rs:97-146): LocationSource, MotionSensorSource, Clock, SecureKeyStore, Notifier, NetTransport, MediaCapture, Telephony, GeofenceSource, ActivitySource, WifiSource, CameraFrames.

There are NO view-state records (no Today screen, trips, pay, flags, ledger types) exported. Read: no `uniffi::Record` outside the list above (surface.snap:1-74, complete listing).

### A3. md-server routes (HTTP, what a phone client calls)

All in `origin/build:crates/md-server/src/routes.rs`; every authed route needs a Bearer token and an `Idempotency-Key` header (routes.rs:1118-1121).
- GET /v1/min-version (1123, handler 1064).
- POST /v1/enrol/owner, POST /v1/enrol/driver, POST /v1/auth/nonce, POST /v1/auth/refresh (1828-1831; signin module).
- POST /v1/households/{h}/invites (1834; owner invite, signin module).
- POST and GET /v1/households/{h}/records: driver device uploads its own chain (upload 897); pull is owner only, "Only the employer reads the whole household log (PRV-002)" (929-931).
- GET /v1/households/{h}/tree-head (1105, owner only, 955-956).
- GET /v1/households/{h}/sync-status: last upload time per device, owner only (1106, 962-972).
- POST /v1/households/{h}/chunks: sealed trail chunk, driver only (1107, 975-978).
- GET /v1/households/{h}/outbox and POST .../outbox/ack: a device reads and acknowledges its own notices (1108-1109, 996-1007).
- PUT /v1/devices/{d}/push-token (1110); DELETE /v1/devices/{d}: owner revokes a driver phone, needs an approval record (1111, 1023-1046).
- GET /v1/fuel-prices: official list, 404 until fetched (1112, 1060).
- POST /v1/households/{h}/media, GET .../media/{content_id} (1113-1114; module media at 3109).
- GET /v1/households/{h}/cars/{car}/fix: owner reads last driver fix (1115, 1048-1056).
- POST .../waivers, POST .../anchors (1116-1117; module idem).
- Live (module live 1135): POST /v1/households/{h}/cars/{car}/fix (driver publishes), POST .../duty, POST .../find, POST .../find/close, GET .../live (WebSocket for owner) (1235-1239).
- GET /healthz (edge.rs:111) is not a phone call.
Role per route read from the handlers; routes from the `flags` (2311) and `evidence` (2957) modules register no `.route(` of their own (search `\.route\("` hits only the lines above), so evidence/flag data reaches the owner only through the records pull. (inferred)

### A4. How the UI is told of changes

- FFI: no callbacks, listeners or event streams to the UI. Calls are pull and synchronous; foreign traits (`poll`) are called by the core, not the UI (bridge.rs:97-146). `Session::take_uploads` is polled by the shell (bindings.rs:301). ADR-001 says "The API is synchronous and coarse. The shells call it off the main thread" (docs/architecture/adr/ADR-001-*.md:86) and "No Tokio runtime in the core" (:87).
- Server: owner live position by WebSocket (routes.rs:1239; watch channel `pump` 1338); per-device outbox polled by GET /outbox with ack (routes.rs:996-1007); push wake via PUT push-token (1110) and `Notifier` foreign trait (bridge.rs:114-117). (read)

## PART B. Coverage against the features

Coverage here means FFI calls only. Server routes are noted where a server call exists, because the HTTP stack is the shell's (`NetTransportFfi`, ADR-001 D4 :79) and no FFI call yet wraps them. No FFI call returns any view state, so a UI screen cannot be filled from the FFI alone for any feature below. Verdict basis: names in surface.snap.

Calls used: NAV = driver_navigate_intent; WA = employer_whatsapp_link; CALL = employer_call; REG = Core::register_device; DUTY = Session::write_duty_started; APPLY = Session::apply (records built elsewhere; no other record builder exported).

### B1. Owner

| Id | Feature | FFI calls | Covered | Note |
|---|---|---|---|---|
| OW-01 | Sign-up and role | none | none | server has /v1/enrol/owner (routes.rs:1828), no FFI |
| OW-02 | Owner recovery | none | none | no call |
| OW-03 | Invite a driver | none | none | server POST /invites only |
| OW-04 | Accept or decline driver's profile | none | none | no profile record builder |
| OW-05 | Approve a new driver phone | REG | partial | REG registers a device key; no approval record builder (server DELETE needs approval_record, routes.rs:1035); inferred |
| OW-06 | Delegates and other owners | none | none | |
| OW-07 | Licence expiry notices | none | none | |
| OW-08 | Face enrolment code | none | none | |
| OW-09 | Named places | none | none | |
| OW-10 | Shifts and duty rule set | none | none | |
| OW-11 | Vehicles | none | none | |
| OW-12 | Fuel price list | none | none | server GET /v1/fuel-prices (1112) |
| OW-13 | Checklist templates and schedules | none | none | |
| OW-14 | Face-check settings per driver | none | none | |
| OW-15 | Pay settings | none | none | |
| OW-16 | Driving settings | none | none | |
| OW-17 | Watchdog tiers | none | none | |
| OW-18 | Reward budget, rules, goals | none | none | |
| OW-19 | Contract record | none | none | |
| OW-20 | Today, month grid, day detail, trip detail | none | none | no list/query call; replay rebuilds read models but returns only a count (bindings.rs:289) |
| OW-21 | Live position on duty | none | none | server WebSocket .../live (1239) |
| OW-22 | Trips, stops and trail | none | none | server chunks upload only |
| OW-23 | Find my driver | none | none | server POST .../find, .../live (1237-1239) |
| OW-24 | One-tap call and WhatsApp | CALL, WA | full | bindings.rs:79-92 |
| OW-25 | Last sync per driver phone | none | none | server GET /sync-status (1106) |
| OW-26 | Driving | none | none | |
| OW-27 | Face-check results | none | none | |
| OW-28 | Odometer spot check | none | none | |
| OW-29 | Evidence views and reports | none | none | |
| OW-30 | Urgent pushes | none | none | Notifier trait is shell-side (bridge.rs:114) |
| OW-31 | Daily needs-attention digest | none | none | |
| OW-32 | Flag list and record tier | none | none | |
| OW-33 | Flag with evidence, confirm deduction | none | none | |
| OW-34 | Withdraw a deduction | none | none | |
| OW-35 | Fuel evidence bundle | none | none | |
| OW-36 | Daily notices | none | none | |
| OW-37 | Driver emergency | none | none | |
| OW-38 | Traffic alerts | none | none | |
| OW-39 | Hours, corrections and approval | none | none | |
| OW-40 | Workflow decisions | none | none | |
| OW-41 | Pay run and payslip | none | none | |
| OW-42 | Release or hold pay | none | none | |
| OW-43 | Record a payment | none | none | |
| OW-44 | Payment handshake outcome | none | none | |
| OW-45 | Advances | none | none | |
| OW-46 | Loans | none | none | |
| OW-47 | Expense float | none | none | |
| OW-48 | Period statement | none | none | |
| OW-49 | Daily money check | none | none | |
| OW-50 | Final settlement | none | none | |
| OW-51 | Rewards | none | none | |
| OW-52 | Ledger rows and notes | none | none | |
| OW-53 | Household export | none | none | |
| OW-54 | Archive | none | none | |
| OW-55 | Consent mirror | none | none | |
| OW-56 | Notices before permissions | none | none | |
| OW-57 | Map packs | none | none | |

Owner counts (57): full 1, partial 1, none 55.

### B2. Driver

| Id | Feature | FFI calls | Covered | Note |
|---|---|---|---|---|
| DR-01 | Join a household | none | none | server /enrol/driver (1829) |
| DR-02 | Profile | none | none | |
| DR-03 | Permissions and disclosures | none | none | |
| DR-04 | Consent and contract | none | none | |
| DR-05 | Face enrolment | none | none | CameraFrames trait is shell-side; no face call exported |
| DR-06 | New phone | none | none | |
| DR-07 | Payout details | none | none | |
| DR-08 | Duty on and off | DUTY | partial | duty start only; no duty-end, no state query |
| DR-09 | Trip prompts | none | none | |
| DR-10 | Arrival check | DUTY | partial | only the `warning` field (distance, radius) on the duty record (bindings.rs:194-198, 209); no arrival call |
| DR-11 | Navigation hand-off | NAV | full | bindings.rs:66-77 |
| DR-12 | Errands | none | none | |
| DR-13 | Checklists | none | none | |
| DR-14 | Add items for review | none | none | |
| DR-15 | Leave request | none | none | |
| DR-16 | Fuel fill | none | none | |
| DR-17 | Odometer readings | none | none | |
| DR-18 | Photo quality check | none | none | |
| DR-19 | Face check | none | none | |
| DR-20 | Emergency | none | none | |
| DR-21 | Parking photo | none | none | |
| DR-22 | Find-session notification | none | none | server outbox/push only |
| DR-23 | Traffic alerts | none | none | |
| DR-24 | Call or WhatsApp the owner | CALL, WA | partial | both are labelled "Employer:" and take any number (bindings.rs:79-92); driver reuse is inferred |
| DR-25 | Payment handshake | none | none | |
| DR-26 | Period statement | none | none | |
| DR-27 | Deduction notice | none | none | |
| DR-28 | Pay view | none | none | |
| DR-29 | Advance request | none | none | |
| DR-30 | Expenses | none | none | |
| DR-31 | Rewards and progress | none | none | |
| DR-32 | Own records and evidence | none | none | |
| DR-33 | Driving figures | none | none | |
| DR-34 | Self-export and archive | none | none | |

Driver counts (34): full 1, partial 3, none 30.

### B3. Exported calls that serve no OW/DR id

echo_id128 (boundary test), Store::new, Store::record_count, Core::new, Core::session, Session::apply, Session::replay, Session::take_uploads: plumbing (setup, record intake, upload queue). Session::apply could carry any record, but no builder for any other record kind is exported (inferred).

## PART C. What the UI is built with

Documents (read):
- Language and toolkit: "Native shells (Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS), bound with UniFFI ... **chosen (D1)**" (docs/architecture/adr/ADR-001-*.md:44). "thin native shells: Kotlin with Jetpack Compose on Android, Swift with SwiftUI on iOS (employer app)" (:63). All-Rust UI (Dioxus, Tauri, Slint, egui) rejected (:45). Kotlin Multiplatform rejected (:47).
- Binding generator: "The boundary is UniFFI (proc-macros, library mode, one pinned version). Generate Kotlin and Swift bindings" (:67).
- How the shell calls the core: planned `handle(command)`, `query(view-id)`, `ingest(batch)`; "Results come back as view-state records. The shells hold no business logic" (:70-71); the shell implements twelve foreign traits (:72, :144); shell does networking, core owns the protocol (:79, CLI-5 :160); shells call off the main thread (:86); shells handle Urdu and English strings, core carries message keys (CLI-13 :168).
- Two Android modules (driver, employer) share one Kotlin shell library and one core `.aar` (:137, :267).
- UI status: "UI is not built in this phase (X1)" (:65); X1 "machinery only, no UI built or designed" (:27). BUILD-PLAN: Java 17 and Gradle are "the Android shell (UI work, parked)" (docs/plan/BUILD-PLAN.md:133); Android rows (`md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load`) are held until the user's install OK (BUILD-PLAN.md:45, D3 :131).
- ARCHITECTURE.md names the shells in its diagram only (docs/architecture/ARCHITECTURE.md:30, :90); no toolkit detail beyond ADR-001.
- Branch files for UI or generated bindings: none. The `git ls-tree | grep -iE "android|ios|kotlin|swift|ui|shell|uniffi"` hit list contains build-plan JSON rows (`md-x-android-lib.json`), the BUILD-PLAN, kit files, and md-mapbuild, but no Kotlin, Swift, Gradle file and no uniffi-bindgen binary or generated binding. md-ffi has no `[[bin]]` (Cargo.toml read in full above). (read)

### Gap

The documents are SILENT on how a UI prototype is built or run before the Android shell exists. They also contain no view-state records and no `query`/`handle` call (see A1), so a prototype has no real surface to call for any screen except the thirteen calls listed.

### One recommendation

A Windows desktop prototype in a browser: plain HTML/CSS/JavaScript (or a small Svelte/React page), served by Node (already installed), calling a hand-written JSON stub whose function names, argument and return types copy the md-ffi surface (A1/A2) plus the view-state records the design needs, marked stub where the code has none. Reason: no Android emulator or phone is needed, the screens can be shown and clicked right away, and the stub can be swapped for real data later; it also matches the design record's rule that screens are consumers (ADR-001:65). A prototype in Compose would need the Android SDK and NDK (BUILD-PLAN D3/D5, parked), and the Rust toolchain already on this PC (cargo 1.100.0, rustc 1.100.0, read from the shell; Node present at C:\Program Files\nodejs\node.exe) cannot render the shell UI.
Needs installed (nothing is installed by me): nothing beyond Node and a browser, both already present (browser presence inferred); optional: a static-server package (or `node` http module, no install), and, only if real calls are wanted, `cargo build -p md-ffi` plus a uniffi-bindgen command (not in the repo; would need a download).

DONE 2026-12-08 00:18 +0500
