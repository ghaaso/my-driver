# P09-r2 design facts: build-relevant facts from ADR-001 to ADR-008 and the P36/P38 learning records

Kind: read. Facts only; no judgement. Cites are `file:line — "quote"`. File names are shortened: A1 = `docs\architecture\adr\ADR-001-client-technology.md`, A2 = ADR-002-local-first-data.md, A3 = ADR-003-offline-maps.md, A4 = ADR-004-small-server.md, A5 = ADR-005-notifications.md, A6 = ADR-006-money-movement.md, A7 = ADR-007-identity-keys.md, A8 = ADR-008-driving-telematics.md, L36 = `docs\learning\P36-learning-record.md`, L38 = `docs\learning\P38-learning-record.md`. Mark: all rows are "verified-in-file" (read in this run); the files themselves mark their facts web / inferred / choice, and a row says so where the file does.

Files opened: the 8 ADRs, L36, L38, `docs\orchestration\ORCHESTRATION.md` (whole, hook-required). ADR-009-module-structure.md and ADR-010-device-integrity.md exist in the same folder and each ends with a DONE line (ADR-009:259 region `DONE 2026-12-05 20:30:00 +0500`; ADR-010 `DONE 2026-12-05 20:30:17 +0500`); they were NOT read (outside the brief). Extra search: a grep of ADR-001..008 for wasm, Docker, Redis, minSdk, minimum OS, golden files, proptest/property test, fuzz, testcontainers found none of these (only "crate" lines and "golden signals" at A4:108).

## 0. DONE states of the ADRs (last line of each file)

| ADR | Last line | Cite |
|---|---|---|
| ADR-001 | DONE 2026-12-05 20:16:34 +05:00 | A1:288 |
| ADR-002 | DONE 2026-12-05 20:15 +0500 | A2:217 |
| ADR-003 | DONE 2026-12-05 20:15:06 PST | A3:283 |
| ADR-004 | DONE 2026-12-05 20:17:57 +05:00 | A4:263 |
| ADR-005 | DONE 2026-12-05 20:17 | A5:210 |
| ADR-006 | DONE 2026-12-05 20:13:49 +0500 | A6:274 |
| ADR-007 | DONE 2026-12-05 20:23:46 +0500 | A7:379 |
| ADR-008 | DONE 2026-12-05 20:29:07 +05:00 | A8:226 |
Clock at check: Sat Dec 5 20:30:39 PST 2026. All eight are complete (ADR-008 was finished when read). Every ADR says "Not reviewed" and its decisions are "proposed" with the orchestrator's rulings applied (e.g. A1:15, A4:5).

## 1. External crates, libraries and services named

No ADR names a crate version or a Cargo feature flag except where a row says so. "Our crate" = the ADRs name no crate layout; A1:114 says only "One Rust workspace with a single FFI crate" and A1:35 says the crate layout is for ADR-009/P09 ("UR-16 ... relevant to D9 and the crate layout"). The column "used by" is therefore the part (core / shell / server) the ADR assigns.

| Name | Version / features | Purpose | Used by | Cite |
|---|---|---|---|---|
| UniFFI | "one pinned version"; no number; proc-macros, "library mode" | Rust to Kotlin/Swift bindings; foreign traits | core FFI crate + both shells | A1:67 "D2. The boundary is UniFFI (proc-macros, library mode, one pinned version). Generate Kotlin and Swift bindings" |
| UniFFI trait error rule | n/a | each error type implements `From<UnexpectedUniFFICallbackError>` or a foreign exception panics | core | A1:75 |
| BoltFFI | none | named fallback if boundary cost too high | none now | A1:54 "Named fallback if measured boundary cost is too high (OR-3)" |
| Crux | none | pattern adopted, crates not | none | A1:56 "Its pattern is adopted in D3, not its crates" |
| cargo-ndk | none | build to `jniLibs` | Android build | A1:116 "cargo-ndk to jniLibs for arm64-v8a and armeabi-v7a" |
| tokio, axum | none | server runtime and HTTP | server binary | A4:84 "one Rust binary on tokio and axum" |
| tower `ServiceBuilder`, `HandleErrorLayer`, timeout/body-limit/concurrency-limit/load-shed layers | none | edge stack | server | A4:106 |
| `CancellationToken`, `TaskTracker` (tokio-util, implied) | none | graceful shutdown | server | A4:106 "Graceful shutdown on SIGTERM with CancellationToken, then TaskTracker" |
| tokio `watch` | none | per-car latest-value relay | server | A4:102 "tokio `watch`, no history" |
| `spawn_blocking` | none | CPU work off the runtime | server | A4:94 |
| `tracing` crate | none | not read by P32; D13 rests on SRE principles | server | A4:182 "R-4 ... the `tracing` crate were not read" |
| No Tokio in the core | n/a | core is synchronous | core | A1:87 "No Tokio runtime in the core (size; UniFFI async has no cancellation, #1)" |
| PostgreSQL | no version; RLS, WAL archiving, `pg_basebackup`, `pg_dump -Fc`, `pg_upgrade` | server database | server host | A4:84, A4:98, A4:106 |
| PgBouncer | not used in R1 | pool modes not read | server | A4:183 "R1 uses the in-process pool only" |
| SQLite | "must be 3.51.3 or later because of the WAL-reset bug"; WAL, page_size 4096, auto_vacuum=INCREMENTAL, two files `records.db` and `telemetry.db` | device store through the Rust core | core | A2:58-62 |
| rusqlite / libsql | not chosen; "not studied" | Rust SQLite binding | core | A2:155 "Rust bindings for SQLite (rusqlite / libsql) not studied" |
| redb | ruled out | KV store | none | A2:28 |
| MapLibre Native | none; local `pmtiles://file://` source | map render on both shells | shells | A3:85 |
| PMTiles, Planetiler, `pmtiles extract` | none | basemap build on server | server build job | A3:83 "Built with Planetiler from the PBF"; A3:43 |
| Valhalla grid (levels 0/1/2 at 4/1/0.25 degrees) | design reference only | road-pack tiling | server builder + core reader | A3:96 |
| `valhalla-mobile` | none | fallback if own matcher under-performs | none now | A3:56 |
| H3 (resolution 8) | none | corridor cells for traffic alerts | server + core | A3:118 |
| Geofabrik Pakistan `.osm.pbf` | 151 MB, daily | map source | server | A3:80 |
| LiteRT (C API) + face model bundle about 15 MB | none | face matching from Rust core | core; model downloads after install | A1:224 (OR-14) "FACE-04 and FACE-05 name LiteRT through its C API from the Rust core ... a model bundle of about 15 MB" |
| MobileFaceNet-class quantised embedding | none | face match | core | A7:325 (quoting FACE-05) |
| CameraX, Android Photo Picker, Storage Access Framework, PHPicker, UIDocumentPicker | none | capture/pick | shells | A1:108-109 |
| OkHttp / HttpURLConnection / URLSession | none | transport behind `NetTransport` | shells | A1:80 |
| Jetpack Compose, SwiftUI, Kotlin coroutines (Dispatchers.IO), Swift Task | none | shells | shells | A1:44, A1:86 |
| WorkManager | none | deferrable upload/compaction, 15-min floor | Android shell | A1:95; A5:63 |
| Google Play services location + activity libs (fused, `GeofencingClient`, Activity Recognition Transition API) | none | allowed by UR-1 | Android shell | A1:159 "CLI-4 ... Google Play services location and activity libraries are allowed" |
| FCM SDK (data messages), Firebase project | none | employer-role wake only; SDK ships in the one Android package | Android shell | A5:61, A5:67, A5:111 |
| APNs over HTTP/2, token auth `.p8` key, JWT refreshed 20-60 min | none | iPhone employer push, sent direct from server | server | A5:71 |
| UnifiedPush / ntfy distributor | optional | preferred over FCM where present | Android shell | A5:67 |
| Android Credential Manager, Apple AuthenticationServices (passkey) | none | owner sign-up | shells | A7:94 |
| Android Keystore (StrongBox/TEE), iOS Secure Enclave, App Attest, BiometricPrompt | none | device keys, attestation | shells + server verifier | A7:101-108, A7:136 |
| Android attestation verifier (chain to Google roots, RootOfTrust, daily revocation list) | none | verified on server and in employer app | server + core (employer app) | A7:102-107, A7:111-113; A4:153 (SRV-26) |
| P-256 (device keys), Ed25519 (server tree-head key), SHA-256, TLS 1.3, deterministic CBOR (or JWS compact), RFC 9162 Merkle hashing | none; curve is "pinned per key" | signatures, log | core + server | A7:62, A7:121-122, A7:139 |
| SMS sign-in | later; field and `SMS-verifier interface` kept, not built | none in R1 | none | A7:98 |
| fastlane, Gradle `bundleRelease`, R8, AAB ABI splits, `useLegacyPackaging=false` | none | release | build | A1:118, A1:131-133 |
| Reverse proxy (TLS), service manager | choice not made | edge | server host | A4:106; A4:181 (R-3 "reverse proxy and TLS choice" unread) |
| Cargo features (guidance only) | additive only; `std` not `no_std`; `dep:`; resolver explicit | workspace rules from P36 record | planner reference | L36:34 "Features are unified across the whole graph, so they must be additive; never a `no_std` or negative feature" ; L36:33 "a virtual workspace must set `resolver` explicitly" |
| cargo-audit, licence check, `Cargo.lock` checked in, `--locked` | none | Mozilla hygiene noted in P36 | planner reference | L36:86 |
| No crates named in ADR-006 (money), ADR-008 (telematics) | n/a | pure logic in core | core | A6:140 "one pure function in the shared Rust core"; A8:70 |

Feature flags named for a dependency: none in any ADR (grep of ADR-001..008 found none). The only feature-like items are Android permission/service types (A1:91) and "optional gyroscope fields, unused" in the sample batch type (A8:82).

## 2. Build targets and platforms

| Item | Fact | Cite |
|---|---|---|
| Android ABIs | arm64-v8a, armeabi-v7a; x86_64 "for the emulator only" | A1:116 "arm64-v8a and armeabi-v7a (low-cost 32-bit phones); x86_64 for the emulator only (#3, #4, #5)" |
| Android toolchain minima | "NDK r28 or later and AGP 8.5.1 or later for the 16 KB rule, which blocks Play updates from 1 Feb 2027" | A1:117 |
| 16 KB checks | CI runs `llvm-objdump -p` for `align 2**14` and `zipalign -c -P 16` | A1:117; CLI-10 A1:165 |
| Android packaging | uncompressed `.so` (`useLegacyPackaging=false`), AAB with ABI splits, R8 and resource shrinking; core `.aar` | A1:118; A1:137 "the same core `.aar`" |
| One Android app | role (driver or owner) picked at sign-up; one build, one Play listing | A1:138 (D12 ruling P-1) |
| iOS targets | `aarch64-apple-ios` plus "a simulator staticlib", combined with `xcodebuild -create-xcframework -library ... -headers ...` (no lipo of device+simulator), wrapped as a local Swift package; the simulator triple(s) are not named | A1:119 |
| iOS app scope | employer app only (driver app is Android only) | A8:19 "A2: the driver app is Android only"; A1:63 |
| Native library form | one `cdylib` for Android, one `staticlib` for iOS, from a single FFI crate that every core crate links into | A1:114 |
| Bindings | UniFFI, Kotlin and Swift, proc-macros, library mode, one pinned version for crate and generated code (RustBuffer format changes between versions) | A1:67 |
| Release profile | `lto`, `codegen-units=1`, `strip`, `opt-level` "s" or "z" picked by measurement; `panic` stays unwind | A1:120-121 |
| Native library loading | lazily, off the main thread, after first frame (inferred) | A1:122 |
| Server OS | "one small Linux VM running one Rust binary on tokio and axum, with PostgreSQL on the same machine" plus a separate storage host | A4:84 |
| Server build | "Hermetic builds (pinned toolchain, `--locked`) with the build id in the binary"; deploy by binary replace and restart; migrations as one-off processes shipped with the release | A4:106 |
| Server in the shared core | server runs the same pay function and (rulings) the flag engine, attestation verifier, Merkle log | A2:115; A4:156 (SRV-29); A4:153-154 (SRV-26/27) |
| wasm | not mentioned in ADR-001..008 | grep, none |
| Minimum OS versions | none named. API levels referred to as platform behaviour only: Android 11+ background-location flow, API 31 background FGS ban, API 34 location FGS rule, Android 15 dataSync cap | A1:91-94 |
| Target devices | Go-class phones, 1-2 GB memory; budgets base install under 40 MB, PSS under 90 MB, cold start under 5 s | A1:36, A1:125-126 |
| Core threading | `Send+Sync` objects with interior locking; synchronous coarse API; attach JVM thread once | A1:85-88 |
| Core objects and calls | `Core`, `Session`, `Store`; `handle(command)`, `query(view-id)`, `ingest(batch)` | A1:70 |
| Hosting location | open (PRV-023 Pakistan vs "two different providers or locations") | A4:179-180 (R-2); A4:235-236 |
| P36 packaging gap | "Packaging a shared core for each platform (XCFramework, Android AAR and ABI targets) and running the same core in a server shell are not described in what was read" | L36:66; L36:93 |
| P36 Crux packaging reference | `staticlib` (Apple), `cdylib` (Android), `lib` (Rust shells use crate directly) | L36:87 |
| P36 megazord reference | one `.so`/XCFramework; per-component AARs depend on the megazord AAR | L36:85 |

## 3. Tools and SDKs per part; needed in R1?

| Tool | Part | Needed to build/test per ADR | R1? | Cite |
|---|---|---|---|---|
| Rust toolchain, pinned; `--locked` | all | yes ("pinned toolchain") | R1 | A4:106 |
| Android NDK r28+, AGP 8.5.1+, Gradle (`bundleRelease`), Java/Kotlin | Android shell | yes | R1 (CLI-10 is R1) | A1:117, A1:131, A1:165 |
| Android SDK / emulator (x86_64) | Android shell tests | emulator ABI named | R1 | A1:116 |
| `llvm-objdump`, `zipalign` | CI 16 KB check | yes | R1 | A1:117 |
| Play App Signing, upload key in `keystore.properties` outside git | release | yes | R1 release | A1:131 |
| macOS host, Xcode (`xcodebuild`), Apple Developer account, TestFlight, automatic signing | iOS shell | "iOS builds need a macOS host"; user's machine is Windows | R1 (employer iPhone app) | A1:119, A1:134, A1:148, OR-7 A1:217 |
| fastlane | both | "lanes for both" | R1 | A1:133 |
| PostgreSQL (RLS, WAL archive, `pg_basebackup`, `pg_dump`, `pg_upgrade`) | server | yes; weekly automated restore to a scratch instance | R1 | A4:98, A4:106 |
| SQLite >= 3.51.3 | core | yes | R1 | A2:62 |
| Storage host / object storage (backups, WAL archive, archived location, images) | server | "cheap object storage on our server" | R1 | A2:91; A4:84 |
| Reverse proxy with TLS | server | yes; product not chosen | R1 | A4:106, A4:181 |
| Docker | none named | not in ADR-001..008 | n/a | grep |
| Redis | none named | not in ADR-001..008 | n/a | grep |
| Planetiler (JVM tool; Java not stated in the ADR), `pmtiles` CLI | server map build jobs | yes: scheduled build jobs | R1 (MAP-01..03 are R1) | A3:83, A3:146, A3:162-163 |
| Geofabrik extract pulled daily (needs network at run time) | server job | yes | R1 | A3:80 |
| MapLibre Native, glyph PBF ranges (Latin + Arabic-script via `font-faces`), sprites @1x/@2x bundled in app | shells | assets ship in app | R1 | A3:86 |
| Firebase project + FCM SDK; Apple `.p8` key on server | notifications | yes, employer role | R1 | A5:111, A5:167 |
| Reference drive set, labelled; low-cost reference phone | telematics tests | yes for tuning/battery | R1 | A8:156, A8:144 |
| Low-cost Go-class phone for size/PSS/start-up | tests | yes ("measured on a low-cost device before release") | R1 | A1:166 |
| Hardware-backed keystore device (StrongBox/TEE) | identity | device claims for field test | R1 | A7:247 |
| Load-test tool | server | "one load test to the breaking point ... before launch"; tool unnamed | R1 build-phase | A4:110 (D14), A4:149 (SRV-22) |
| ODbL attribution + offer of derived DBs | product | legal duty, not a tool | R1 | A3:177 (MAP-17) |

## 4. Storage, network and OS ports/traits

Owning crate is not named by any ADR (ADR-009 may name it; unread). "Owner" below = the side the ADR assigns.

| Trait / port | Owner side | Adapter(s) | Cite |
|---|---|---|---|
| `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaStore`, `Telephony` (8, from P29) | UniFFI foreign traits declared in the core; implemented by each shell | Kotlin (Android), Swift (iOS) | A1:72 |
| `GeofenceSource` (MOV-019), `ActivitySource` (MOV-008), `WifiSource` (BSSID), `CameraFrames` (bounded batches) added by ruling; "The trait count is now twelve" | same | same | A1:73, A1:144 |
| Trait rules: every method returns `Result`; error types implement `From<UnexpectedUniFFICallbackError>`; arguments by value; no foreign/Rust reference cycles | n/a | n/a | A1:74-77 |
| `NetTransport` carries bytes only; protocol, retry, backoff in the core | core | OkHttp/HttpURLConnection; URLSession | A1:79-80 |
| `Store` object (SQLite, two files) | core | SQLite adapter | A1:70; A2:58-60 |
| `PaymentRail` port with R1 adapters `RecordedBankTransfer`, `RecordedWalletTransfer`, `RecordedCash`; status initiated -> pending -> settled/failed/returned; payment id is the idempotency key; gateway later | core (pay book) | three record-only adapters | A6:69-78; A6:174 |
| `WakeChannel` interface (NTF-7): duty socket, FCM, APNs, UnifiedPush, poll | server + shells; "a contract [P36] must place" | five channels listed | A5:112, A5:129, A5:155 |
| SMS-verifier interface | later, "not built" | none | A7:98 |
| Per-recipient outbox (server) | server | transactional outbox in PostgreSQL | A5:54 |
| Job table + tokio tasks | server | PostgreSQL job table | A4:94 |
| Latest-value channel per car (tokio `watch`), WebSocket for owner | server | WebSocket handler | A4:102; A5:98 |
| Duty WebSocket inside the location foreground service | Android shell + server | `NetTransport` must also carry WebSocket and FCM/APNs registration (assumption) | A5:62, A5:150 |
| Platform fences as wake-up triggers only; geofence geometry in core | core | `GeofenceSource` | A3:130 |
| Foreign-trait/ingest boundary for telematics | core | `ingest(batch)` from shell sampler; optional gyro fields unused | A8:71, A8:82 |
| Server hosts same pay function and flag engine as core | core crate reused by server | n/a | A2:115; A4:156 |
| Raw sensor ring buffer 60 s (in core, never stored) | core | n/a | A8:72 |
| P36 pattern: ports named by purpose; in-memory/test harness adapters first-class; `main` only wires; thin `main.rs` over `lib.rs` | planner reference | n/a | L36:47-48, L36:55 |
| P36 pattern: dependency direction; outermost crate alone knows the wire protocol; serde on core types turns them into an IPC contract | planner reference | n/a | L36:35, L36:37 |

## 5. Test needs stated

| Need | Statement | Cite |
|---|---|---|
| Correctness gates (project rule) | tests, clippy `-D warnings`, landing check on merged result; no review sessions | ORCHESTRATION.md:36, :283, :297 ("Phase 4: clippy -D warnings, one target dir per unit outside OneDrive, --offline --locked") |
| Real databases | PostgreSQL RLS, partitions, WAL archive; weekly automated restore with integrity checks and heartbeat | A4:98, A4:92-93 |
| Real database in tests (P36 guidance) | integration "against the real kind of database, not a substitute" | L36:56 |
| SQLite on device | `quick_check` on open after unclean exit; `integrity_check` weekly | A2:109 |
| Devices | size, PSS, cold-start on a Go-class phone: base install under 40 MB, PSS under 90 MB, cold under 5 s; Play vitals 5 s cold / 2 s warm / 1.5 s hot | A1:125-127; CLI-11 A1:166 |
| Device claims stay open | Doze/OEM kills, StrongBox availability, BiometricPrompt, FIFO, Activity Recognition latency | A1:212; A7:247-251; A8:195-197; A5:162 |
| Size budgets | 40 MB applies to base install; face model and map tiles download after install; P09 to measure base install, face model, map tiles, first-use download | A1:126, A1:225 |
| 16 KB alignment | CI check | A1:117 |
| Battery | at most 5 percentage points over an 8-hour duty day, capture on vs off, measured per DRIVE-005; step-down order if over | A8:144-145; A8:18 |
| Detection quality | recall and precision at least 80 % per type, on a labelled reference drive set | A8:18, A8:177, A8:200 |
| Hand-computable fixtures | speed variation "hand-computable from a fixture"; DRIVE-007 proposal "acceptance criterion from a fixture week computed by hand" | A8:124, A8:213 |
| Cross-runtime test vectors | INT-21 three-state geofence "from one Rust implementation with cross-runtime test vectors" | A3:270 (quoting INTEGRITY.md:201) |
| New code held only by tests | candidate search, bounded A*, HMM matcher, geofence geometry, place-index reader | A3:148; OR-10 A3:222 |
| Matching quality | matcher "passes its device test" (OR-4) | A3:273 |
| Performance numbers | request rate planning figure 330-670 req/s for 20,000 drivers (estimate); "one load test to the breaking point and far beyond ... goodput stays flat at 2-10x load" | A4:110 |
| SLO | 99.5 % monthly availability proposal; p99 latency, error rate alerts | A4:108 |
| Money arithmetic | single integer paisa rule; driver phone recomputes the posted run with the same function; mismatch raises flag | A6:148-149 |
| Telemetry volume | about 36 KB per driver per day (inferred, not measured) | A2:92 |
| Merge determinism | final pay pure function of merged event set, computed identically on both phones and server | A2:73 |
| Boundary cost | UniFFI cost for high-rate sensor batches unmeasured (OR-3) | A1:213 |
| Golden files, property tests, fuzzing, snapshot tests | none stated in ADR-001..008 | grep |
| P36 testing guidance (not ADR) | `check` helper per boundary, data-driven and snapshot tests, sans-IO core, slow tests gated at runtime, `tests/` as separate crates, `tests/common/mod.rs` | L36:54-55 |
| P36 testing: contract tests | consumer-driven contract tests between separately deployed parts | L36:56 |
| Server not tested from phones in R1 gateway | webhook dedupe etc. later | A6:176, A6:228 (MNY-10 later) |

## 6. Network or downloads during build; binary assets

| Item | Fact | Cite |
|---|---|---|
| Build-time network, project rule | `--offline --locked`, no download without the user's word, build output outside OneDrive | ORCHESTRATION.md:297 |
| Server build | "Hermetic builds (pinned toolchain, `--locked`)" | A4:106 |
| UniFFI generation | bindings generated from proc-macros in library mode; no ADR says generation fetches anything | A1:67 |
| Native deps beyond core | LiteRT is "a second native library" with a model bundle about 15 MB; who links it is open | A1:224 |
| Runtime downloads on the phone (not build) | face model and map tiles download after install, on first use | A1:126 |
| Map files | phone downloads `.pmtiles` (country + per-city) over HTTP and replaces whole files; road pack tiles replaced per tile | A3:83, A3:96 |
| Server data jobs (run time, need network) | daily Geofabrik pull (151 MB PBF); daily Google revoked-keys fetch (UR-15); public traffic feeds; fuel price list job | A3:80; A4:94; A4:104; A4:158 |
| Binary assets in the app | glyph PBF ranges (Latin + Arabic-script) and sprites @1x/@2x "ship in the app assets" | A3:86 |
| Binary assets, other | face-model bundle (about 15 MB, downloaded); map tiles; Urdu and English text bundles held immutable in the core for hashed/frozen text (FUEL-012, PRV-004, WF-33) | A1:168; A1:224 |
| Reference drive set | labelled drive data needed for tests (not yet existing) | A8:156 |
| Default tables as data | per-`highway`-class speed default table for Pakistan, "kept as data on the server and versioned" | A3:107 |
| Signing material | upload key in `keystore.properties` outside git; APNs `.p8` key on server; Ed25519 server signing key | A1:131; A5:71; A7:139 |
| P36 gap | compile-time architecture (crate splitting for build time) not covered by any source read | L36:68 |
| Learning gap: single combined library | Mozilla "megazord" method not read; D9 single-library choice is "inferred" | A1:216 (OR-6) |

## 7. Open risks and open questions touching build or tests

| Id | Question / risk | Cite |
|---|---|---|
| A1 OR-1 | No measured size/PSS/start-up/battery on low-cost phones | A1:211 |
| A1 OR-3 | UniFFI boundary cost for high-rate sensor batches unmeasured; BoltFFI fallback | A1:213 |
| A1 OR-4 | Shell-owned networking vs Rust HTTP stack: size difference inferred | A1:214 |
| A1 OR-5 | Whether sensor rates need HIGH_SAMPLING_RATE_SENSORS or a `health` FGS type (A8 D2 answers: 50 Hz under 200 Hz cap, `location` type, as a device claim) | A1:215; A8:81, A8:86 |
| A1 OR-6 | single-library ("megazord") method unread | A1:216 |
| A1 OR-7 | iOS builds need macOS and Apple account; user's machine is Windows | A1:217 |
| A1 OR-13/14/15 | one Android package carries both roles and LiteRT; 40 MB line, 16 KB check, signing pin cover the combined package; P09 measures three sizes | A1:223-225 |
| A1 note | whether UniFFI carries a 128-bit integer (PAY-005 ids) not checked: "Open for the build" | A1:281 |
| A2 | rusqlite/libsql not studied; iOS backup not studied; flash storage that lies about fsync | A2:155-158 |
| A2 / A4 R-16 | two location-upload forms (5-min sealed chunk vs 30-60 s batch); P09 sets one; D3, D9, D14 provisional; "P09 task: fix the single location-upload form and amend D3, D9 and D14" | A4:194; A4:218-219; A2:50 |
| A7 | four chain forms (INT-06, PAY-026, FUEL-016, PRV-005) beside D3/D4; "P09 task: set one record and log form across ADR-002 and ADR-007 ... Until then the byte format of a record is open" | A7:259 |
| A2 | restored phone's device_id and event id scheme (new device_id, new chain) assumed | A2:162 |
| A2 | 14-day local window for raw chunks is an assumption; open risk for P09 | A2:166 |
| A3 OR-10 | own matcher and road pack are new code, held only by tests | A3:222 |
| A3 OR-12 | interpolation of fixes under 10 m vs path-sum filters: detail for the architecture | A3:223 |
| A3 OR-3 | map-file sizes for Pakistan unmeasured | A3:215 |
| A3 OR-8 | Urdu (Nastaliq) label rendering in MapLibre Native not verified | A3:220 |
| A3 | pack version and edge-id sequences: ids change between builds (matched trips stored with pack version) | A3:104, A3:149 |
| A4 R-1/R-5/R-10 | capacity unmeasured; PgBouncer and `SET LOCAL` RLS under transaction pooling unread; PostgreSQL settings unread | A4:178, A4:183, A4:188 |
| A4 R-2/O-2 | hosting location open; P09 lists options, user chooses | A4:179-180 |
| A5 R-k | re-map NTF-8/11/12 to WATCH/TRAF/FIND/DRIVE rows is a P09 task | A5:172 |
| A5 R-j | one-server capacity for duty sockets an assumption | A5:171 |
| A5 | Assumes ADR-001 shells carry duty WebSocket and push registration; if not, falls back to batched HTTPS plus polling | A5:150 |
| A5 C3 | FCM SDK ships in the one Android package (only owner role registers a token); "separate module or flavour" left to build plan, then ruled "fix": SDK in package | A5:191-192 |
| A6 | share-sheet PDF/screenshot intake from bank apps on low-end Android and iPhone is a device risk; receipt storage cap and re-encoding "left to the build" | A6:194, A6:251 |
| A7 | StrongBox/TEE availability, attestation reaching Google roots, App Attest on older iPhones: device claims | A7:247-251 |
| A7 | phone clock claims not proof; order from log | A7:258 |
| A8 | R-1..R-10 (battery, Activity Recognition latency, FGS sensor delivery, Doppler accuracy, alignment constants, recall/precision, inferred-limit false flags, OEM kills, score coefficients) | A8:194-203 |
| A8 conflicts | MOV-006 5 s vs 1 s fixes; inferred limits vs DRIVE-002: proposals to amend, unruled in file | A8:207-208 |
| L36 gaps | running a shared core in a server shell not described; packaging per platform not described; compile-time architecture not covered | L36:66, L36:68, L36:93 |
| L38 | no measured battery figure; no numeric trip start/stop thresholds; no alignment platform guide | L38:116-118 |

## 8. Items from the two learning records about workspace layout, crates, testing, sensing (as asked)

Workspace and crates (L36 "What I now hold"):
- L36:32 — "a virtual root manifest with `members = ["crates/*"]`, every crate one level deep, folder name = crate name, internal crates at `version = "0.0.0"`, published crates kept apart (a `libs/` folder)".
- L36:33 — "`workspace.dependencies`, `workspace.package`, `workspace.lints`, e.g. `unsafe_code = "forbid"`; `[profile]`/`[patch]` live only at the root; a virtual workspace must set `resolver` explicitly".
- L36:35 — "Dependency direction is the main architectural invariant: inner crates ... know nothing of IO, protocol, serialization or build system; the outermost crate alone knows the wire protocol".
- L36:36 — rust-analyzer has three API boundaries; internal crates "never an API boundary".
- L36:37 — serialization is a boundary decision; give the edge its own serializable types.
- L36:38-40 — visibility (`pub(crate)`, `pub use`), public type rules, "parse, don't validate".
- L36:42-45 — error design: types near the unit of fallibility, `#[non_exhaustive]` struct + kind enum, explicit `map_err` at layer boundaries, enum vs opaque.
- L36:47-48 — ports and adapters in Rust: trait ports, adapters wrap crates, `main` only wires.
- L36:57-58 — shared core: Crux Event/Model/ViewModel; UniFFI objects `Arc`, `Send + Sync`, no `&mut self`, error enums become exceptions, async has "no built-in cancellation".
- L36:84-87 — Mozilla megazord vs Crux; "Cargo.lock checked in and `--locked`; cargo-audit on every PR; a licence check; adding a new dependency is a big deal"; Crux `staticlib`/`cdylib`/`lib`.
Testing (L36:54-56): see section 5 above.
Sensing (L38): Android sensors in background banned since Android 9, FGS `location` needed (L38:98); accelerometer 50 Hz, SENSOR_DELAY_GAME, 200 Hz cap, HIGH_SAMPLING_RATE_SENSORS above (L38:50); accelerometer about 10x less power than other motion sensors, FIFO batching (L38:100); Activity Recognition Transition API IN_VEHICLE, latency unpublished (L38:82); battery % per hour unknown (L38:106); OEM background killing (L38:102); alignment constants from patents, partly summary-only (L38:60-62, L38:118); Damoov threshold pages conflict (L38:68). No sensing crate is named.

DONE Sat Dec  5 20:32:43 PST 2026
