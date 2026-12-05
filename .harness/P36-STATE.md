Session 004c1e76, kind analyse

# P36 decision record (step 2, decision-record form, product-timeline §6.5.8)

Written 2026-12-05 20:22:20 PST (copied from the clock) by the P36 learner at about 245 K window. Sources: my learning record `docs\learning\P36-learning-record.md`; my reading of the step-2 brief §1-§2; product-timeline §3.0 (A1-A12, X1-X3); the read helper's digest `docs\architecture\work\P36\source-lines.md`, cited below as "SL:line" (it quotes ADR-001-007, written as A1-A7 with their own line numbers, plus the user's rulings and DEFINITION §1.2). Learning items are cited "L#n" (What I now hold, items 1-37) and resources "R#n" (table rows 1-15). Ruling numbers follow DEFINITION.md §1.2, which wins where the numbering differs (orchestrator, step-2 message item 4).

## Decisions

**AD-1. One Cargo workspace, flat layout.** The repository is a single workspace with a virtual root manifest, `members = ["crates/*"]`, and every crate one level deep. Each crate's name is its folder name, and internal crates are at `version = "0.0.0"`. The root sets `resolver = "3"` and inherits `workspace.dependencies`, `workspace.package` and `workspace.lints`, with `unsafe_code = "forbid"` in every crate except the FFI crate and the SQLite adapter, which state their unsafe use. An `xtask` crate holds the automation: codegen, the UniFFI bindings build, and checks run as `#[test]`. Nothing is published, so there is no `libs/` folder.
- Rejected: a nested tree of crates, because it decays and Cargo's namespace is flat (L#1). Also rejected: a root package, which pollutes the root and needs `--workspace` everywhere (R#2). Also rejected: one big crate, which allows no parallel writers (UR-16).
- Reason: L#1, L#2. ADR-001 D1 already fixes "one Rust workspace" (SL:11).

**AD-2. Layers and dependency direction (ports and adapters, sans-IO core).** There are four layers, and a crate depends only on lower layers:
- Layer 0, `md-types`. The shared vocabulary: newtypes for ids, money, time and geometry. No IO and no serde.
- Layer 1, domain crates, one per bounded context. They are pure, sans-IO and deterministic, and they hold the ports they need as traits.
- Layer 2, `md-core`. The application services: use-case orchestration, effects and transactions.
- Layer 3, adapters. These are the only crates that touch SQLite, PostgreSQL, the network, UniFFI, axum or the OS.

The domain crates are compiled into both the phone library and the server binary. That single source gives one pay function, one record verifier and one flag engine on every side.
- Rejected: logic in the Kotlin or Swift shells, which ADR-001 forbids (SL:11, "shells hold no business logic"). Also rejected: the Crux framework itself (pre-1.0, and ADR-001 chose UniFFI); its sans-IO principle is taken (L#26). Also rejected: layer-by-technology crates such as `models`, `services` and `db`, because they cut across the bounded contexts (R#11).
- Reason: L#4, L#16, L#17, L#23, L#26, L#30.

**AD-3. The crate set (R1; one owner per crate).** Layer 1 domain crates:
- `md-records`: the record envelope, append-only log, projection traits and the upcasting hook.
- `md-identity`: households, roles, device keys, and verifying signed handshakes. Signing itself is behind `SecureKeyStore`.
- `md-integrity`: the device-integrity check of P22 appendix C, behind a port.
- `md-attendance`: duty, presence and geofence logic.
- `md-location`: trail cleaning, compression and sealed chunks.
- `md-maps`: road pack, place index and map matching (ADR-003 D4-D5).
- `md-fuel`: fuel and mileage gaps.
- `md-face`: the face-check flow. Matching sits behind a port.
- `md-flags`: the flag engine. Evidence leads to a flag, the employer confirms, then the deduction record is made (A8, UR-10).
- `md-ledger`: two-sided money, advances and loans, and the one pure pay function (ADR-006 M5-M6).
- `md-rewards`: own-past progress, with room for the league (UR-6: no league in R1).
- `md-notify`: the outbox model and the ranked owner watchdog (UR-23).
- `md-sync`: the sans-IO sync protocol, with version vectors, cursor pull and message building (ADR-002 D4; the shell moves bytes, SL:11).
- `md-sensing`: reserved for ADR-008 (driving telematics, P38). It does sans-IO event detection over sensor batches from `MotionSensorSource` and `ActivitySource` (SL:11), writes telemetry through the store port, and raises flags or scores through `md-flags` and `md-rewards`. It is created empty, with its port signatures only, until ADR-008 lands.

Layer 2:
- `md-core`: holds the `Core`, `Session` and `Store` objects of ADR-001 D3 (SL:11).

Layer 3 adapters:
- `md-wire`: canonical encodings, CBOR records and the `/v1` JSON DTOs, converted by hand from the domain types.
- `md-store-sqlite`: `records.db` and `telemetry.db` (ADR-002 D1).
- `md-ffi`: the single UniFFI cdylib and staticlib, the only crate that knows UniFFI (ADR-001 D2, SL:11).
- `md-server`: the axum and tokio binary (ADR-004 D1).
- `md-store-pg`: PostgreSQL with row-level security (ADR-004 D2, D5).
- `md-relay`: the WebSocket relay (SL:26).
- `md-push`: FCM and APNs wake-only senders (ADR-005 D3-D4).
- `md-archive`: the storage host and object storage.
- `md-mapbuild`: the server map-build jobs (ADR-003 D1-D2).

Further splits inside a crate are allowed. New crates need a decision row in MODULE-MAP.md.
- Reason: L#18, L#19 (bounded contexts), L#29 (few API boundaries), L#31 (one native library, so cross-component calls and one std copy), UR-16.

**AD-4. API boundaries are few and named.** There are exactly three boundaries, each with its own stability rules:
- (a) The FFI surface in `md-ffi`. It is coarse and message-style, with Arc objects that are `Send + Sync` and have no `&mut self`, and flat error enums (L#27; ADR-001 D3).
- (b) The `/v1` server API and the record wire format in `md-wire`, versioned (L#29).
- (c) The domain crates' public types as used by `md-core`. These are internal and may change freely.

Domain types do not derive `Serialize`. Only `md-wire` and `md-ffi` own serializable counterparts, converted by hand.
- Rejected: serde derives on domain types, because they freeze the core as an IPC contract and let adapters bypass validating constructors (L#6).
- Reason: L#5, L#6, L#29.

**AD-5. Error handling across crates.**
- Each domain crate defines errors near its unit of fallibility: one type per operation that fails or reports differently. The form is a `#[non_exhaustive]` struct with a kind enum, plus a `source()` chain (L#12).
- There are no `From` impls from foreign error types (io, rusqlite, sqlx). Adapters translate with `map_err` and context (L#13).
- Domain crates never use `anyhow`. Port traits return a domain error enum with an `Unknown` variant that carries opaque adapter failures (L#14).
- `md-server` and `xtask` use `anyhow` at the top. The server maps errors to HTTP status in the handler only.
- `md-ffi` maps errors to flat UniFFI error enums (L#27).
- An error is logged once, where it is handled (L#14).
- Bad data is not an error in analysis code, which returns results plus findings (L#15).
- No panics in library code. `md-ffi` catches unwinds at each exported call so that one fault does not kill the app (L#15).
- Reason: L#11-L#15.

**AD-6. Type design (loads `rust-type-design` in the write-up only).**
- Ids are newtypes: `HouseholdId`, `DeviceId`, `RecordId = (DeviceId, Seq)`.
- `Money` is an integer of PKR minor units in a newtype, with checked arithmetic. Floats are never used for money.
- Untrusted input is parsed once at the boundary into precise types (L#9).
- Fields are private and constructors validate (L#8).
- Record kinds use sealed traits (L#8).
- Typestate is used for in-memory lifecycles that must not be misordered: flag (`Raised`, then `Confirmed`, then `Deducted`) and payment record (`Recorded`, then `Acknowledged`), with consuming transitions (L#10). Persisted state stays a plain enum in the log.
- Reason: L#7-L#10.

**AD-7. Event-sourced records (applies ADR-002 D2 and ADR-007 D3-D4 as one form).**
- Every record uses one envelope. It is the union of the two ADRs: `(device_id, seq)` id, Lamport counter, previous-record hash, schema version, canonical CBOR, and the actor's device signature (SL:79, conflict 4: the two are compatible, so A7's form is the superset).
- Events are named for business intent and are immutable. Corrections are compensating records.
- Old versions are read by upcasters in `md-records`. In-place migration is never used.
- `apply` is idempotent on the record id.
- Projections can always be rebuilt.
- Side effects (notifications, payment prompts) come only from live commands, never from replay. That is the gateway rule (L#20-L#21).
- Large or personal blobs (selfies, documents, receipts) live outside the log, content-addressed (ADR-002, SL:16). Retention deletions, such as face photos at 30 days (UR-4), therefore never rewrite the log.
- Reason: L#20, L#21, L#34.

**AD-8. Rulings on the inter-ADR conflicts that are architecture (SL:75-87).**
- **Conflict 3, location upload form.** The wire unit is A2's sealed chunk (about 5 min or 300 samples), uploaded in one batch every 30-60 s while on duty (A4:110). The PostgreSQL adapter may store it as rows or as a blob; that is a storage choice inside `md-store-pg` only.
- **Conflict 5, posting device against single-writer money.** Money events are written only by the employer role's devices. The driver's acknowledgement is a separate record kind that references the money record and writes no money field. Both ADRs hold.
- **Conflict 6, who computes final pay.** The figure is a deterministic function in `md-ledger` of signed records. The employer's device signs a final-pay record carrying the figure. The server and the driver's phone each recompute it and reject a mismatch. So every party computes, and none decides alone. This keeps A2:79 and makes A7:133's "server computes" a server verification.
- **Conflict 7, server role.** The server relays and archives, verifies signatures, roles and attestation, and signs log heads and time anchors. It never authors household content. The flag engine (`md-flags`) runs on the phones where the evidence originates. The server runs the same crate only for evidence that phones cannot see, such as missing uploads.
- **Conflicts 8, 9 and 10, transport.** `md-sync` and `md-notify` build every message. The shell's `NetTransport` port carries HTTPS and the duty WebSocket. Downlink to the driver exists only while the duty service holds the socket. This matches A1:96 and A5:62, since the socket is outbound from the running service. Employer wake follows ADR-005 D3-D4, the later and more specific ADR, over A1:103.
- **Conflict 11, size.** The 40 MB budget covers the base install. City map packs are downloaded data, budgeted separately in ADR-003.
- **Conflict 1, numbering.** DEFINITION §1.2 is used throughout.
- Not mine (product or user): conflict 2 (where selfies and documents live: DEFINITION D-09 against A7 and A4) and conflict 12 (SMS gateway). The architecture supports either through the `MediaStore` port and the content-addressed blobs. They are listed under Open risks for the orchestrator.

**AD-9. Parallel building (UR-16).** The split serves the user's words in UR-16 (SL:54). The rules are ORCHESTRATION.md §4 and §9 and `docs\plan\staged\build-kit\merge-note.md` §6 (MN:120) and §8 (MN:169); the write-up points at them and does not paraphrase them. The architecture's part:
- Contracts land first, in one small wave: `md-types`, every port trait, the `md-records` envelope and `md-wire` schemas.
- Then every other crate is owned by one writer and builds in parallel against those contracts.
- Shared files are named with their rule: the root `Cargo.toml` (sorted member and dependency entries), MODULE-MAP.md (one block per crate), and the migration list (append-only). This follows OS:64.
- Each domain crate builds and tests alone (sans-IO), so a writer never waits on adapters.
- Reason: L#4, L#23, UR-16.

**AD-10. Testing by layer.**
- Domain crates have one `check` helper per public operation, data-driven fixtures and snapshot tests. Event-sourced parts use given/when/then on records (L#23, R#9).
- `md-ledger` gets property and exhaustive small-case tests, and one parity test proves the phone and server builds give equal figures. They are the same crate, so this is a guard against feature or config drift (L#3).
- Store adapters get narrow integration tests against real SQLite and real PostgreSQL, never a substitute engine (L#25).
- `md-ffi` and `md-server` get a few smoke and integration tests. Slow tests are gated by an environment variable at runtime (L#23). No test uses the network.
- Architecture invariants (dependency direction, no serde in domain crates, `unsafe` only where allowed) are `#[test]` checks in `xtask` (L#25).
- Correctness comes from these checks, clippy `-D warnings` and the landing check (ORCHESTRATION §1 decision 10).

**AD-11. Features.** Cargo features are additive only. There is one feature set per artefact: `phone` for `md-ffi` and `server` for `md-server`. There are no mutually exclusive features (L#3). Platform differences sit behind ports, not features.

**AD-12. Architecture documents.**
- ARCHITECTURE.md in matklad's form: bird's-eye view, codemap, invariants (including absences such as "no domain crate depends on an adapter"), boundaries and cross-cutting concerns.
- C4 context and container views. The containers are the Android app (both roles, A1:138), the employer iPhone app, the app server, PostgreSQL, the storage host and the map-build job.
- arc42 quality goals with measurable scenarios for X2: battery, install size, sync latency and cost per 10,000 users.
- ADRs in Nygard form (L#28).
- ADR numbering: the step-2 brief names ADR-008 module structure and ADR-009 device integrity, but the orchestrator now assigns ADR-008 to driving telematics (P38). The successor writes `ADR-009-module-structure.md` and `ADR-010-device-integrity.md` unless the orchestrator says otherwise.

## Requirements in outline (ARC-, all R1)

- ARC-01: The workspace is flat and virtual, with inherited dependencies and lints (AD-1).
- ARC-02: No domain crate depends on an adapter, UniFFI, axum, SQL or serde (AD-2, AD-4). This is checked by test.
- ARC-03: Pay, verification and flag logic exist once and are compiled into phone and server (AD-2, AD-8).
- ARC-04: Every R1 requirement id maps to exactly one owning crate in MODULE-MAP.md.
- ARC-05: The three API boundaries are versioned; nothing else is stable (AD-4).
- ARC-06: Per-operation error types, no foreign `From`, one log point (AD-5).
- ARC-07: Money is integer minor units, with checked arithmetic (AD-6).
- ARC-08: One record envelope; upcasting; idempotent apply; no side effects on replay (AD-7).
- ARC-09: Personal and large blobs sit outside the log, so deletion never rewrites the log (AD-7).
- ARC-10: Contracts land first; one writer per crate; shared files follow their named rules (AD-9).
- ARC-11: Each domain crate is testable alone with no IO (AD-10).
- ARC-12: Features are additive; platform differences go behind ports (AD-11).
- ARC-13: The `md-sensing` slot is ready for ADR-008 (AD-3).
- ARC-14: The base install stays under 40 MB; map packs are budgeted apart (AD-8).

## Open risks

- **Selfie and document storage (conflict 2).** DEFINITION D-09 (on the phone) against ADR-007 and ADR-004 (on the server). A product decision for the orchestrator and user; the architecture supports both.
- **SMS gateway (conflict 12): settled by the user** (relayed by the orchestrator after this record was first written): "keep room for the paid sms sign in but not buiolding right now". R1 sign-in: the owner signs up with a passkey, and the driver joins by an in-person invite code or QR. Architecture: `md-identity` holds both enrolment flows as pure handshake records. A `SignInChannel` port is declared with no R1 adapter, which keeps room for a later `md-sms` adapter crate. ADR-007 D1 is being amended to match. ADR-008 (telematics) and DEFINITION pass 2 are being finished by other sessions: the successor reads them if they carry a DONE line and fills `md-sensing` from ADR-008 without changing AD-1 to AD-12.
- **ADR numbering** (AD-12). Needs the orchestrator's confirmation.
- **R1 id coverage not yet extracted.** The helper did not pull the eight papers' appendix A ids, so ARC-04's check table is the successor's task, done by its read pass.
- **P22 appendix C choice not read by me.** The device-integrity ADR records it as written.
- **Behaviour on drivers' phones** (battery, OEM process killers, UniFFI sensor-batch cost) is a build and field-test risk, not a conclusion (ADR-001 OR-2, OR-3, OR-5).
- **Learning gaps (record "Gaps"):**
  - A server shell for a shared core is not described in any source read; AD-2's shared domain crates are inferred from L#30-L#31.
  - Compile-time architecture (crate count against build time) is not studied.
  - XCFramework and Android packaging come only from Mozilla's notes (L#31).
  - The later parts of the Palmieri, Morrison and Vocke pages and of the Crux book were read only as tool summaries.
  - MADR and C4 per-level detail were not read.
- **Learning stance where sources differ:** Kladov favours whole-feature data-driven tests over mocks, while Vocke and Morrison accept mocks. I follow Kladov for domain crates (sans-IO makes mocks unneeded) and use hand-written port fakes only in `md-core` tests.
- **Proposal (X3), one line.** Run `md-flags` and the pay function on the employer's phone as well as the driver's, so an employer sees a flag even when the driver's phone stops syncing. It needs no new requirement; it is a placement choice for the orchestrator to confirm.

## Next step

A successor writes ARCHITECTURE.md (the Deliverable), MODULE-MAP.md, ADR-009-module-structure.md and ADR-010-device-integrity.md from this file, and changes no decision. Its one read pass extracts every R1 id from the eight papers' appendix A for the MODULE-MAP check table.

DONE (decision record) 2026-12-05 20:22:20 PST
