# My Driver: module map

Written 2026-12-05 by a Sonnet build helper from P09's decision record (`docs\plan\work\P09\decision-record.md`, P9-1 to P9-15, cited "P9-n"), ADR-009 AD-3 and `docs\architecture\ARCHITECTURE.md` section 3 (cited "ARCH §n"). It changes no decision. DEFINITION §3 (`docs\product\DEFINITION.md`) is the source of the 292 R1 rows. Shared-file rule (P9-7): this file has **one block per crate**; a unit edits only its own crate's block.

## 1. Rules of the map

- 30 crates: `md-types` (layer 0), 17 domain crates (layer 1: records, identity, integrity, attendance, location, maps, fuel, face, flags, ledger, rewards, notify, sync, sensing, workflow, consent, traffic), `md-core` (layer 2), 10 adapters (layer 3: wire, store-sqlite, store-pg, ffi, server, relay, push, archive, mapbuild, face-litert) and `xtask`. A crate depends only on lower layers (ARCH §3, §8 item 2).
- One owner per crate means one **owner unit set**: each unit owns named module files; no two units own the same file (the `md-skeleton` xtask test checks that every module file has exactly one owning unit, P9-7). Unit names, waves and rows are in P9-8 and `docs\plan\BUILD-PLAN.md`.
- Every crate's `lib.rs`, `Cargo.toml` and module files are created by `md-skeleton`; port traits live in each crate's `ports.rs` (written only by `md-c-ports`) with an in-memory fake in its `testkit` module (feature `testkit`, additive) (P9-7).
- Test naming (P9-10): every R1 row has one test function named after its id, lowercase with an underscore (`mov_009`, `int_06`, `g_17`), in `crates/<crate>/tests/it/<unit-suffix>.rs`, where the suffix is the unit name without `md-` and with `_` for `-` (`md-attendance-duty` gives `attendance_duty.rs`); the criterion sentence is its doc comment. `tests/it/main.rs` lists one sorted `mod` line per unit. A row with two owners has its test in the primary crate's unit; the other crates test only their part.
- "Ev" = device, field or Play criterion (P9-10, R3 §4): a host test of the logic part with fixtures, `#[ignore = "fixture: <name> pending (evidence row)"]` where the fixture set does not exist, and an entry in the build plan's evidence list.
- Red lines RL-01..RL-27 each get one invariant test, in `xtask` where structural, else in the owning crate (P9-10).
- Unit-name `md-skeleton` owns `md-types` (all of it) and `xtask`; `md-c-records`, `md-c-ports`, `md-c-wire` are contract units.

## 2. Decision rows for crates beyond AD-3's 26 (AD-3 requires a row)

| Crate | Decision | Reason | Source |
|---|---|---|---|
| `md-workflow` | New layer-1 crate: checklist templates and versions, schedules (DAILY/WEEKLY/MONTHLY), instances, forward-only wizard state, errands and their transition table, waivers, pending-review items (WF-16..WF-29, WF-38, WF-39). | 37 WF rows fit no AD-3 crate; one writer per bounded context. | P9-2 |
| `md-consent` | New layer-1 crate: notice texts (versioned, hashed, English and Urdu), granular hash-chained consent log with ordering guard, monitoring-clause contract record, under-18 refusal, self-export and household export shapes, retention deadlines as data (PRV rows not owned elsewhere). | Privacy rows would otherwise spread over `md-identity` and adapters. | P9-2 |
| `md-traffic` | New layer-1 crate: alert relevance to a car's corridor (H3 cells), dedupe, expiry, owner-side wording, fleet per-edge speed aggregation (TRAF-001..005). **At risk** (P37-1): built on its default path only, our own fleet as the source. | One owner for TRAF. | P9-2 |
| `md-face-litert` | New layer-3 adapter, `unsafe` FFI to the LiteRT C API behind the `FaceMatcher` port; built only in the Android rows (gated on the user's install OK); loads `rust-unsafe-ffi`. No LiteRT, ONNX Runtime or other native ML code in the host build. Its size is measured by the `md-x-size` row (fail above 40 MB base install); fallback ONNX Runtime behind the same port (OPEN-RISKS AS-6). | Keeps the host build free of native downloads; the port makes the binding a late, swappable decision. | P9-5 |
| `md-sensing` (score) | Not a new crate: owns `DrivingEvent`, `TripDrivingSummary` **and** the weekly driving score (module `score`, a pure function of signed summaries; OR-9). Compiled into every build; only `md-core` employer-role and server use cases call it; the driver role never calls it (OR-1). An `xtask` test checks no driver-role use case in `md-core` references `md_sensing::score`. The score feeds neither pay nor rewards in R1 (ADR-008 D6). | One context owns the event types and the function over them. | P9-3 |
| Log form (OR-8) | Layered, not a crate: per-device previous-record hash chain (`md-records`), per-household append-only Merkle log with RFC 9162 hashing (`md-records` module `merkle`, pure), tree heads signed by `md-server` through a `ServerSigner` port, each envelope quoting the latest tree head seen. | The two forms answer different attacks. | P9-4 |

Hours and duty rules sit in `md-attendance`; the evidence-gap report and the needs-attention digest in `md-flags`; WF-35 hand-over in `md-ledger` (P9-2). `MediaStore` is the storage port, `MediaCapture` the shell capture trait (OR-6).

## 3. Crate blocks

Format per block: layer; owner unit(s) (wave); modules; ports; invariants; R1 rows owned (primary count; ids in section 4). Modules marked "(skeleton)" are pre-declared empty files with a header comment naming the owning unit.

### md-types (layer 0)
- Owner unit: `md-skeleton` (wave 0, whole crate).
- Modules: ids, money, time, geometry newtypes, shared thresholds constants (WF-27).
- Ports: none. No IO, no serde (AD-2, AD-6).
- Invariants: `Money` is integer PKR minor units with checked arithmetic, never a float (ARCH §8 item 8).
- R1 rows owned: 1 (WF-27).

### md-records (layer 1)
- Owner units: `md-c-records` (wave 1, contract: envelope, canonical CBOR on `minicbor`'s encoder with no serde, per-device chain, `merkle` module, sealed `RecordKind` trait, record-type tag ranges allocated per crate, projection and upcaster traits); `md-records-log` (wave 3: log, projections, upcasters).
- Ports: `Store` (declared in `ports.rs`).
- Invariants: one envelope; idempotent apply on `(device_id, seq)`; upcasters, no in-place migration; no side effects on replay; blobs outside the log (ARCH §6, §8 items 9-10). Tag ranges are never edited by another crate.
- R1 rows owned: 16.

### md-identity (layer 1)
- Owner units: `md-identity-enrol` (wave 3; passkey, invite or QR, new device, revocation; untrusted input, loads security skill); `md-identity-roles` (wave 3; households, roles owner/delegate/driver, driver profile PROF).
- Ports: `SignInChannel` (declared, no R1 adapter), `SecureKeyStore` (shell trait mirror).
- Invariants: enrolment and approvals are pure handshake records; signing is behind the port.
- R1 rows owned: 9.

### md-integrity (layer 1)
- Owner unit: `md-integrity` (wave 3; build-invariant; untrusted input).
- Modules: attestation verifier, assurance levels, three-state geofence verdict, Wi-Fi corroboration, clock-trust windows, release signing pin.
- Invariants: attestation is evidence, not a gate; no check blocks a field action; each yields a flag (INT-24).
- R1 rows owned: 16.

### md-attendance (layer 1)
- Owner units: `md-attendance-duty` (wave 3: duty, presence, geofence, stops, trips, places); `md-attendance-hours` (wave 3: shifts, rule sets, hours, `classify_day`, leave, approval revisions).
- Ports: `GeofenceSource` mirror; `Clock`.
- Invariants: geometry logic here; platform fences only wake; hours carry minutes, no rounding (WF-12); corrections are new events.
- R1 rows owned: 38.

### md-location (layer 1)
- Owner unit: `md-location` (wave 3: trail cleaning, compression, sealed chunks of about 5 min or 300 samples, sampler state).
- Ports: `LocationSource` mirror.
- R1 rows owned: 7.

### md-maps (layer 1)
- Owner units: `md-maps-pack` (wave 3: road pack and place-index readers); `md-maps-match` (wave 3: HMM matcher, bounded A*, speed limits, distance, bearing, parked fix).
- Invariants: no Google Maps cloud API (MOV-046); in-house path-sum distance.
- R1 rows owned: 12.

### md-fuel (layer 1)
- Owner unit: `md-fuel` (wave 3). Fuel events, vehicles, odometer intervals, baselines, gap and statistical flags, price check.
- R1 rows owned: 19.

### md-face (layer 1)
- Owner unit: `md-face` (wave 3). Face-check flow, liveness, attempts, local check records, retention data; matching behind the `FaceMatcher` port (embedding in, score out).
- Ports: `FaceMatcher`, `CameraFrames` mirror.
- Invariants: no LiteRT or ONNX code in this crate or the host build (P9-5).
- R1 rows owned: 17.

### md-flags (layer 1)
- Owner units: `md-flags-engine` (wave 3: one flag engine, evidence then employer confirms then deduction record); `md-flags-evidence` (wave 3: evidence-gap report, needs-attention digest, evidence packages, citations kept).
- Invariants: every flag goes to the employer; nothing deducted automatically (UR-10); runs on employer phone and server only, never produces verdicts on the driver's phone (ARCH §8 item 12).
- R1 rows owned: 15.

### md-ledger (layer 1)
- Owner units: `md-ledger-book` (wave 3: two-sided money, advances, loans, G ledger rules); `md-ledger-pay` (wave 3, build-invariant: the pure pay function, final pay, rounding rule, pay run, WF-35 hand-over).
- Ports: `PaymentRail`.
- Invariants: pay logic exists once; feature-set parity test `phone` against `server` (AD-10); money events written only by employer-role devices; one rounding rule (G-25).
- R1 rows owned: 51.

### md-rewards (layer 1)
- Owner unit: `md-rewards` (wave 3). Own-past progress, baselines, goals, streaks, rewards as pending ledger entries; room for the league (UR-6).
- R1 rows owned: 12.

### md-notify (layer 1)
- Owner units: `md-notify-outbox` (wave 3: outbox model and message building); `md-notify-watchdog` (wave 3: ranked owner watchdog, three tiers, grouping).
- Ports: `Notifier` mirror, `WakeChannel`.
- R1 rows owned: 12.

### md-sync (layer 1)
- Owner unit: `md-sync` (wave 3; untrusted input). Sans-IO sync protocol: version vectors, cursor pull, message building, retry and backoff; shell moves bytes.
- Ports: `NetTransport` mirror.
- R1 rows owned: 3.

### md-sensing (layer 1)
- Owner units: `md-sensing-detect` (wave 3: phone-to-car alignment, harsh events, speeding); `md-sensing-score` (wave 3: trip summary, weekly driving score in module `score`, OR-9, P9-3).
- Ports: `MotionSensorSource`, `ActivitySource` mirrors.
- Invariants: raw accelerometer samples never stored or uploaded; the driver role never calls `score`.
- R1 rows owned: 6.

### md-workflow (layer 1; decision row above)
- Owner units: `md-workflow-checklists` (wave 3: templates, schedules, instances, wizard); `md-workflow-errands` (wave 3: errands, transitions, waivers, pending review).
- Invariants: no free text or voice explanation from the driver (WF-29).
- R1 rows owned: 15 primary (plus WF-01..04 owned by `md-records`).

### md-consent (layer 1; decision row above)
- Owner unit: `md-consent` (wave 3). R1 rows owned: 11.

### md-traffic (layer 1; decision row above)
- Owner unit: `md-traffic` (wave 3; at risk, default path). R1 rows owned: 5.

### md-core (layer 2)
- Owner units: `md-core-driver` (wave 4: driver-role use cases); `md-core-employer` (wave 4: employer-role use cases including flags, pay, score); `md-core-session` (wave 4: `Core`, `Session`, `Store` objects, effects, transactions).
- Ports: the twelve shell traits mirrored in `md-core::ports`: `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaCapture`, `Telephony`, `GeofenceSource`, `ActivitySource`, `WifiSource`, `CameraFrames`.
- Invariants: synchronous, no Tokio, no Rust HTTP/TLS stack (ARCH §8 item 18); no driver-role use case references `md_sensing::score`.
- R1 rows owned: 12 (orchestration rows, device-shell items, views).

### md-wire (layer 3)
- Owner units: `md-c-wire` (wave 2, contract: `/v1` route list, DTO structs, problem+json, PostgreSQL migration numbers allocated per adapter area, SQLite schema version table); `md-wire-codec` (wave 3: hand conversions, untrusted input).
- Invariants: serde lives here only (and `md-ffi`, `md-server`, `xtask`); domain types do not derive `Serialize`.
- R1 rows owned: 0 (carries wire for others).

### md-store-sqlite (layer 3)
- Owner unit: `md-store-sqlite` (wave 3; `unsafe` statement, loads unsafe skill). `records.db` (synchronous FULL), `telemetry.db` (NORMAL), WAL, SQLite 3.51.3 or later asserted by test.
- R1 rows owned: 0 (secondary for FUEL-017, FUEL-028, WF-32, MOV-036).

### md-store-pg (layer 3)
- Owner unit: `md-store-pg` (wave 3; async; PostgreSQL tests gated by `MD_PG_URL`, download item D2). Row-level security, ENABLE and FORCE, non-owner role, `SET LOCAL` per transaction.
- R1 rows owned: 1 (G-16).

### md-ffi (layer 3)
- Owner unit: `md-ffi` (wave 5; loads unsafe and security skills). The single UniFFI cdylib and staticlib; the only crate that knows UniFFI; catches unwinds at each export; `unsafe` allowed here with a statement.
- R1 rows owned: 0.

### md-server (layer 3)
- Owner units: `md-server-edge` (wave 3: axum edge stack, auth, RLS tenant setting, jobs table); `md-server-api` (wave 5: route handlers, tree-head signing through `ServerSigner`).
- Invariants: the server never authors household content; tokio only here and in adapters.
- R1 rows owned: 5 (PRV-001, G-36, G-48, G-49 by edge; INT-09 by api).

### md-relay (layer 3)
- Owner unit: `md-relay` (wave 3; async). WebSocket relay, duty sockets, latest-value channel per car, no history.
- R1 rows owned: 2.

### md-push (layer 3)
- Owner unit: `md-push` (wave 3; async). FCM and APNs wake-only senders. R1 rows owned: 0 (secondary for WATCH-006).

### md-archive (layer 3)
- Owner unit: `md-archive` (wave 3; async). Storage host and object storage, per-object encryption, retention jobs. R1 rows owned: 5.

### md-mapbuild (layer 3)
- Owner unit: `md-mapbuild` (wave 3). OSM PBF to road pack and place index. R1 rows owned: 0 (secondary for MOV-038, MOV-048).

### md-face-litert (layer 3; decision row above)
- Owner unit: `md-face-litert` (gated Android row; `unsafe` FFI). R1 rows owned: 0 (secondary for FACE-04, 05, 14).

### xtask (tooling)
- Owner unit: `md-skeleton` (invariant tests of ARCH §8, dependency direction, no serde or anyhow in domain crates, no `aws-lc-sys` or `openssl-sys` in `Cargo.lock`, score-reference check, one owner per module file, Cargo.lock scan for analytics SDKs).
- R1 rows owned: 2 (MOV-046, PRV-010).

## 4. R1 requirement-id table (292 rows)

Each id has exactly one primary crate and unit. Orchestration-only rows and rows whose device part is not a cargo test sit in `md-core` or are marked Ev. Primary row counts: md-ledger 51, md-attendance 38, md-face 17, md-integrity 16, md-records 16, md-fuel 19, md-flags 15, md-workflow 15, md-core 12, md-maps 12, md-notify 12, md-rewards 12, md-consent 11, md-identity 9, md-location 7, md-sensing 6, md-archive 5, md-server 5, md-traffic 5, md-sync 3, md-relay 2, xtask 2, md-types 1, md-store-pg 1 (total 292).

| Id | Crate (primary) | Unit | Other crates | Test function | Test file | Ev |
|---|---|---|---|---|---|---|
| MOV-001 | md-attendance | md-attendance-duty | md-core | mov_001 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-002 | md-attendance | md-attendance-duty | md-core | mov_002 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-003 | md-attendance | md-attendance-duty |  | mov_003 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-004 | md-core | md-core-driver |  | mov_004 | crates/md-core/tests/it/core_driver.rs | E |
| MOV-005 | md-core | md-core-driver |  | mov_005 | crates/md-core/tests/it/core_driver.rs | E |
| MOV-006 | md-location | md-location |  | mov_006 | crates/md-location/tests/it/location.rs |  |
| MOV-007 | md-location | md-location |  | mov_007 | crates/md-location/tests/it/location.rs |  |
| MOV-008 | md-location | md-location | md-core | mov_008 | crates/md-location/tests/it/location.rs |  |
| MOV-009 | md-attendance | md-attendance-duty |  | mov_009 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-010 | md-attendance | md-attendance-duty |  | mov_010 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-011 | md-attendance | md-attendance-duty |  | mov_011 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-012 | md-maps | md-maps-match | md-attendance | mov_012 | crates/md-maps/tests/it/maps_match.rs |  |
| MOV-013 | md-maps | md-maps-match | md-location | mov_013 | crates/md-maps/tests/it/maps_match.rs |  |
| MOV-014 | md-attendance | md-attendance-duty | md-core | mov_014 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-015 | md-attendance | md-attendance-duty |  | mov_015 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-016 | md-attendance | md-attendance-duty | md-core | mov_016 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-017 | md-attendance | md-attendance-duty |  | mov_017 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-018 | md-attendance | md-attendance-duty | md-integrity | mov_018 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-019 | md-attendance | md-attendance-duty | md-core | mov_019 | crates/md-attendance/tests/it/attendance_duty.rs | E |
| MOV-020 | md-integrity | md-integrity | md-attendance | mov_020 | crates/md-integrity/tests/it/integrity.rs |  |
| MOV-021 | md-integrity | md-integrity |  | mov_021 | crates/md-integrity/tests/it/integrity.rs |  |
| MOV-022 | md-attendance | md-attendance-duty |  | mov_022 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-023 | md-attendance | md-attendance-duty |  | mov_023 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-024 | md-attendance | md-attendance-duty |  | mov_024 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-025 | md-attendance | md-attendance-duty | md-core | mov_025 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-026 | md-core | md-core-employer |  | mov_026 | crates/md-core/tests/it/core_employer.rs |  |
| MOV-027 | md-attendance | md-attendance-hours |  | mov_027 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| MOV-028 | md-attendance | md-attendance-hours |  | mov_028 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| MOV-029 | md-attendance | md-attendance-hours |  | mov_029 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| MOV-030 | md-attendance | md-attendance-hours | md-records | mov_030 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| MOV-031 | md-attendance | md-attendance-duty | md-location | mov_031 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-032 | md-attendance | md-attendance-duty |  | mov_032 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-033 | md-flags | md-flags-engine | md-location | mov_033 | crates/md-flags/tests/it/flags_engine.rs |  |
| MOV-034 | md-core | md-core-driver |  | mov_034 | crates/md-core/tests/it/core_driver.rs |  |
| MOV-035 | md-relay | md-relay | md-core | mov_035 | crates/md-relay/tests/it/relay.rs |  |
| MOV-036 | md-archive | md-archive | md-store-sqlite | mov_036 | crates/md-archive/tests/it/archive.rs |  |
| MOV-037 | md-location | md-location |  | mov_037 | crates/md-location/tests/it/location.rs |  |
| MOV-038 | md-maps | md-maps-pack | md-mapbuild | mov_038 | crates/md-maps/tests/it/maps_pack.rs |  |
| MOV-039 | md-core | md-core-driver |  | mov_039 | crates/md-core/tests/it/core_driver.rs | E |
| MOV-040 | md-core | md-core-driver |  | mov_040 | crates/md-core/tests/it/core_driver.rs | E |
| MOV-041 | md-notify | md-notify-outbox |  | mov_041 | crates/md-notify/tests/it/notify_outbox.rs |  |
| MOV-042 | md-core | md-core-employer | md-attendance | mov_042 | crates/md-core/tests/it/core_employer.rs |  |
| MOV-043 | md-attendance | md-attendance-duty |  | mov_043 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-045 | md-ledger | md-ledger-pay | md-sync | mov_045 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| MOV-046 | xtask | md-skeleton |  | mov_046 | crates/xtask/tests/it/skeleton.rs |  |
| MOV-047 | md-attendance | md-attendance-duty |  | mov_047 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| MOV-048 | md-maps | md-maps-pack | md-mapbuild | mov_048 | crates/md-maps/tests/it/maps_pack.rs |  |
| MOV-049 | md-core | md-core-driver |  | mov_049 | crates/md-core/tests/it/core_driver.rs |  |
| INT-01 | md-identity | md-identity-enrol | md-integrity | int_01 | crates/md-identity/tests/it/identity_enrol.rs |  |
| INT-02 | md-integrity | md-integrity | md-server | int_02 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-03 | md-integrity | md-integrity | md-server | int_03 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-04 | md-integrity | md-integrity | md-identity | int_04 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-06 | md-records | md-c-records |  | int_06 | crates/md-records/tests/it/c_records.rs |  |
| INT-07 | md-records | md-c-records | md-relay, md-server | int_07 | crates/md-records/tests/it/c_records.rs |  |
| INT-08 | md-records | md-c-records | md-integrity | int_08 | crates/md-records/tests/it/c_records.rs |  |
| INT-09 | md-server | md-server-api | md-records | int_09 | crates/md-server/tests/it/server_api.rs |  |
| INT-10 | md-integrity | md-integrity |  | int_10 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-11 | md-location | md-location | md-integrity | int_11 | crates/md-location/tests/it/location.rs |  |
| INT-12 | md-flags | md-flags-engine | md-integrity, md-core | int_12 | crates/md-flags/tests/it/flags_engine.rs |  |
| INT-13 | md-flags | md-flags-evidence | md-records | int_13 | crates/md-flags/tests/it/flags_evidence.rs |  |
| INT-14 | md-integrity | md-integrity |  | int_14 | crates/md-integrity/tests/it/integrity.rs | E |
| INT-15 | md-integrity | md-integrity |  | int_15 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-16 | md-identity | md-identity-enrol | md-records | int_16 | crates/md-identity/tests/it/identity_enrol.rs |  |
| INT-17 | md-integrity | md-integrity |  | int_17 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-21 | md-integrity | md-integrity |  | int_21 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-22 | md-integrity | md-integrity |  | int_22 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-23 | md-integrity | md-integrity |  | int_23 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-24 | md-integrity | md-integrity | md-core | int_24 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-25 | md-attendance | md-attendance-duty | md-integrity | int_25 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| INT-26 | md-integrity | md-integrity |  | int_26 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-27 | md-integrity | md-integrity | md-fuel | int_27 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-28 | md-integrity | md-integrity | md-location | int_28 | crates/md-integrity/tests/it/integrity.rs |  |
| INT-29 | md-records | md-records-log |  | int_29 | crates/md-records/tests/it/records_log.rs |  |
| INT-31 | md-flags | md-flags-evidence | md-records | int_31 | crates/md-flags/tests/it/flags_evidence.rs |  |
| INT-32 | md-flags | md-flags-engine |  | int_32 | crates/md-flags/tests/it/flags_engine.rs |  |
| INT-33 | md-flags | md-flags-engine | md-integrity | int_33 | crates/md-flags/tests/it/flags_engine.rs |  |
| FUEL-001 | md-fuel | md-fuel |  | fuel_001 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-002 | md-fuel | md-fuel | md-integrity | fuel_002 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-003 | md-fuel | md-fuel |  | fuel_003 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-004 | md-fuel | md-fuel |  | fuel_004 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-005 | md-maps | md-maps-match | md-fuel | fuel_005 | crates/md-maps/tests/it/maps_match.rs |  |
| FUEL-006 | md-fuel | md-fuel |  | fuel_006 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-007 | md-fuel | md-fuel |  | fuel_007 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-008 | md-fuel | md-fuel |  | fuel_008 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-009 | md-fuel | md-fuel |  | fuel_009 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-010 | md-fuel | md-fuel |  | fuel_010 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-011 | md-fuel | md-fuel | md-flags | fuel_011 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-012 | md-fuel | md-fuel | md-flags | fuel_012 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-013 | md-flags | md-flags-engine | md-ledger, md-fuel | fuel_013 | crates/md-flags/tests/it/flags_engine.rs |  |
| FUEL-014 | md-notify | md-notify-outbox | md-fuel | fuel_014 | crates/md-notify/tests/it/notify_outbox.rs |  |
| FUEL-015 | md-fuel | md-fuel | md-core | fuel_015 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-016 | md-fuel | md-fuel | md-records | fuel_016 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-017 | md-archive | md-archive | md-store-sqlite | fuel_017 | crates/md-archive/tests/it/archive.rs |  |
| FUEL-018 | md-fuel | md-fuel |  | fuel_018 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-019 | md-maps | md-maps-match |  | fuel_019 | crates/md-maps/tests/it/maps_match.rs |  |
| FUEL-023 | md-maps | md-maps-match |  | fuel_023 | crates/md-maps/tests/it/maps_match.rs |  |
| FUEL-024 | md-maps | md-maps-match | md-integrity | fuel_024 | crates/md-maps/tests/it/maps_match.rs |  |
| FUEL-025 | md-location | md-location | md-maps | fuel_025 | crates/md-location/tests/it/location.rs |  |
| FUEL-026 | md-fuel | md-fuel |  | fuel_026 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-027 | md-fuel | md-fuel |  | fuel_027 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-028 | md-fuel | md-fuel | md-store-sqlite | fuel_028 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-029 | md-fuel | md-fuel | md-ledger | fuel_029 | crates/md-fuel/tests/it/fuel.rs |  |
| FUEL-034 | md-sync | md-sync | md-archive, md-server | fuel_034 | crates/md-sync/tests/it/sync.rs |  |
| FUEL-038 | md-fuel | md-fuel | md-attendance | fuel_038 | crates/md-fuel/tests/it/fuel.rs |  |
| FACE-01 | md-face | md-face |  | face_01 | crates/md-face/tests/it/face.rs |  |
| FACE-02 | md-consent | md-consent | md-face | face_02 | crates/md-consent/tests/it/consent.rs |  |
| FACE-03 | md-face | md-face | md-identity | face_03 | crates/md-face/tests/it/face.rs |  |
| FACE-04 | md-face | md-face | md-face-litert | face_04 | crates/md-face/tests/it/face.rs |  |
| FACE-05 | md-face | md-face | md-face-litert | face_05 | crates/md-face/tests/it/face.rs | E |
| FACE-06 | md-face | md-face |  | face_06 | crates/md-face/tests/it/face.rs |  |
| FACE-07 | md-face | md-face | md-core | face_07 | crates/md-face/tests/it/face.rs |  |
| FACE-08 | md-face | md-face |  | face_08 | crates/md-face/tests/it/face.rs |  |
| FACE-09 | md-face | md-face | md-flags | face_09 | crates/md-face/tests/it/face.rs |  |
| FACE-10 | md-face | md-face | md-flags | face_10 | crates/md-face/tests/it/face.rs |  |
| FACE-11 | md-face | md-face |  | face_11 | crates/md-face/tests/it/face.rs |  |
| FACE-12 | md-face | md-face | md-archive | face_12 | crates/md-face/tests/it/face.rs |  |
| FACE-13 | md-face | md-face |  | face_13 | crates/md-face/tests/it/face.rs |  |
| FACE-14 | md-face | md-face | md-face-litert | face_14 | crates/md-face/tests/it/face.rs | E |
| FACE-15 | md-face | md-face |  | face_15 | crates/md-face/tests/it/face.rs | E |
| FACE-16 | md-face | md-face |  | face_16 | crates/md-face/tests/it/face.rs |  |
| FACE-20 | md-face | md-face | md-flags | face_20 | crates/md-face/tests/it/face.rs |  |
| FACE-21 | md-flags | md-flags-engine | md-face | face_21 | crates/md-flags/tests/it/flags_engine.rs |  |
| WF-01 | md-records | md-records-log | md-workflow | wf_01 | crates/md-records/tests/it/records_log.rs |  |
| WF-02 | md-records | md-records-log |  | wf_02 | crates/md-records/tests/it/records_log.rs |  |
| WF-03 | md-records | md-c-records |  | wf_03 | crates/md-records/tests/it/c_records.rs |  |
| WF-04 | md-records | md-records-log |  | wf_04 | crates/md-records/tests/it/records_log.rs |  |
| WF-05 | md-attendance | md-attendance-hours |  | wf_05 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-06 | md-attendance | md-attendance-hours |  | wf_06 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-07 | md-attendance | md-attendance-hours |  | wf_07 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-08 | md-attendance | md-attendance-hours |  | wf_08 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-09 | md-attendance | md-attendance-hours |  | wf_09 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-10 | md-attendance | md-attendance-hours |  | wf_10 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-11 | md-attendance | md-attendance-hours |  | wf_11 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-12 | md-attendance | md-attendance-hours |  | wf_12 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-13 | md-attendance | md-attendance-hours | md-flags | wf_13 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-14 | md-attendance | md-attendance-hours |  | wf_14 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-15 | md-attendance | md-attendance-hours |  | wf_15 | crates/md-attendance/tests/it/attendance_hours.rs |  |
| WF-16 | md-workflow | md-workflow-checklists |  | wf_16 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-17 | md-workflow | md-workflow-checklists |  | wf_17 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-18 | md-workflow | md-workflow-checklists |  | wf_18 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-19 | md-workflow | md-workflow-checklists |  | wf_19 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-20 | md-workflow | md-workflow-checklists |  | wf_20 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-21 | md-workflow | md-workflow-checklists |  | wf_21 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-22 | md-workflow | md-workflow-errands | md-workflow | wf_22 | crates/md-workflow/tests/it/workflow_errands.rs |  |
| WF-23 | md-workflow | md-workflow-checklists |  | wf_23 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-24 | md-workflow | md-workflow-checklists |  | wf_24 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-25 | md-workflow | md-workflow-checklists |  | wf_25 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-26 | md-workflow | md-workflow-checklists |  | wf_26 | crates/md-workflow/tests/it/workflow_checklists.rs |  |
| WF-27 | md-types | md-skeleton |  | wf_27 | crates/md-types/tests/it/skeleton.rs |  |
| WF-28 | md-workflow | md-workflow-errands |  | wf_28 | crates/md-workflow/tests/it/workflow_errands.rs |  |
| WF-29 | md-workflow | md-workflow-errands | md-types | wf_29 | crates/md-workflow/tests/it/workflow_errands.rs |  |
| WF-30 | md-flags | md-flags-evidence | md-attendance | wf_30 | crates/md-flags/tests/it/flags_evidence.rs |  |
| WF-31 | md-flags | md-flags-evidence |  | wf_31 | crates/md-flags/tests/it/flags_evidence.rs |  |
| WF-32 | md-flags | md-flags-evidence | md-store-sqlite | wf_32 | crates/md-flags/tests/it/flags_evidence.rs |  |
| WF-33 | md-flags | md-flags-engine | md-ledger, md-notify | wf_33 | crates/md-flags/tests/it/flags_engine.rs |  |
| WF-34 | md-flags | md-flags-evidence |  | wf_34 | crates/md-flags/tests/it/flags_evidence.rs |  |
| WF-35 | md-ledger | md-ledger-pay | md-attendance, md-flags | wf_35 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| WF-38 | md-workflow | md-workflow-errands |  | wf_38 | crates/md-workflow/tests/it/workflow_errands.rs |  |
| WF-39 | md-workflow | md-workflow-errands |  | wf_39 | crates/md-workflow/tests/it/workflow_errands.rs |  |
| PAY-001 | md-ledger | md-ledger-book |  | pay_001 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-002 | md-ledger | md-ledger-book |  | pay_002 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-003 | md-ledger | md-ledger-book |  | pay_003 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-004 | md-ledger | md-ledger-book | md-types | pay_004 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-005 | md-ledger | md-ledger-book |  | pay_005 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-006 | md-sync | md-sync | md-ledger | pay_006 | crates/md-sync/tests/it/sync.rs |  |
| PAY-007 | md-ledger | md-ledger-book |  | pay_007 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-008 | md-ledger | md-ledger-pay |  | pay_008 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-009 | md-ledger | md-ledger-pay |  | pay_009 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-010 | md-ledger | md-ledger-pay |  | pay_010 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-011 | md-ledger | md-ledger-book |  | pay_011 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-012 | md-ledger | md-ledger-book | md-flags | pay_012 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-013 | md-ledger | md-ledger-book |  | pay_013 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-014 | md-ledger | md-ledger-book |  | pay_014 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-015 | md-ledger | md-ledger-book | md-rewards | pay_015 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-017 | md-ledger | md-ledger-pay |  | pay_017 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-019 | md-ledger | md-ledger-book |  | pay_019 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-020 | md-ledger | md-ledger-book |  | pay_020 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-021 | md-ledger | md-ledger-pay | md-archive | pay_021 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-025 | md-archive | md-archive |  | pay_025 | crates/md-archive/tests/it/archive.rs |  |
| PAY-026 | md-records | md-records-log | md-ledger | pay_026 | crates/md-records/tests/it/records_log.rs |  |
| PAY-027 | md-records | md-records-log | md-ledger | pay_027 | crates/md-records/tests/it/records_log.rs |  |
| PAY-028 | md-records | md-records-log |  | pay_028 | crates/md-records/tests/it/records_log.rs |  |
| PAY-029 | md-records | md-records-log | md-relay | pay_029 | crates/md-records/tests/it/records_log.rs |  |
| PAY-031 | md-ledger | md-ledger-pay |  | pay_031 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-032 | md-ledger | md-ledger-book |  | pay_032 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-033 | md-ledger | md-ledger-book |  | pay_033 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-034 | md-notify | md-notify-watchdog | md-ledger | pay_034 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| PAY-035 | md-ledger | md-ledger-book |  | pay_035 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-036 | md-ledger | md-ledger-book |  | pay_036 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-037 | md-ledger | md-ledger-book |  | pay_037 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-038 | md-ledger | md-ledger-pay | md-flags | pay_038 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-039 | md-ledger | md-ledger-pay |  | pay_039 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PAY-041 | md-ledger | md-ledger-book |  | pay_041 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-042 | md-ledger | md-ledger-book |  | pay_042 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-043 | md-ledger | md-ledger-book | md-identity | pay_043 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PAY-044 | md-ledger | md-ledger-pay | md-notify | pay_044 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| RWD-01 | md-rewards | md-rewards |  | rwd_01 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-02 | md-rewards | md-rewards |  | rwd_02 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-03 | md-rewards | md-rewards |  | rwd_03 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-04 | md-rewards | md-rewards |  | rwd_04 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-05 | md-rewards | md-rewards |  | rwd_05 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-06 | md-rewards | md-rewards | md-ledger | rwd_06 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-07 | md-rewards | md-rewards |  | rwd_07 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-08 | md-rewards | md-rewards | md-ledger | rwd_08 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-09 | md-rewards | md-rewards | md-notify | rwd_09 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-10 | md-rewards | md-rewards | md-core | rwd_10 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-18 | md-archive | md-archive |  | rwd_18 | crates/md-archive/tests/it/archive.rs |  |
| RWD-19 | md-core | md-core-driver | md-rewards | rwd_19 | crates/md-core/tests/it/core_driver.rs |  |
| RWD-20 | md-core | md-core-driver | md-rewards, md-ledger | rwd_20 | crates/md-core/tests/it/core_driver.rs |  |
| RWD-21 | md-rewards | md-rewards |  | rwd_21 | crates/md-rewards/tests/it/rewards.rs |  |
| RWD-22 | md-rewards | md-rewards |  | rwd_22 | crates/md-rewards/tests/it/rewards.rs |  |
| PRV-001 | md-server | md-server-edge | md-store-pg | prv_001 | crates/md-server/tests/it/server_edge.rs |  |
| PRV-002 | md-identity | md-identity-roles |  | prv_002 | crates/md-identity/tests/it/identity_roles.rs |  |
| PRV-004 | md-consent | md-consent |  | prv_004 | crates/md-consent/tests/it/consent.rs |  |
| PRV-005 | md-consent | md-consent |  | prv_005 | crates/md-consent/tests/it/consent.rs |  |
| PRV-006 | md-consent | md-consent | md-flags | prv_006 | crates/md-consent/tests/it/consent.rs |  |
| PRV-007 | md-attendance | md-attendance-duty | md-location | prv_007 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| PRV-008 | md-core | md-core-driver |  | prv_008 | crates/md-core/tests/it/core_driver.rs |  |
| PRV-010 | xtask | md-skeleton |  | prv_010 | crates/xtask/tests/it/skeleton.rs |  |
| PRV-011 | md-ledger | md-ledger-book | md-flags | prv_011 | crates/md-ledger/tests/it/ledger_book.rs |  |
| PRV-012 | md-flags | md-flags-engine |  | prv_012 | crates/md-flags/tests/it/flags_engine.rs |  |
| PRV-014 | md-face | md-face | md-consent | prv_014 | crates/md-face/tests/it/face.rs |  |
| PRV-017 | md-consent | md-consent |  | prv_017 | crates/md-consent/tests/it/consent.rs |  |
| PRV-018 | md-consent | md-consent |  | prv_018 | crates/md-consent/tests/it/consent.rs |  |
| PRV-019 | md-consent | md-consent |  | prv_019 | crates/md-consent/tests/it/consent.rs |  |
| PRV-021 | md-consent | md-consent |  | prv_021 | crates/md-consent/tests/it/consent.rs | E |
| PRV-024 | md-consent | md-consent |  | prv_024 | crates/md-consent/tests/it/consent.rs |  |
| PRV-025 | md-consent | md-consent |  | prv_025 | crates/md-consent/tests/it/consent.rs |  |
| PRV-027 | md-archive | md-archive |  | prv_027 | crates/md-archive/tests/it/archive.rs |  |
| PRV-029 | md-consent | md-consent |  | prv_029 | crates/md-consent/tests/it/consent.rs |  |
| G-01 | md-ledger | md-ledger-pay |  | g_01 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-02 | md-ledger | md-ledger-pay | md-flags | g_02 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-04 | md-ledger | md-ledger-pay |  | g_04 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-05 | md-ledger | md-ledger-pay | md-sync | g_05 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-06 | md-ledger | md-ledger-book |  | g_06 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-07 | md-ledger | md-ledger-book |  | g_07 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-08 | md-ledger | md-ledger-book |  | g_08 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-09 | md-ledger | md-ledger-book |  | g_09 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-10 | md-ledger | md-ledger-book |  | g_10 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-11 | md-ledger | md-ledger-book |  | g_11 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-12 | md-ledger | md-ledger-book |  | g_12 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-13 | md-ledger | md-ledger-book |  | g_13 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-14 | md-ledger | md-ledger-pay |  | g_14 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-16 | md-store-pg | md-store-pg | md-ledger, md-store-sqlite | g_16 | crates/md-store-pg/tests/it/store_pg.rs |  |
| G-17 | md-records | md-c-records |  | g_17 | crates/md-records/tests/it/c_records.rs |  |
| G-18 | md-records | md-records-log |  | g_18 | crates/md-records/tests/it/records_log.rs |  |
| G-20 | md-records | md-records-log |  | g_20 | crates/md-records/tests/it/records_log.rs |  |
| G-21 | md-records | md-records-log |  | g_21 | crates/md-records/tests/it/records_log.rs |  |
| G-23 | md-ledger | md-ledger-book |  | g_23 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-24 | md-ledger | md-ledger-pay |  | g_24 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-25 | md-ledger | md-ledger-pay |  | g_25 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| G-36 | md-server | md-server-edge |  | g_36 | crates/md-server/tests/it/server_edge.rs |  |
| G-39 | md-flags | md-flags-engine |  | g_39 | crates/md-flags/tests/it/flags_engine.rs |  |
| G-40 | md-attendance | md-attendance-duty | md-integrity | g_40 | crates/md-attendance/tests/it/attendance_duty.rs |  |
| G-41 | md-sync | md-sync | md-core | g_41 | crates/md-sync/tests/it/sync.rs |  |
| G-45 | md-ledger | md-ledger-book | md-sync | g_45 | crates/md-ledger/tests/it/ledger_book.rs |  |
| G-48 | md-server | md-server-edge |  | g_48 | crates/md-server/tests/it/server_edge.rs | E |
| G-49 | md-server | md-server-edge |  | g_49 | crates/md-server/tests/it/server_edge.rs |  |
| G-52 | md-ledger | md-ledger-pay |  | g_52 | crates/md-ledger/tests/it/ledger_pay.rs |  |
| PROF-001 | md-identity | md-identity-roles | md-archive | prof_001 | crates/md-identity/tests/it/identity_roles.rs |  |
| PROF-002 | md-identity | md-identity-roles |  | prof_002 | crates/md-identity/tests/it/identity_roles.rs |  |
| PROF-003 | md-notify | md-notify-watchdog | md-identity | prof_003 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| PROF-004 | md-core | md-core-employer |  | prof_004 | crates/md-core/tests/it/core_employer.rs |  |
| PROF-007 | md-identity | md-identity-roles |  | prof_007 | crates/md-identity/tests/it/identity_roles.rs |  |
| PROF-008 | md-identity | md-identity-enrol |  | prof_008 | crates/md-identity/tests/it/identity_enrol.rs |  |
| PROF-009 | md-identity | md-identity-enrol |  | prof_009 | crates/md-identity/tests/it/identity_enrol.rs |  |
| PROF-010 | md-identity | md-identity-enrol |  | prof_010 | crates/md-identity/tests/it/identity_enrol.rs |  |
| DRIVE-001 | md-sensing | md-sensing-detect |  | drive_001 | crates/md-sensing/tests/it/sensing_detect.rs | E |
| DRIVE-002 | md-sensing | md-sensing-detect |  | drive_002 | crates/md-sensing/tests/it/sensing_detect.rs |  |
| DRIVE-003 | md-sensing | md-sensing-score |  | drive_003 | crates/md-sensing/tests/it/sensing_score.rs |  |
| DRIVE-004 | md-sensing | md-sensing-detect | md-flags | drive_004 | crates/md-sensing/tests/it/sensing_detect.rs |  |
| DRIVE-005 | md-sensing | md-sensing-detect |  | drive_005 | crates/md-sensing/tests/it/sensing_detect.rs | E |
| DRIVE-007 | md-sensing | md-sensing-score | md-core | drive_007 | crates/md-sensing/tests/it/sensing_score.rs |  |
| WATCH-001 | md-notify | md-notify-watchdog |  | watch_001 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-002 | md-notify | md-notify-watchdog |  | watch_002 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-003 | md-notify | md-notify-watchdog |  | watch_003 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-004 | md-notify | md-notify-watchdog |  | watch_004 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-005 | md-notify | md-notify-watchdog |  | watch_005 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-006 | md-notify | md-notify-outbox | md-push, md-relay | watch_006 | crates/md-notify/tests/it/notify_outbox.rs | E |
| WATCH-008 | md-notify | md-notify-watchdog | md-sync | watch_008 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| WATCH-009 | md-notify | md-notify-watchdog | md-core | watch_009 | crates/md-notify/tests/it/notify_watchdog.rs |  |
| TRAF-001 | md-traffic | md-traffic |  | traf_001 | crates/md-traffic/tests/it/traffic.rs |  |
| TRAF-002 | md-traffic | md-traffic |  | traf_002 | crates/md-traffic/tests/it/traffic.rs |  |
| TRAF-003 | md-traffic | md-traffic |  | traf_003 | crates/md-traffic/tests/it/traffic.rs |  |
| TRAF-004 | md-traffic | md-traffic |  | traf_004 | crates/md-traffic/tests/it/traffic.rs |  |
| TRAF-005 | md-traffic | md-traffic |  | traf_005 | crates/md-traffic/tests/it/traffic.rs |  |
| FIND-001 | md-maps | md-maps-match | md-relay, md-core | find_001 | crates/md-maps/tests/it/maps_match.rs | E |
| FIND-002 | md-location | md-location | md-core | find_002 | crates/md-location/tests/it/location.rs | E |
| FIND-003 | md-relay | md-relay | md-core | find_003 | crates/md-relay/tests/it/relay.rs |  |
| FIND-004 | md-maps | md-maps-match |  | find_004 | crates/md-maps/tests/it/maps_match.rs |  |
| FIND-005 | md-maps | md-maps-match |  | find_005 | crates/md-maps/tests/it/maps_match.rs |  |
| FIND-006 | md-maps | md-maps-match |  | find_006 | crates/md-maps/tests/it/maps_match.rs |  |

Coverage check (section 4): 292 distinct ids, each once as a primary owner (the id list was diffed against DEFINITION §3 R1 rows; 292 R1 rows). Crates with no primary row (md-wire, md-store-sqlite, md-push, md-ffi, md-mapbuild, md-face-litert) own contract, port or adapter work for other crates' rows; the twelve units with no R1 ids own invariant tests, listed in section 5.

## 5. Invariant tests of units with no R1 ids

Twelve units own no R1 row (contract units, adapters, core session, top and gated operations units). Each owns one test file of invariant tests, named `<area>_inv_<nnn>`, in `crates/<crate>/tests/it/<unit-suffix>.rs` (P9-7, P9-10, P9-11). Source column: decision record or ADR/ARCH section the check comes from. Two rows put their file in a crate other than the unit name: `md-x-size` in `xtask` (tooling; no crate of that name exists) and `md-x-load` in `md-server` (the server it loads); `md-x-android-lib` tests `md-ffi`'s build. Gated rows (`MD_ANDROID=1`, `MD_SLOW=1`, `MD_PG_URL`) are `#[ignore]` with a reason and counted (P9-10).

| Unit | Test file | Test name | What it checks | Source |
|---|---|---|---|---|
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_001 | Every port trait named in P9-7 exists in its owning crate's `ports.rs`: the twelve shell traits in `md-core::ports` plus `Store`, `MediaStore`, `PaymentRail`, `SignInChannel`, `FaceMatcher`, `ServerSigner`, `WakeChannel`, `Clock` | P9-7 item 3; MODULE-MAP §3 md-core |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_002 | Every port has an in-memory fake in its crate's `testkit` module (feature `testkit`) | P9-7 item 3 |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_003 | Every fake passes the port's contract-test suite (the suite is written once per port and also runs against each real adapter later) | P9-7 item 3; ARCH §8 item 14 |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_004 | Every port method returns `Result` with the port's own error enum; no `From` impl from a foreign error type | ADR-001 D3; ARCH §8 item 7 |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_005 | The `Clock` fake advances only when told, so time-passing criteria are deterministic | P9-7 item 3; P9-10 |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_006 | `md-core::ports` is synchronous: no `async fn`, no Tokio in the crate's dependency tree | ARCH §8 item 18 |
| md-c-ports | crates/md-core/tests/it/c_ports.rs | ports_inv_007 | Feature `testkit` is additive: the non-test API is identical with and without it | ARCH §8 item 13; P9-7 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_001 | Every route of the `/v1` route list has a method, a path beginning `/v1`, a request DTO and a response DTO; no duplicate method and path | P9-7 item 4; ADR-004 D9 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_002 | Every DTO survives a serialise then deserialise round trip unchanged (JSON) | P9-7 item 4 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_003 | The error type serialises as problem+json: members `type`, `title`, `status`, `detail`, `instance`, media type `application/problem+json` | P9-7 item 4; ADR-004 SRV-13 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_004 | PostgreSQL migration ranges are one per adapter area, disjoint, ascending, and each range lists its numbers without gaps or repeats (append-only within a range) | P9-7 item 4; ARCH §8 item 15 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_005 | The SQLite schema version table starts at 1, rises by one per entry and has one description per version | P9-7 item 4 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_006 | Every mutating route is marked as requiring an `Idempotency-Key` header | ADR-004 D9 |
| md-c-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_007 | A response with an unknown extra field still deserialises, and a request missing a required field is refused (additive within `/v1`) | ADR-004 D9 |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_001 | `Core`, `Session` and `Store` objects can be driven to completion on one thread with fake ports and no async runtime | ARCH §8 item 18; ADR-001 D3 |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_002 | A transaction applies all its records or none: a failing step leaves the `Store` fake unchanged | MODULE-MAP §3 md-core (transactions) |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_003 | Effects are returned to the shell as values; the core performs none itself | MODULE-MAP §3 md-core (effects) |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_004 | Applying the same `(device_id, seq)` twice through a `Session` changes nothing the second time | ARCH §8 item 9 |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_005 | Replaying records produces no effects and no port calls | ARCH §8 item 9 |
| md-core-session | crates/md-core/tests/it/core_session.rs | session_inv_006 | A port that returns an error yields an `Err` of the operation's own error type, never a panic | ARCH §8 item 7 |
| md-face-litert | crates/md-face-litert/tests/it/face_litert.rs | litert_inv_001 | The adapter implements `FaceMatcher` (embedding in, score out) and passes the port's contract-test suite against a stub C API on the host | P9-5; MODULE-MAP §2 md-face-litert |
| md-face-litert | crates/md-face-litert/tests/it/face_litert.rs | litert_inv_002 | The crate states its `unsafe` use in one crate-level statement, and every `unsafe` block carries a SAFETY comment | ARCH §8 item 5; P9-7 item 1 lints |
| md-face-litert | crates/md-face-litert/tests/it/face_litert.rs | litert_inv_003 | A model that fails to load returns a typed error, not a panic and not an unwind across the C boundary | ARCH §8 item 7 |
| md-face-litert | crates/md-face-litert/tests/it/face_litert.rs | litert_inv_004 | An embedding of the wrong length is refused with a typed error | P9-5 (embedding in, score out) |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_001 | A 128-bit integer crosses the UniFFI boundary and comes back equal (or the documented fallback form does) | P9-9 (uniffi note); ADR-001 open point on PAY-005 |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_002 | The exported surface (objects `Core`, `Session`, `Store`, the twelve foreign traits, the error types) equals the committed snapshot of the binding surface | ADR-001 D3; ARCH §8 item 4 |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_003 | A panic inside an export is caught and returned as an error; nothing unwinds across the boundary | ARCH §8 item 7; MODULE-MAP §3 md-ffi |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_004 | The crate states its `unsafe` use in one crate-level statement | ARCH §8 item 5 |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_005 | Each of the twelve shell traits has one foreign-trait bridge to the matching `md-core::ports` trait | P9-7 item 3; MODULE-MAP §3 md-core |
| md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_006 | Each foreign-trait error type implements `From<UnexpectedUniFFICallbackError>` | ADR-001 D3; ARCH §9 |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_001 | A small fixture PBF builds a road pack with the expected node, edge and tile counts | MODULE-MAP §3 md-mapbuild; ADR-003 D4 |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_002 | The same PBF built twice gives byte-identical output | ADR-003 MAP-03 (scheduled build job) |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_003 | The place index holds English and Urdu names for the fixture's places | ADR-003 D11 |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_004 | The speed-limit defaults table carries a confidence level and uses the OSM `maxspeed` tag where present | ADR-003 D6; MOV-048 (secondary) |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_005 | Each tile carries a version; a changed tile changes only its own version | ADR-003 MAP-03; MOV-038 (secondary) |
| md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_006 | The build reads only the file it is given: no network, no Google Maps call | MOV-046; ARCH §8 item 14 |
| md-push | crates/md-push/tests/it/push.rs | push_inv_001 | The adapter implements `WakeChannel` and passes the port's contract-test suite | P9-7 item 3; ADR-005 NTF-7 |
| md-push | crates/md-push/tests/it/push.rs | push_inv_002 | An FCM body carries only the display line, the sequence number, a collapse key, a priority and an expiry; no other household data | ADR-005 D3 |
| md-push | crates/md-push/tests/it/push.rs | push_inv_003 | An APNs request carries priority 10 or 5, `apns-collapse-id` and `apns-expiration` from the notice class, and no household data beyond the display line and sequence number | ADR-005 D4 |
| md-push | crates/md-push/tests/it/push.rs | push_inv_004 | A token the push service reports as gone yields a typed error the caller can act on | ADR-005 D3, D4 (inferred; see open points) |
| md-push | crates/md-push/tests/it/push.rs | push_inv_005 | Tests use an injected HTTP transport fake; none opens a network connection | ARCH §8 item 14 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_001 | The bundled SQLite version is 3.51.3 or later | ADR-002 (SQLite 3.51.3 or later, WAL-reset bug); P9-9 notes; MODULE-MAP §3 md-store-sqlite |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_002 | `records.db` opens in WAL mode with synchronous FULL | MODULE-MAP §3 md-store-sqlite; ADR-002 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_003 | `telemetry.db` opens in WAL mode with synchronous NORMAL | MODULE-MAP §3 md-store-sqlite; ADR-002 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_004 | The crate states its `unsafe` use in one crate-level statement | P9-7 item 1 (lint override); ARCH §8 item 5 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_005 | The schema version stored in each file equals the latest entry of `md-wire`'s SQLite version table; a file with a newer version is refused | P9-7 item 4 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_006 | The `Store` contract-test suite passes against real SQLite, the same suite the fake passes | ARCH §8 item 14; P9-7 item 3 |
| md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_007 | Applying the same `(device_id, seq)` twice stores one row | ARCH §8 item 9 |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_001 | Every hand conversion from a DTO to its domain type and back returns the original value | MODULE-MAP §3 md-wire |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_002 | Random and truncated input to every conversion returns a typed error and never panics | MODULE-MAP §3 md-wire (untrusted input) |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_003 | A money DTO carries integer minor units only; a float or an out-of-range value is refused | ARCH §8 item 8 |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_004 | A record converted to a DTO and back keeps its canonical CBOR bytes and hash | ARCH §8 item 9; P9-7 item 2 |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_005 | A 128-bit id round-trips through its DTO form | ADR-001 open point on PAY-005 |
| md-wire-codec | crates/md-wire/tests/it/wire_codec.rs | codec_inv_006 | Oversized and deeply nested input is refused with a typed error | MODULE-MAP §3 md-wire (untrusted input) |
| md-x-android-lib | crates/md-ffi/tests/it/x_android_lib.rs | ndk_inv_001 | The cargo-ndk build of `md-ffi` yields one `.so` for each of arm64-v8a, armeabi-v7a and x86_64 (gated: `MD_ANDROID=1`) | P9-8 gated rows; ADR-001 D9 |
| md-x-android-lib | crates/md-ffi/tests/it/x_android_lib.rs | ndk_inv_002 | Every `.so` has `align 2**14` on each LOAD segment by `llvm-objdump -p` (gated: `MD_ANDROID=1`) | ADR-001 D9, CLI-10 |
| md-x-android-lib | crates/md-ffi/tests/it/x_android_lib.rs | ndk_inv_003 | The archive holding the libraries passes `zipalign -c -P 16` (gated: `MD_ANDROID=1`) | ADR-001 D9, CLI-10 |
| md-x-android-lib | crates/md-ffi/tests/it/x_android_lib.rs | ndk_inv_004 | The build runs `--offline --locked` with the `phone` feature set only | P9-1; ARCH §8 item 13 |
| md-x-size | crates/xtask/tests/it/x_size.rs | size_inv_001 | The size function fails for 40 MB plus one byte of base install and passes for exactly 40 MB, on synthetic files, with no Android tools | P9-5; ADR-001 D10; ARCH §8 item 16 |
| md-x-size | crates/xtask/tests/it/x_size.rs | size_inv_002 | The report prints three figures apart: base install, LiteRT runtime, face model | P9-5; ADR-001 OR-15 |
| md-x-size | crates/xtask/tests/it/x_size.rs | size_inv_003 | The face model and map packs are not counted in the base install figure | ADR-001 D10; ARCH §8 item 16 |
| md-x-size | crates/xtask/tests/it/x_size.rs | size_inv_004 | The measured base install of the built Android artefacts is at most 40 MB (gated: `MD_ANDROID=1`) | P9-5; ADR-001 D10 |
| md-x-load | crates/md-server/tests/it/x_load.rs | load_inv_001 | The load test raises load step by step until the server stops keeping up and records goodput at each step | ADR-004 D14, SRV-22 |
| md-x-load | crates/md-server/tests/it/x_load.rs | load_inv_002 | Goodput stays flat from 2 to 10 times the planning load (edge shedding holds) | ADR-004 D14 |
| md-x-load | crates/md-server/tests/it/x_load.rs | load_inv_003 | The report states capacity as CPU and disk on the one host and the cost per 10,000 users, not queries per second | ADR-004 D14; P9-6 |
| md-x-load | crates/md-server/tests/it/x_load.rs | load_inv_004 | The test runs only with `MD_SLOW=1` and `MD_PG_URL` set; otherwise it is `#[ignore]` with its reason and is counted | P9-10; P9-11 |

DONE 2026-12-05 20:46:17 PST
