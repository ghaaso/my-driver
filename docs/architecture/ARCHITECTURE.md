Deliverable: docs\architecture\ARCHITECTURE.md

# My Driver: architecture overview

Written 2026-12-05 by a build helper (Sonnet) from P36's decision record `archive\.harness\P36-STATE.md` (AD-1 to AD-12), the ADRs under `docs\architecture\adr\` (ADR-001 to ADR-007) and the orchestrator's settled points of 2026-12-05 20:30. It changes no decision. Where two sources differ it lists the difference in section 10 and rules on none. Form: matklad's ARCHITECTURE.md (AD-12): bird's-eye view, codemap, invariants, boundaries, cross-cutting concerns, with data flows added.

Cite style: `AD-n` is a P36 decision; `ADR-00n Dn` is an ADR decision; `UR-n` a user ruling; `X3` P36's accepted proposal. Nothing here was run or measured; device behaviour is an open risk, never a conclusion (ORCHESTRATION section 6).

## 1. Settled by the orchestrator (reflected throughout)

| Point | Where it lands |
|---|---|
| ADR numbering: ADR-008 driving telematics, ADR-009 module structure, ADR-010 device integrity | section 9. AD-12 already names ADR-009 and ADR-010 this way. |
| `md-sensing` stays reserved for ADR-008. `adr\ADR-008-driving-telematics.md` appeared while this was being written and ends with `DONE 2026-12-05 20:29:07 +05:00`, so it is cited as written (decisions D1-D8). The crate itself is still created empty, port signatures only, per AD-3. | sections 3, 7 (F3), 10 |
| Selfies, face-check photos and onboarding documents are stored on our server (ADR-004 D4, ADR-007 D5; UR-9, UR-4, UR-20) | sections 4, 7 |
| Orchestrator rulings 20:35: (1) the driver's phone produces signed evidence (driving events, trip summaries, records), never verdicts; flags and pay effects are computed on the employer's phone and on our server (P22 INT-12, X3); (2) final pay is signed by the employer's device and verified by the server (AD-8); (3) Play Integrity is not used, app identity comes from hardware key attestation. ADR-008, ADR-009 and ADR-010 end with DONE lines and are cited. | sections 3, 4, 7 (F3, F5, F6, F11), 8, 10 |
| X3 accepted: the employer's phone also runs `md-flags` and the pay function from the same pure crates. AD-8 unchanged. | sections 4, 6 (F5, F6) |
| R1 sign-in: owner passkey; driver joins by in-person invite code or QR; SMS later with room kept (ADR-007 D1) | section 6 (F10) |
| One Android app, driver or owner picked at sign-up; navigation handed to the phone's maps app | sections 4, 6 |

## 2. Bird's-eye view

My Driver is a household app: an owner employs a driver. The driver's own Android phone records duty, location, fuel, workflow and driving. The owner's Android or iPhone app shows flags with evidence, confirms deductions, records payments and sees where the car is. The data lives on the phones first (A7, ADR-002); our small server relays, archives, verifies and signs, and never authors household content (AD-8, conflict 7).

The code is one Rust workspace (AD-1). Business rules live once, in pure sans-IO domain crates (AD-2). Those crates are compiled into two artefacts: a native library for the phones (UniFFI, ADR-001 D1-D2) and the server binary (ADR-004 D1). That single source gives one pay function, one record verifier and one flag engine on every side (AD-2, ARC-03). Android and iOS shells (Kotlin/Compose, Swift/SwiftUI) hold no business logic (ADR-001 D1, D3).

```
 Driver's phone (Android)            Employer's phone (Android | iPhone)         Our servers
 +-------------------------+         +-------------------------------+       +--------------------------+
 | Kotlin shell (driver)   |         | Kotlin or Swift shell (owner) |       | Application host         |
 | foreground svc: location|         | foreground: find-my-driver    |       |  md-server (axum, tokio) |
 | UniFFI  --------------+ |         | UniFFI  -------------------+  |       |  md-relay, md-push       |
 | md-ffi (one library)  | |         | md-ffi (same library)      |  |       |  md-store-pg + PostgreSQL|
 |  md-core + domain     | |  HTTPS  |  md-core + domain          |  | HTTPS |  domain crates (verify)  |
 |  md-store-sqlite      |<---------->|  md-store-sqlite           |<-------->|  md-mapbuild jobs        |
 |  records.db           | | duty WS |  records.db                |  | /live |                          |
 |  telemetry.db         | |         |                            |  | WS    | Storage host             |
 +-------------------------+         +-------------------------------+       |  md-archive: photos, docs|
        no push (ADR-005 D2)           FCM / UnifiedPush / APNs wake only    |  chunks, backups, WAL    |
                                       (ADR-005 D3-D4)                       +--------------------------+
```

## 3. Layers and codemap (AD-2, AD-3)

A crate depends only on lower layers. Layout is one flat workspace: virtual root manifest, `members = ["crates/*"]`, `resolver = "3"`, inherited `workspace.dependencies`, `workspace.package`, `workspace.lints`, internal crates at `0.0.0`, `unsafe_code = "forbid"` except the FFI crate and the SQLite adapter, and an `xtask` crate for codegen, the UniFFI bindings build and architecture checks (AD-1). Further splits inside a crate are allowed; a new crate needs a decision row in MODULE-MAP.md (AD-3).

**Layer 0.** `md-types`: newtypes for ids, money, time, geometry. No IO, no serde (AD-2, AD-6).

**Layer 1: domain crates** (pure, sans-IO, deterministic; they hold the ports they need as traits). One owner each (AD-3):

| Crate | Owns | From |
|---|---|---|
| `md-records` | record envelope, append-only log, projection traits, upcasting hook | AD-7, ADR-002 D2 |
| `md-identity` | households, roles (owner, delegate, driver), device keys, verification of signed handshakes; both enrolment flows (passkey, invite code or QR) as pure handshake records; `SignInChannel` port declared with no R1 adapter | ADR-007 D1, D6, D9; AD-3, P36 open risk on SMS. Signing itself is behind `SecureKeyStore`. |
| `md-integrity` | device-integrity check of P22 appendix C behind a port; attestation result as evidence, not a gate | ADR-007 D2, P-2; ADR-010 (to come) |
| `md-attendance` | duty, presence, geofence logic (geometry tests; platform fences only wake) | ADR-003 D10 |
| `md-location` | trail cleaning, compression, sealed chunks (about 5 min or 300 samples) | ADR-002 D5 |
| `md-maps` | road pack, place index, map matching (HMM), speed-limit lookup, distance | ADR-003 D4-D7, D11 |
| `md-fuel` | fuel and mileage gaps | AD-3 |
| `md-face` | face-check flow; matching behind a port; on-phone embedding | AD-3; ADR-007 D5 |
| `md-flags` | flag engine: evidence, then employer confirms, then deduction record | AD-3; UR-10 |
| `md-ledger` | two-sided money, advances and loans, the one pure pay function | ADR-006 M5-M6, ADR-002 D3 |
| `md-rewards` | own-past progress, room for the league (no league in R1) | UR-6 per AD-3 |
| `md-notify` | outbox model and the ranked owner watchdog | ADR-005 D1, D5; UR-23 |
| `md-sync` | sans-IO sync protocol: version vectors, cursor pull, message building; the shell moves bytes | ADR-002 D4, ADR-001 D4 |
| `md-sensing` | **reserved for ADR-008** (driving telematics; the ADR is now written). Per AD-3 it is created empty, port signatures only: sans-IO event detection over sensor batches from `MotionSensorSource` and `ActivitySource`; writes telemetry via the store port; owns `DrivingEvent` and `TripDrivingSummary`, made on the driver's phone as signed evidence (ruled OR-9, OR-1); flags and pay effects come from `md-flags` and `md-rewards` on the employer's phone and the server. What ADR-008 puts in it: phone-to-car alignment (D3), harsh acceleration, braking and cornering (D4), speeding against the map-matched limit (D5), trip metrics and the weekly owner score (D6); all detected on the driver's phone, accelerometer only at 50 Hz with GNSS confirmation (D1, D2). Which crate owns the score and trip summary is not named by AD-3 or ADR-008 (section 10, item 15). | AD-3, ARC-13, ADR-008 D1-D6 |

**Layer 2.** `md-core`: application services: use-case orchestration, effects, transactions. It holds the `Core`, `Session` and `Store` objects of ADR-001 D3 (AD-3).

**Layer 3: adapters** (the only crates that touch SQLite, PostgreSQL, the network, UniFFI, axum or the OS) (AD-2, AD-3):

| Crate | Owns | From |
|---|---|---|
| `md-wire` | canonical encodings, CBOR records, `/v1` JSON DTOs, converted by hand from domain types | AD-4(b) |
| `md-store-sqlite` | `records.db` (synchronous FULL) and `telemetry.db` (NORMAL), WAL, SQLite 3.51.3 or later | ADR-002 D1 |
| `md-ffi` | the single UniFFI cdylib (Android) and staticlib (iOS XCFramework); the only crate that knows UniFFI; catches unwinds at each exported call | ADR-001 D2, D9; AD-5 |
| `md-server` | axum and tokio binary; edge stack, jobs, auth, RLS tenant set per transaction | ADR-004 D1, D5, D6, D12 |
| `md-store-pg` | PostgreSQL with row-level security; may store location chunks as rows or blobs | ADR-004 D2, D5; AD-8 conflict 3 |
| `md-relay` | WebSocket relay: duty sockets, latest-value channel per car | ADR-004 D10, ADR-005 D2, D8 |
| `md-push` | FCM and APNs wake-only senders | ADR-005 D3-D4 |
| `md-archive` | storage host and object storage: images, documents, chunks, archived location | ADR-004 D3-D4; ADR-002 D6 |
| `md-mapbuild` | server map-build jobs: PMTiles basemap, road pack, place index | ADR-003 D1-D2 |

Inputs the shells provide (foreign traits of `md-ffi`, ADR-001 D3, twelve in all): `LocationSource`, `MotionSensorSource`, `Clock`, `SecureKeyStore`, `Notifier`, `NetTransport`, `MediaCapture` (ruled OR-6: renamed from `MediaStore`, which is the storage port of AD-8), `Telephony`, `GeofenceSource`, `ActivitySource`, `WifiSource`, `CameraFrames`. Calls are coarse: `handle(command)`, `query(view-id)`, `ingest(batch)`.

## 4. Where each part runs

| Part | Driver's phone | Employer's phone | Our server |
|---|---|---|---|
| Platform | Android, the one app, driver role (ADR-001 D12) | the same Android app, owner role; or the separate iPhone app (Swift/SwiftUI) (ADR-001 D12) | one application host (Linux, Rust binary, PostgreSQL on the same machine) and one storage host at another provider or location (ADR-004 D1) |
| Native library | `md-ffi` cdylib | `md-ffi` cdylib (Android) or staticlib/XCFramework (iPhone) | not used; the domain crates link into `md-server` directly |
| Domain crates | all crates compiled in, but the phone only produces and signs evidence records (events, trip summaries, chunks, acknowledgements); it raises no flag verdict and computes no pay effect (ruling 1) | all, same crates (X3: `md-flags` and `md-ledger` run here too, so the employer sees flags even if the driver's phone stops syncing) | the verifying subset: `md-records`, `md-identity`, `md-integrity`, `md-ledger` (verification), `md-flags` (flags and pay effects computed here, SRV-29, ADR-010 D7; ruling 1), `md-notify`, `md-sync`. AD-8 conflict 7. |
| Local store | `records.db`, `telemetry.db` (ADR-002 D1) | `records.db`; no telemetry unless fetched | PostgreSQL for the household log and projections; files on the storage host |
| Background | one foreground service of type `location`: sampling, duty WebSocket, batched upload. No driver pause (UR-8). WorkManager only for deferrable upload and compaction (ADR-001 D6, ADR-005 D2) | foreground only for find-my-driver; wake by push, polling always (ADR-001 D7, ADR-005 D3-D4, D8) | tokio tasks plus a PostgreSQL job table: watchdog, traffic fetch, revoked-keys fetch, deletion deadlines, archiving, fuel-price list, restore tests (ADR-004 D6) |
| Push | none; the driver role never registers a token (ADR-005 D2) | Android: FCM wake-only, UnifiedPush where present; iPhone: APNs direct (ADR-005 D3-D4) | sends wake-only pushes after writing the outbox row (ADR-005 D1) |
| Keys | non-exportable P-256 device key in Keystore/StrongBox (ADR-007 D2) | same on device (Secure Enclave on iPhone); owner passkey (ADR-007 D1) | Ed25519 server key signs tree heads and time anchors (ADR-007 D4, ADR-002 ruling 7) |
| Media | in-app camera only for evidence photos; receipts and documents may come from gallery, PDF, share sheet (ADR-001 D8) | receipt capture or pick | selfies, face-check photos, NIC, licence, receipts stored content-addressed on the storage host (ADR-004 D4, ADR-007 D5). Face-check photos deleted 30 days after the flag closes (UR-4 per ADR-004 D4). |
| Maps | road pack and map matching in the core; MapLibre renders PMTiles; navigation is handed to the phone's own maps app (settled) | basemap, bearing and distance for find-my-driver (ADR-003 D3, D9) | builds all map artefacts from OSM (ADR-003 D1-D2), serves PMTiles as static files, joins traffic alerts to corridors (ADR-003 D8) |
| Size budget | base install under 40 MB, PSS under 90 MB, cold start under 5 s; face model and map packs download after install (ADR-001 D10, AD-8 conflict 11) | same package on Android (open risk OR-13) | n/a |

## 5. The three API boundaries (AD-4)

Exactly three; each has its own stability rule. Domain types do not derive `Serialize`; only `md-wire` and `md-ffi` own serializable counterparts, converted by hand (AD-4).

| Boundary | Where | Shape | Stability | Source |
|---|---|---|---|---|
| (a) FFI surface | `md-ffi` | coarse, message-style; Arc objects, `Send + Sync`, no `&mut self`; flat error enums; one pinned UniFFI version; the core is synchronous, shells call it off the main thread | versioned with the shells; upgrades done together | AD-4(a), ADR-001 D2, D3, D5 |
| (b) `/v1` server API and record wire format | `md-wire`, spoken by `md-server` | HTTPS plus JSON under `/v1`, additive-only changes, app-version header and minimum-version response, `Idempotency-Key` on every mutating request, ETag/If-Match, `application/problem+json`; records as canonical CBOR | versioned; the only stable network contract | AD-4(b), ADR-004 D9 |
| (c) Domain public types as used by `md-core` | between layers 1 and 2 | Rust types and port traits | internal; may change freely | AD-4(c) |

Port traits (the foreign traits of section 3 plus server-side ports such as `PaymentRail`, `MediaStore` storage, `SignInChannel`) are contracts that land first (AD-9). The ports are not a fourth boundary: shell traits sit inside boundary (a), adapter traits inside (c).

## 6. The record envelope (AD-7)

Every record uses one envelope: the union of ADR-002 D2 and ADR-007 D3-D4 (AD-7; P36's conflict 4: the two are compatible, ADR-007's form is the superset). The fields, each with its source:

| Field | Source |
|---|---|
| `(device_id, seq)` record id; `RecordId = (DeviceId, Seq)`; event ids 128-bit | AD-7, AD-6; ADR-002 D2 and its ruling on Conflict 2 |
| Lamport counter | AD-7, ADR-002 D2 |
| previous-record hash (per-author chain) | AD-7, ADR-007 D3 |
| schema version | AD-7, ADR-002 D2 |
| canonical (deterministic) CBOR payload; record-type tag; household id; author id; device-key id; payload hashes; author's clock time (a claim, not proof) | AD-7 "canonical CBOR"; ADR-007 D3 |
| the actor's device signature (P-256, algorithm pinned per key, no `alg` choice) | AD-7, ADR-007 D2-D3 |
| latest Merkle tree head the author has seen | ADR-007 D4. It is not named in AD-7's list; listed as item 8 of section 10 for confirmation. |

Rules (AD-7):
- Events are named for business intent and are immutable; corrections are compensating records.
- Old versions are read by upcasters in `md-records`; no in-place migration.
- `apply` is idempotent on the record id. Projections can always be rebuilt.
- Side effects (notifications, payment prompts) come only from live commands, never from replay (the gateway rule).
- Projections are updated in the same SQLite transaction as the append (ADR-002 D2).
- Large or personal blobs (selfies, documents, receipts) live outside the log, content-addressed, with only the hash in the record. Retention deletions such as face photos at 30 days therefore never rewrite the log (AD-7, ARC-09; ADR-007 conflict 9).
- Typestate only for in-memory lifecycles (flag: `Raised`, `Confirmed`, `Deducted`; payment: `Recorded`, `Acknowledged`); persisted state is a plain enum in the log (AD-6).
- `Money` is an integer of PKR minor units in a newtype with checked arithmetic; never a float (AD-6, ARC-07).

The server appends every accepted record to a per-household append-only Merkle log (RFC 9162 hashing), signs tree heads and time anchors, and accepts a head only with a consistency proof (ADR-007 D4, ADR-004 SRV-27, SRV-28). Canonical order is the server's household log order on acceptance; phones merge by union of ids (ADR-002 rulings 2 and D3; ADR-007 conflict 4).

## 7. Data flows

Each flow lists its source decisions. "Core" means `md-core` calling the domain crates through ports.

**F1. Local write.** Shell calls `handle(command)` through `md-ffi`; `md-core` runs the domain logic, appends a signed record via `md-records` and updates projections in one SQLite transaction (`md-store-sqlite`, `records.db`). The device key signs through `SecureKeyStore`; money and flag confirmations need per-operation user authentication. Sources: ADR-001 D3; ADR-002 D1-D2; ADR-007 D3; AD-7.

**F2. Sync.** `md-sync` builds messages and owns retry and backoff; the shell's `NetTransport` carries them over HTTPS. Upload is idempotent by `(device_id, seq)` plus an `Idempotency-Key`; the server checks authorship, role, attestation and signature, appends to the household log and signs heads; the phone pulls from a cursor using the household version vector and checks tree-head consistency on each sync. Runs on app open, after local writes, and in periodic background work with exponential backoff. Sources: ADR-001 D4; ADR-002 D4; ADR-004 D9, SRV-26, SRV-27; AD-8 conflicts 8-10; ADR-007 D4. The server exposes per driver device the time of the last accepted upload so the owner sees "last synced" (ADR-002 P-b).

**F3. Location and sensors (driver to server to owner).** `LocationSource`, `MotionSensorSource`, `ActivitySource`, `GeofenceSource`, `WifiSource` feed `ingest(batch)` inside the on-duty foreground service. `md-location` cleans and seals chunks (about 5 min or 300 samples); they sit in `telemetry.db`, upload in one batch every 30-60 s while on duty over the duty WebSocket or HTTPS, and are archived on the storage host. The phone deletes raw chunks after server acknowledgement and a local window (14 days assumed, only for chunks awaiting upload). `md-maps` matches traces to roads on the phone. Driving events (ADR-008 D1, `md-sensing`) become signed `DrivingEvent` records and a per-trip `TripDrivingSummary`; raw accelerometer samples stay in a 60 s on-phone ring buffer and are never stored or uploaded; the server never re-detects, and weekly figures and the score are pure functions of the uploaded records, computed by the same core function on the employer's phones and the server. Wire unit is the sealed chunk; `md-store-pg` may store rows or a blob (AD-8 conflict 3). Sources: ADR-002 D5, D7; ADR-004 D3, D10; ADR-005 D2; ADR-003 D5; AD-8.

**F4. Money handshake (no gateway in R1).** The owner's device writes the payment record (receipt hash, cash entry) and signs it; an outbox notice goes to the driver in the same server transaction. The driver's device writes a separate acknowledgement record that references the money record and carries no money field ("received" or "not received", a signed decision with no text). "Not received" is urgent to the owner and changes no ledger entry. A record in the other party's favour posts on the recorder's word. Only the employer role's devices write money events. Sources: AD-8 conflict 5; ADR-002 D3; ADR-006 M2-M3; ADR-005 D6; ADR-007 D3.

**F5. Flags and deductions.** The driver's phone produces signed evidence only (driving events, trip summaries, location chunks, face-check results), never a flag verdict (orchestrator ruling 1). `md-flags` runs on the employer's phone and on our server over those records, so a flag is raised there; every flag reaches the employer (UR-10). The employer's device signs the confirmation; only then is the deduction record made, and the driver gets the evidence by sync. Per X3 the employer's phone runs `md-flags` over the records it has, so the employer sees flags even if the driver's phone stops syncing; the server runs it too, including for evidence phones cannot see such as missing uploads (SRV-29, ADR-010 D7, INT-12). Sources: AD-3; ADR-002 D3; ADR-004 SRV-29; ADR-005 D5.

**F6. Final pay.** `md-ledger` holds one deterministic pure function of signed records. The employer's device signs a final-pay record carrying the figure; the server and the driver's phone each recompute and reject a mismatch (a mismatch is an integrity flag to the employer). With X3 the employer's phone computes the same function for the pay preview and the run. Every party computes; none decides alone. Order and floor: statutory, advance recovery, loan instalments, confirmed deductions; excess carries forward. A parity test proves phone and server builds give equal figures. Sources: AD-8 conflict 6; AD-10; ADR-006 M6; ADR-002 D3 and ruling 8.

**F7. Notifications and wake.** Each notice is a row in a per-recipient server outbox written in the same transaction as its cause. A push only wakes the app, which runs "sync since my last acked sequence"; lost or reordered pushes cost latency, never a notice. Driver: no Google push; the duty WebSocket carries outbox notices and traffic alerts down while the foreground service holds the socket; polling off duty. Owner Android: FCM data message or UnifiedPush; owner iPhone: APNs direct. `md-notify` builds every message; the server runs the watchdog as the router: ranks urgent, daily and record tiers, groups, rate-caps per owner, plus a periodic sweep for absence conditions. Sources: ADR-005 D1-D5, D9; ADR-004 D6-D7; AD-8 conflicts 8-10.

**F8. Find my driver.** A foreground live session. The owner's app holds a WebSocket to the server; the server relays the driver's fix from the duty socket as a latest-value channel per car (no history, no outbox row). The owner's phone computes bearing and distance from two fixes and shows both on the basemap; near the end it falls back to the parked fix plus one-tap call and WhatsApp. Not limited to duty time. Sources: ADR-005 D8; ADR-004 D10, SRV-17; ADR-003 D9.

**F9. Onboarding and documents.** The driver's device enrols its key first; NIC front and back, licence and selfie upload over TLS and are stored content-addressed on the storage host; the driver signs an onboarding record with each SHA-256 and the device-key id; the employer's acceptance record countersigns it. Face matching uses the on-phone embedding, not the selfie hash; face enrolment starts with the employer's in-person code. Face-check photos are deleted 30 days after the flag closes by a retention job; the log holds only hashes. No NADRA or licence-authority check in R1. Sources: ADR-007 D5, P-3; ADR-004 D4, SRV-05, SRV-06; ADR-002 D6; AD-7; the orchestrator's setting above.

**F10. Sign-in, enrolment, new device.** The owner signs up with a passkey (platform credential managers); the driver joins by an in-person invite code or a QR shown on the owner's phone; routine sign-in is then a device-bound key (short-lived access tokens, refresh by a device-key signature over a server nonce). One Android app; role (driver or owner) is picked at sign-up. A new driver phone needs the owner's in-person approval, which writes an approval record; the old key gets a revocation record. Paid SMS sign-in is later: `md-identity` declares the `SignInChannel` port with no R1 adapter, leaving room for a later `md-sms` adapter crate. Sources: ADR-007 D1, D8, D9, conflict 8; ADR-001 D12; AD-3 and P36 open risks.

**F11. Attestation, log heads, time anchors.** The server verifies Android key-attestation chains and iOS App Attest at enrolment and stores the result as evidence (not a gate: a failing phone enrols with lower-assurance records and the employer is told). The verifier also runs in the employer app. Play Integrity is not used (ruling 3, ADR-010 D1); app identity is the signing-certificate digest inside the hardware key attestation (ADR-010 C-6), on iOS App Attest. The server fetches Google's revoked-keys list daily (UR-15), appends records to the Merkle log, and signs tree heads and time anchors. Sources: ADR-007 D2, D4, P-2, conflict 11; ADR-004 D6, SRV-19, SRV-26 to SRV-28; ADR-002 ruling 7.

**F12. Maps and traffic.** `md-mapbuild` pulls the Geofabrik Pakistan extract on a schedule and builds PMTiles basemaps, the road pack (tiles on Valhalla's grid), speed limits with confidence, and the place index. Phones download the packs they need after install (budgeted apart from the 40 MB base). The server joins public alerts and fleet slow-speed reports to car corridors (H3 cells); the phone re-checks against exact edges and hands hits to the watchdog ranking. Navigation itself is handed to the phone's maps app (settled). Sources: ADR-003 D1-D8; ADR-004 D11; ADR-005 D7; AD-8 conflict 11.

**F13. Backup and recovery.** The server archive is the backup. A new or reset phone takes a new `device_id`, starts a new chain linked to the old one, and restores from snapshot plus the contiguous event tail. The server backs up the database (continuous WAL archiving about 60 s, weekly base backup, nightly dump) and the files on the storage host; a weekly automated restore test raises a heartbeat. Sources: ADR-002 D7-D8; ADR-004 D8, SRV-07 to SRV-09, SRV-32; ADR-007 D9.

## 8. Invariants (including absences) (AD-12)

Checked as `#[test]` in `xtask` (AD-10) where marked [test].

1. The workspace is flat and virtual, with inherited dependencies and lints (ARC-01, AD-1). [test]
2. No domain crate depends on an adapter, UniFFI, axum, SQL or serde; a crate depends only on lower layers (ARC-02, AD-2, AD-4). [test]
3. Pay, verification and flag logic exist once and are compiled into phone and server (ARC-03).
4. Only `md-ffi` knows UniFFI; only adapters touch SQLite, PostgreSQL, the network or the OS (AD-2, AD-3).
5. `unsafe` appears only in the FFI crate and the SQLite adapter, which state their use (AD-1). [test]
6. Exactly three versioned API boundaries; nothing else is stable (ARC-05, AD-4).
7. Per-operation error types; no `From` impls from foreign error types; adapters translate with `map_err` and context; domain crates never use `anyhow`; `md-server` and `xtask` do; an error is logged once where handled; no panics in library code and `md-ffi` catches unwinds at each export (ARC-06, AD-5).
8. Money is integer minor units with checked arithmetic (ARC-07).
9. One envelope; upcasting; idempotent apply; no side effects on replay (ARC-08).
10. Personal and large blobs sit outside the log (ARC-09).
11. Money events are written only by the employer role's devices; the driver's acknowledgement is a separate record kind with no money field (AD-8 conflict 5).
12. The driver's phone produces evidence, not verdicts: flags and pay effects are computed on the employer's phone and the server (orchestrator ruling 1, INT-12, X3). The server never authors household content (AD-8 conflict 7). Signed-final-pay is authored by the employer device; the server recomputes and verifies (AD-8 conflict 6).
13. Cargo features are additive only: one set per artefact, `phone` for `md-ffi` and `server` for `md-server`; platform differences sit behind ports, not features (ARC-12, AD-11).
14. Each domain crate builds and tests alone with no IO (ARC-11, AD-9, AD-10). No test uses the network. Store adapters are tested against real SQLite and real PostgreSQL (AD-10).
15. Contracts land first; one writer per crate afterwards; shared files follow their named rule (root `Cargo.toml` sorted entries, MODULE-MAP.md one block per crate, migration list append-only) (ARC-10, AD-9; process rules in ORCHESTRATION sections 4 and 9).
16. The base install stays under 40 MB; map packs and the face model are budgeted apart (ARC-14, AD-8 conflict 11).
17. The `md-sensing` slot exists, ready for ADR-008 (ARC-13).
18. The core is synchronous with no Tokio runtime; no Rust HTTP/TLS stack in the core; `panic` stays `unwind` (ADR-001 D4, D5, D9).

## 9. Cross-cutting concerns

- **Errors:** AD-5, ADR-001 D3 (typed foreign-trait errors, `From<UnexpectedUniFFICallbackError>`).
- **Testing and correctness:** one `check` helper per public domain operation, data-driven fixtures and snapshots, given/when/then on records, property and exhaustive small-case tests for `md-ledger`, a phone/server parity test, a few smoke tests for `md-ffi` and `md-server`, slow tests gated by an environment variable. Correctness comes from these, clippy `-D warnings` and the landing check, not reviews (AD-10; ORCHESTRATION section 1 decision 10).
- **Tenancy and access:** household is the tenant; PostgreSQL RLS ENABLE and FORCE with a non-owner role and `SET LOCAL` per transaction; deny by default; 404 across households; UR-9 applies inside a household, households stay isolated (ADR-004 D5; ADR-007 D6, P-1).
- **Encryption:** TLS 1.3, no certificate pinning in R1, server per-object encryption under rotated server-held keys, hardware-wrapped local database key, no end-to-end encryption in R1 (ADR-007 D7).
- **Languages:** the core carries message keys, except immutable bilingual text bundles where a requirement hashes or freezes text (ADR-001 CLI-13).
- **Observability and operations:** golden signals, symptom alerts, structured logs, 99.5 % monthly availability SLO proposal, graceful shutdown, expand/contract migrations (ADR-004 D12-D14).
- **Quality goals for X2 (arc42, AD-12):** battery, install size, sync latency, cost per 10,000 users. The measurable scenarios are not written in this overview and are a gap for MODULE-MAP or a later arc42 section (see section 10, item 12).
- **Architecture documents (AD-12):** C4 context and container views (containers: Android app with both roles, employer iPhone app, app server, PostgreSQL, storage host, map-build job); ADRs in Nygard form. ADR numbering as settled: **ADR-008 driving telematics** (written, ends with DONE 2026-12-05 20:29:07; `md-sensing` is its crate), **ADR-009 module structure** (`ADR-009-module-structure.md`, DONE 20:30:00) and **ADR-010 device integrity** (`ADR-010-device-integrity.md`, DONE 20:30:17), both cited as written; their decisions were not read in full here. ADR-001 to ADR-010 exist.
- **Parallel building (UR-16, AD-9):** the process rules are ORCHESTRATION sections 4 and 9 and `docs\plan\staged\build-kit\merge-note.md` sections 6 and 8; this document does not paraphrase them. First wave: `md-types`, every port trait, the `md-records` envelope, the `md-wire` schemas. Then each other crate has one writer.

## 10. Conflicts and gaps found (rulings of 2026-12-05 20:30-20:32 marked "ruled OR-n"; the rest are listed, none ruled on)

1. **(Ruled OR-2: ADR-007 D3 and IDK-10 amended.)** **Who signs and computes final pay (orchestrator ruling 2, 20:35: employer device signs, server verifies; AD-8 stands).** AD-8 conflict 6: the employer's device signs the final-pay record; server and driver phone recompute and reject a mismatch. ADR-007 D3: "Final pay is computed by the server from signed records only. It is itself a signed server record that lists the hashes of its inputs", and IDK-10 "Final pay as a server-signed computation record". ADR-002 D3 says "computed identically on both phones and on the server". Decision unchanged; ADR-007's text differs from AD-8.
2. **(Ruled OR-1: the driver's phone makes evidence, not verdicts; flags and pay effects are computed on the employer's phone and the server.)** **Flag engine on the employer's phone (X3) against ADR-005 D5's rejection.** ADR-005 D5 lists "evaluate on the owner's phone" as rejected for the watchdog router. X3 (accepted) puts `md-flags` and the pay function on the employer's phone. They are different engines (flag evidence versus notification ranking), and AD-8 conflict 7 says the flag engine runs on the phones where evidence originates, so the tension is only in wording; stated here so a reader of ADR-005 is not misled. ADR-004 SRV-29 (flag engine on the server and in the employer app) already matches X3.
3. **(Ruled OR-7: ADR-004 D3, D9 and D14 amended to the sealed-chunk upload form of AD-8 conflict 3.)** **Pending ADR-004 amendments.** ADR-004 R-16 leaves D3 (row partitions), D9 (batch cadence) and D14 (request rate) provisional until P09 fixes one location-upload form. AD-8 conflict 3 names the sealed chunk as wire unit; the ADR-004 text has not been amended to match (not seen in the file as read).
4. **(Ruled OR-6: `MediaStore` is the storage port of AD-8; ADR-001's shell capture trait is `MediaCapture`.)** **`MediaStore` used for two meanings.** ADR-001 D3: `MediaStore` is a shell foreign trait for capture and pick. AD-8 (open risks paragraph) says "the architecture supports either through the `MediaStore` port and the content-addressed blobs" for where selfies and documents live, which reads as a storage port; `md-archive` is the server adapter. The same name may need splitting in MODULE-MAP.
5. **Sign-in port name.** AD-3's risk note: `SignInChannel` port; ADR-007 D1: "an SMS-verifier interface". Same intent, two names.
6. **(Open for P09, not decided: LiteRT as a second native library and its place in the install-size budget.)** **One native library against LiteRT.** ADR-001 D9 plans one library per platform linking every core crate; ADR-001 OR-14 notes LiteRT (face model runtime) is a second native library, unsettled. AD-3 puts face matching behind a port in `md-face`; where LiteRT links is not decided in any source read.
7. **Package size under one Android app.** ADR-001 OR-13: the 40 MB line, the 16 KB check, the monitoring listing and the signing pin now cover both roles in one package; not measured.
8. **(Ruled OR-8: the envelope gains ADR-007 D4's tree-head field; the log form stays open for P09.)** **Envelope: tree head field.** ADR-007 D4: each new record quotes the latest tree head its author has seen. AD-7's envelope list does not name it. Included above on ADR-007's authority; confirm.
9. **P22 appendix C choice for device integrity** was not read by P36 (record, open risks); `md-integrity` and ADR-010 depend on it.
10. **Learning gaps carried from P36:** server shell for a shared core is inferred (L#30-L#31); compile-time cost of the crate count not studied; XCFramework and Android packaging only from Mozilla's notes; MADR and C4 per-level detail not read.
11. **R1 id coverage.** ARC-04 (every R1 requirement id maps to exactly one owning crate) is MODULE-MAP.md's table, not this file's.
12. **(Open for P09, not decided.)** **arc42 quality scenarios** (battery, install size, sync latency, cost per 10,000 users) are asked for by AD-12 and are not written here; no section of this file supplies measured figures. The budgets that exist are ADR-001 D10 (40 MB, 90 MB PSS, 5 s cold start) and ADR-004 D14 (an estimate).
13. **Device behaviour** (battery, OEM process killers, UniFFI sensor-batch cost, WebSocket survival under background limits, StrongBox availability) is an open risk for build and field test, not a conclusion (ADR-001 OR-2, OR-3, OR-5; ADR-004 R-11; ADR-007 section 9).
14. **Hosting location** (Pakistan or elsewhere) is open; the user chooses (ADR-004 R-2, O-2).
15. **(Ruled OR-9: `md-sensing` owns `DrivingEvent` and `TripDrivingSummary`; the weekly driving score is a pure function computed on the employer's phone and the server; MODULE-MAP names its crate.)** **Crate ownership of the driving score and trip summary.** ADR-008 D6 computes trip metrics and a weekly owner score by a core function run on the employer's phones and the server. AD-3 names `md-sensing` (detection), `md-flags`, `md-rewards` (own-past progress, "scores" raised through it) but assigns no owner to the weekly score or `TripDrivingSummary`; ADR-008 D6 also says the score is not a pay, reward or deduction input in R1. MODULE-MAP must name one owner.
16. **(Gyroscope part ruled OR-5: no gyroscope or magnetometer; ADR-008 D2 wins.)** **ADR-008 against ADR-001 and the definition (its own list, section 10 of ADR-008).** ADR-001 D6 names "accelerometer and gyroscope"; ADR-008 D2 reads the accelerometer only. ADR-008 D2 asks 1 s fixes while moving against MOV-006's "about 5 s". ADR-008 D5 judges speeding against `inferred` limits where DRIVE-002 says "posted". All three are listed in ADR-008 for the orchestrator; none is ruled here. ADR-008 also leaves the battery budget (5 points over an 8 h duty day) as an unmeasured target.
17. **Employer iPhone push dependency.** Timely owner alerts on iPhone need APNs (ADR-005 D4); without it they are as fresh as the last open (ADR-001 D7).

18. **(Ruled OR-1: AD-8 conflict 7 amended in ADR-009.)** **Flag placement wording (ruling 1).** AD-8 conflict 7 and ADR-009 line 145 say the flag engine runs on the phones where evidence originates; ruling 1 says the driver's phone produces evidence only and flags are computed on the employer's phone and the server. Their text predates the ruling; not ruled on here. ADR-001 D1 and ADR-005 D5 ("Event detection stays on the driver's phone") are consistent only if detection is read as evidence.
19. **(Ruled OR-3: Play Integrity is not used anywhere; ADR-007 D2, its ruling line and conflict 11 amended.)** **Play Integrity.** Ruling 3 and ADR-010 D1 (not used; hardware key attestation) agree with ADR-007 D2 line "Play Integrity is not used for identity", but ADR-007 D2 (ruling on conflict 11) also says app identity is checked through "Play Integrity on Android, App Attest on iOS", and ADR-001 text mentions Play. ADR-007 needs the Play Integrity words read as superseded; ADR-010 C-6 gives the app-identity answer (signing-certificate digest in the attestation).

## 11. Files read for this document

`docs\orchestration\ORCHESTRATION.md` (whole); `archive\.harness\P36-STATE.md` (whole); ADR-001, ADR-002, ADR-004, ADR-007 (whole); ADR-003 lines 76-140 and ADR-005 lines 50-110 and ADR-006 lines 138-162 (decision text only); a grep of ADR-003, 005 and 006 decision headings; ADR-008 lines 68-157 and 205-216 (decisions and conflicts; it ended with a DONE line); directory listing of `docs\architecture\adr\`. Not read: ADR-003, 005, 006 outside the lines named; the learning records; DEFINITION.md; the design papers; `docs\architecture\work\P36\source-lines.md`.
- 20:35 (clock): rulings OR-1 to OR-9 and OR-11 applied to section 10, the `md-sensing` row, the shell trait list and a UR number (UR-3 corrected to UR-4). Open for P09, not decided: LiteRT, arc42 scenarios. Details in `docs\architecture\work\ADR-RULINGS-2026-12-05.md`.

DONE 2026-12-05 20:31:50 +0500
