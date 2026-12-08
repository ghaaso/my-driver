# ADR-009: Module structure

Deliverable of the build helper `build: write ADR-009 (module structure)`. Decisions AD-1 to AD-12 are P36's, fixed in `archive\.harness\P36-STATE.md` (cited `P36:Lnn`); this file changes none. Learning-record numbers (`L#n`, `R#n`) are P36's own (`docs\learning\P36-learning-record.md`) and were **not re-read**; they are cited as P36 gave them. `SL:n` is a line of `docs\architecture\work\P36\source-lines.md`. `A1` to `A7` are ADR-001 to ADR-007. UR numbers follow `docs\product\DEFINITION.md` section 1.2 (canonical; see section 11, conflict 1). Marks: **state** = taken from the decision record as written; **verified** = the cited line was read for this file; **inferred** = reasoned here and labelled.

## 1. Status

Proposed by P36 (session 004c1e76, kind analyse); written up 2026-12-05. Not reviewed (no review sessions, ORCHESTRATION.md section 1 decision 10). Correctness of the structure is meant to come from the architecture checks in AD-10 (`xtask` tests), clippy `-D warnings` and the landing check. Conflicts found are listed in section 11; none is ruled on here.

## 2. Context

The problem: how the Rust code is cut into crates and layers so that (a) pay, record verification and flag logic exist once and run on both phone and server, (b) many writers can build in parallel with few clashes (UR-16), and (c) the three outside boundaries stay few and stable.

Fixed by earlier ADRs (**state**, SL:11, SL:15-16, SL:25, SL:41):
- ADR-001: one Rust core library with native Kotlin and Swift shells; the boundary is UniFFI, coarse and message-style; one workspace with a single FFI crate (cdylib and staticlib); shells hold no business logic; the core builds sync messages and the shell moves bytes (A1:61-80, A1:114).
- ADR-002: SQLite through the core, two files (`records.db`, `telemetry.db`); an append-only event log with state as a projection; money two-sided and single-writer per field; the server is a relay plus durable archive (A2:58-79).
- ADR-004: one Rust binary on tokio and axum with PostgreSQL, one storage host, pooled tenancy with row-level security (A4:84-92).
- ADR-005: per-recipient outbox, wake-only push channels (A5:53-70).
- ADR-006: recorded payment rails behind a port; one pure pay function in the shared core (A6:68, A6:140).
- ADR-007: device-key signed records, a per-household Merkle log, roles owner, delegate and driver (A7:98-157).

User rulings that bear on structure (DEFINITION 1.2; **verified** by reading DEFINITION lines 61-88 for this file):
- UR-16: maximum parallel building; the split is optimised for parallelism and different writers on the same file where proven safe.
- UR-4: face-check evidence photos deleted 30 days after the flag closes. UR-5, UR-10: a failed face check and every flag go to the employer; pay is cut only on the employer's confirmation.
- UR-6: no league in R1, room kept. UR-23: owner notifications as a ranked watchdog. UR-22: driving performance from phone sensors (method is ADR-008's).
- UR-9: no privacy limits. UR-20: onboarding photos, NIC, licence, selfie.
- UR-28: the owner signs up with a passkey; the driver joins by in-person invite code or QR; paid SMS later with room kept.

Settled by the orchestrator for this write-up (2026-12-05 20:30):
- **Numbering.** ADR-008 is driving telematics (another session is writing it), ADR-009 is this file, ADR-010 is device integrity.
- **`md-sensing`** stays reserved for ADR-008. `docs\architecture\adr\ADR-008-driving-telematics.md` did not exist when this file was written (checked at 20:28), so `md-sensing` is cited as **reserved**.
- **Selfies, face-check photos and onboarding documents** are stored on our server, as A4 and A7 say. DEFINITION D-09 is being amended to match (UR-9, UR-4, UR-20).
- **Proposal X3 is accepted:** the employer's phone also runs the flag engine and the pay function from the same pure domain crates, so the employer sees flags even when the driver's phone stops syncing. AD-8 is unchanged.
- **R1 sign-in:** owner passkey; the driver joins with an in-person invite code or QR; SMS later with room kept (A7 D1).

## 3. Options considered

The options are those P36 weighed, with its reasons (**state**, `P36:L10`, `L20`, `L62`). Cost against X2 (efficiency, low running cost) is **inferred** from those reasons; no measurement exists.

| Choice | Option | Verdict | Reason (source) |
|---|---|---|---|
| Layout | One Cargo workspace, flat, virtual root | **chosen** | L#1, L#2 |
| Layout | A nested tree of crates | rejected | decays; Cargo's namespace is flat (L#1) |
| Layout | A root package | rejected | pollutes the root; needs `--workspace` everywhere (R#2) |
| Layout | One big crate | rejected | allows no parallel writers (UR-16) |
| Logic placement | Domain crates compiled into phone library and server binary | **chosen** | one pay function, one verifier, one flag engine (L#4, L#16, L#17, L#23, L#26, L#30) |
| Logic placement | Logic in the Kotlin or Swift shells | rejected | A1 forbids it (SL:11) |
| Logic placement | The Crux framework itself | rejected | pre-1.0, and A1 chose UniFFI; its sans-IO principle is taken (L#26) |
| Crate cut | By bounded context | **chosen** | L#18, L#19 |
| Crate cut | By technology (`models`, `services`, `db`) | rejected | cuts across the bounded contexts (R#11) |
| Serialisation | Hand-converted counterparts in `md-wire` and `md-ffi` | **chosen** | L#5, L#6, L#29 |
| Serialisation | serde derives on domain types | rejected | freezes the core as an IPC contract; lets adapters bypass validating constructors (L#6) |

## 4. Decision

All of this is P36's. `P36:Lnn` is the line in the decision record.

**AD-1. One Cargo workspace, flat layout** (`P36:L9-L11`).
- The repository is a single workspace with a virtual root manifest, `members = ["crates/*"]`, every crate one level deep. A crate's name is its folder name; internal crates are at `version = "0.0.0"`.
- The root sets `resolver = "3"` and inherits `workspace.dependencies`, `workspace.package` and `workspace.lints`. `unsafe_code = "forbid"` applies in every crate except the FFI crate and the SQLite adapter, which state their unsafe use.
- An `xtask` crate holds automation: codegen, the UniFFI bindings build, and checks run as `#[test]`.
- Nothing is published, so there is no `libs/` folder.
- Reason: L#1, L#2; A1 D1 already fixes "one Rust workspace" (SL:11).

**AD-2. Layers and dependency direction (ports and adapters, sans-IO core)** (`P36:L13-L21`).
A crate depends only on lower layers.
- Layer 0, `md-types`: the shared vocabulary; newtypes for ids, money, time and geometry. No IO and no serde.
- Layer 1, domain crates, one per bounded context: pure, sans-IO, deterministic; they hold the ports they need as traits.
- Layer 2, `md-core`: application services (use-case orchestration, effects, transactions).
- Layer 3, adapters: the only crates that touch SQLite, PostgreSQL, the network, UniFFI, axum or the OS.
- The domain crates are compiled into both the phone library and the server binary: one pay function, one record verifier and one flag engine on every side.
- Reason: L#4, L#16, L#17, L#23, L#26, L#30.

**AD-3. The crate set (R1; one owner per crate)** (`P36:L23-L54`).

| Layer | Crate | Holds |
|---|---|---|
| 0 | `md-types` | ids, money, time, geometry newtypes |
| 1 | `md-records` | record envelope, append-only log, projection traits, upcasting hook |
| 1 | `md-identity` | households, roles, device keys, verification of signed handshakes; signing is behind `SecureKeyStore` |
| 1 | `md-integrity` | the device-integrity check of P22 appendix C, behind a port |
| 1 | `md-attendance` | duty, presence, geofence logic |
| 1 | `md-location` | trail cleaning, compression, sealed chunks |
| 1 | `md-maps` | road pack, place index, map matching (A3 D4-D5) |
| 1 | `md-fuel` | fuel and mileage gaps |
| 1 | `md-face` | the face-check flow; matching behind a port |
| 1 | `md-flags` | the flag engine: evidence leads to a flag, the employer confirms, then the deduction record is made (A8, UR-10) |
| 1 | `md-ledger` | two-sided money, advances and loans, the one pure pay function (A6 M5-M6) |
| 1 | `md-rewards` | own-past progress, room for the league (UR-6: no league in R1) |
| 1 | `md-notify` | outbox model and the ranked owner watchdog (UR-23) |
| 1 | `md-sync` | sans-IO sync protocol: version vectors, cursor pull, message building (A2 D4; the shell moves bytes, SL:11) |
| 1 | `md-sensing` | **reserved for ADR-008** (driving telematics, P38). Sans-IO event detection over sensor batches from `MotionSensorSource` and `ActivitySource` (SL:11); owns `DrivingEvent` and `TripDrivingSummary`, made on the driver's phone as signed evidence, not verdicts (ruled OR-9, OR-1); writes telemetry through the store port. Flags and pay effects come from `md-flags` and `md-rewards` on the employer's phone and the server, never from `md-sensing`. The weekly driving score is a pure function computed on the employer's phone and the server (OR-1, OR-9); MODULE-MAP (written later) names its crate. Created empty, with port signatures only, until ADR-008 lands |
| 2 | `md-core` | the `Core`, `Session` and `Store` objects of A1 D3 (SL:11) |
| 3 | `md-wire` | canonical encodings, CBOR records, `/v1` JSON DTOs, converted by hand from domain types |
| 3 | `md-store-sqlite` | `records.db`, `telemetry.db` (A2 D1) |
| 3 | `md-ffi` | the single UniFFI cdylib and staticlib; the only crate that knows UniFFI (A1 D2) |
| 3 | `md-server` | the axum and tokio binary (A4 D1) |
| 3 | `md-store-pg` | PostgreSQL with row-level security (A4 D2, D5) |
| 3 | `md-relay` | the WebSocket relay (SL:26) |
| 3 | `md-push` | FCM and APNs wake-only senders (A5 D3-D4) |
| 3 | `md-archive` | the storage host and object storage |
| 3 | `md-mapbuild` | server map-build jobs (A3 D1-D2) |

- Further splits inside a crate are allowed. New crates need a decision row in MODULE-MAP.md.
- Reason: L#18, L#19 (bounded contexts), L#29 (few API boundaries), L#31 (one native library: cross-component calls, one std copy), UR-16.
- Per the settled item above, the later selfie, document and photo storage sits behind the `MediaStore` port (the storage port of AD-8; ADR-001's shell capture trait is `MediaCapture`, ruled OR-6) and in `md-archive`; the accepted X3 placement means the employer's phone build also links `md-flags` and `md-ledger`.

**AD-4. API boundaries are few and named** (`P36:L56-L63`).
Exactly three, each with its own stability rules:
- (a) The FFI surface in `md-ffi`: coarse and message-style; Arc objects that are `Send + Sync` with no `&mut self`; flat error enums (L#27; A1 D3).
- (b) The `/v1` server API and the record wire format in `md-wire`, versioned (L#29).
- (c) The domain crates' public types as used by `md-core`: internal, may change freely.
- Domain types do not derive `Serialize`. Only `md-wire` and `md-ffi` own serialisable counterparts, converted by hand.
- Rejected: serde derives on domain types (L#6).
- Reason: L#5, L#6, L#29.

**AD-5. Error handling across crates** (`P36:L65-L74`).
- Each domain crate defines errors near its unit of fallibility: one type per operation that fails or reports differently; a `#[non_exhaustive]` struct with a kind enum and a `source()` chain (L#12).
- No `From` impls from foreign error types (io, rusqlite, sqlx); adapters translate with `map_err` and context (L#13).
- Domain crates never use `anyhow`. Port traits return a domain error enum with an `Unknown` variant carrying opaque adapter failures (L#14).
- `md-server` and `xtask` use `anyhow` at the top; the server maps errors to HTTP status in the handler only. `md-ffi` maps to flat UniFFI error enums (L#27).
- An error is logged once, where it is handled (L#14). Bad data is not an error in analysis code, which returns results plus findings (L#15).
- No panics in library code; `md-ffi` catches unwinds at each exported call so one fault does not kill the app (L#15).
- Reason: L#11-L#15.

**AD-6. Type design** (`P36:L76-L83`; P36 loads `rust-type-design` in the write-up only).
- Ids are newtypes: `HouseholdId`, `DeviceId`, `RecordId = (DeviceId, Seq)`.
- `Money` is an integer of PKR minor units in a newtype with checked arithmetic; floats are never used for money.
- Untrusted input is parsed once at the boundary into precise types (L#9). Fields are private and constructors validate (L#8). Record kinds use sealed traits (L#8).
- Typestate for in-memory lifecycles that must not be misordered: flag (`Raised`, `Confirmed`, `Deducted`) and payment record (`Recorded`, `Acknowledged`), with consuming transitions (L#10). Persisted state stays a plain enum in the log.
- Reason: L#7-L#10.

**AD-7. Event-sourced records** (`P36:L85-L93`; applies A2 D2 and A7 D3-D4 as one form).
- One envelope, the union of the two ADRs: `(device_id, seq)` id, Lamport counter, previous-record hash, schema version, canonical CBOR, the actor's device signature (SL:79 conflict 4: the two are compatible, so A7's form is the superset), and the tree-head field of ADR-007 D4: the latest log tree head the author has seen, which the actor's device quotes in each new record (ruled OR-8, 2026-12-05 20:30-20:32). The log form itself (P22's per-device chain against ADR-007's per-household log) stays open for P09.
- Events are named for business intent and are immutable; corrections are compensating records.
- Old versions are read by upcasters in `md-records`; in-place migration is never used.
- `apply` is idempotent on the record id. Projections can always be rebuilt.
- Side effects (notifications, payment prompts) come only from live commands, never from replay (the gateway rule, L#20-L#21).
- Large or personal blobs (selfies, documents, receipts) live outside the log, content-addressed (A2, SL:16), so retention deletions such as face photos at 30 days (UR-4) never rewrite the log.
- Reason: L#20, L#21, L#34.

**AD-8. Rulings on the inter-ADR conflicts that are architecture** (`P36:L95-L103`; conflict numbers are SL:75-87).
- **Conflict 3, location upload form.** The wire unit is A2's sealed chunk (about 5 min or 300 samples), uploaded in one batch every 30-60 s while on duty (A4:110). The PostgreSQL adapter may store it as rows or a blob; that is a storage choice inside `md-store-pg` only.
- **Conflict 5, posting device against single-writer money.** Money events are written only by the employer role's devices. The driver's acknowledgement is a separate record kind that references the money record and writes no money field. Both ADRs hold.
- **Conflict 6, who computes final pay.** The figure is a deterministic function in `md-ledger` of signed records. The employer's device signs a final-pay record carrying the figure. The server and the driver's phone each recompute it and reject a mismatch: every party computes, none decides alone. This keeps A2:79 and makes A7:133's "server computes" a server verification.
- **Conflict 7, server role.** The server relays and archives, verifies signatures, roles and attestation, and signs log heads and time anchors. It never authors household content. **Amended by ruling OR-1 (2026-12-05 20:30-20:32):** the driver's phone produces signed evidence (driving events, trip summaries, records) and never verdicts. The flag engine (`md-flags`) and the pay effects run on the employer's phone (accepted X3) and on our server (INT-12; P36's X3), from the same crate; they do not run on the driver's phone as the place where the evidence originates. The server's engine covers evidence phones cannot see, such as missing uploads, and checks the same signed evidence as the employer's phone. (Former text: "runs on the phones where the evidence originates".)
- **Conflicts 8, 9 and 10, transport.** `md-sync` and `md-notify` build every message. The shell's `NetTransport` port carries HTTPS and the duty WebSocket. Downlink to the driver exists only while the duty service holds the socket, which matches A1:96 and A5:62 (the socket is outbound from the running service). Employer wake follows A5 D3-D4, the later and more specific ADR, over A1:103.
- **Conflict 11, size.** The 40 MB budget covers the base install; city map packs are downloaded data, budgeted separately in ADR-003.
- **Conflict 1, numbering.** DEFINITION section 1.2 is used throughout.
- **Not P36's, now settled by the orchestrator:** conflict 2 (where selfies and documents live): server, as A4 and A7 say; DEFINITION D-09 is being amended. Conflict 12 (SMS gateway): settled by the user (UR-28): R1 has no SMS; a `SignInChannel` port is declared with no R1 adapter, which keeps room for a later `md-sms` adapter crate; `md-identity` holds both enrolment flows (owner passkey, driver invite code or QR) as pure handshake records. The architecture already supports either storage through the `MediaStore` port and content-addressed blobs.

**AD-9. Parallel building (UR-16)** (`P36:L105-L110`).
- The rules are ORCHESTRATION.md sections 4 and 9 and `docs\plan\staged\build-kit\merge-note.md` section 6 (MN:120) and section 8 (MN:169); this ADR points at them and does not paraphrase them.
- The architecture's part: contracts land first, in one small wave (`md-types`, every port trait, the `md-records` envelope, `md-wire` schemas). Then every other crate has one writer and builds in parallel against those contracts.
- Shared files are named with their rule: the root `Cargo.toml` (sorted member and dependency entries), MODULE-MAP.md (one block per crate), the migration list (append-only). This follows OS:64.
- Each domain crate builds and tests alone (sans-IO), so a writer never waits on adapters.
- Reason: L#4, L#23, UR-16.

**AD-10. Testing by layer** (`P36:L112-L118`).
- Domain crates: one `check` helper per public operation, data-driven fixtures, snapshot tests; event-sourced parts use given/when/then on records (L#23, R#9).
- `md-ledger`: property and exhaustive small-case tests, plus one parity test proving the phone and server builds give equal figures (same crate, so a guard against feature or config drift, L#3).
- Store adapters: narrow integration tests against real SQLite and real PostgreSQL, never a substitute engine (L#25).
- `md-ffi` and `md-server`: a few smoke and integration tests; slow tests gated by an environment variable at runtime (L#23); no test uses the network.
- Architecture invariants (dependency direction, no serde in domain crates, `unsafe` only where allowed) are `#[test]` checks in `xtask` (L#25).
- Correctness comes from these checks, clippy `-D warnings` and the landing check (ORCHESTRATION section 1 decision 10).

**AD-11. Features** (`P36:L120`).
Cargo features are additive only. One feature set per artefact: `phone` for `md-ffi`, `server` for `md-server`. No mutually exclusive features (L#3). Platform differences sit behind ports, not features.

**AD-12. Architecture documents** (`P36:L122-L127`).
- ARCHITECTURE.md in matklad's form: bird's-eye view, codemap, invariants (including absences such as "no domain crate depends on an adapter"), boundaries, cross-cutting concerns.
- C4 context and container views; containers: the Android app (both roles, A1:138), the employer iPhone app, the app server, PostgreSQL, the storage host, the map-build job.
- arc42 quality goals with measurable scenarios for X2: battery, install size, sync latency, cost per 10,000 users.
- ADRs in Nygard form (L#28).
- Numbering: P36 wrote that the step-2 brief named ADR-008 module structure and ADR-009 device integrity, but the orchestrator assigns ADR-008 to driving telematics. Settled now: ADR-009 is module structure, ADR-010 is device integrity.

## 5. Consequences

- **One source for pay, verification and flags** on phone and server, which removes drift between sides (ARC-03) and lets the employer's phone show flags when the driver's phone stops syncing (X3). *(state, inferred for the X3 effect)*
- **The structure is checkable.** Dependency direction, no serde in domain crates and the `unsafe` allow-list are `xtask` tests (AD-10), so the architecture is enforced by checks, not by review.
- **Many small crates with contracts first** gives parallel writers (UR-16) at the cost of a first contracts wave that every later crate waits on (AD-9). *(inferred)*
- **Hand-written conversion** between domain types and wire or FFI types is more code than serde derives; it keeps validating constructors in force (AD-4). *(inferred)*
- **Compile time against crate count** has not been studied (section 9, gap), so the number of crates is not justified by a measurement.
- **`md-sensing` is a stub** until ADR-008 lands; flags and rewards must not assume its API before then.
- **Server flag engine** is limited to evidence phones cannot see (AD-8), so the server does not author household content; this is narrower than A4:153-156 (conflict 4 in section 11).

## 6. Requirements served

ARC ids are P36's outline (`P36:L129-L144`); all are R1. UR ids are DEFINITION section 1.2.

| Id | Requirement (short) | Decision | Serves |
|---|---|---|---|
| ARC-01 | Flat virtual workspace, inherited dependencies and lints | AD-1 | UR-16 |
| ARC-02 | No domain crate depends on an adapter, UniFFI, axum, SQL or serde; checked by test | AD-2, AD-4, AD-10 | UR-16 |
| ARC-03 | Pay, verification and flag logic exist once, compiled into phone and server | AD-2, AD-8 | UR-10, UR-19, UR-18 |
| ARC-04 | Every R1 requirement id maps to exactly one owning crate in MODULE-MAP.md | AD-3 | UR-16 (check table is the MODULE-MAP writer's, section 9) |
| ARC-05 | The three API boundaries are versioned; nothing else is stable | AD-4 | UR-16 |
| ARC-06 | Per-operation error types, no foreign `From`, one log point | AD-5 | none (quality rule) |
| ARC-07 | Money is integer minor units with checked arithmetic | AD-6 | UR-14, UR-18, UR-19 |
| ARC-08 | One record envelope; upcasting; idempotent apply; no side effects on replay | AD-7 | UR-18, UR-10 |
| ARC-09 | Personal and large blobs outside the log, so deletion never rewrites the log | AD-7 | UR-4, UR-20, UR-9 |
| ARC-10 | Contracts first; one writer per crate; shared files follow named rules | AD-9 | UR-16 |
| ARC-11 | Each domain crate testable alone with no IO | AD-10 | UR-16, UR-12 (checks replace review) |
| ARC-12 | Additive features; platform differences behind ports | AD-11 | UR-16 |
| ARC-13 | The `md-sensing` slot is ready for ADR-008 | AD-3 | UR-22 |
| ARC-14 | Base install under 40 MB; map packs budgeted apart | AD-8 | UR-1 (maps are ADR-003's) |

Other UR rulings traced to crates in AD-3: UR-6 (`md-rewards`), UR-10 (`md-flags`), UR-23 (`md-notify`), UR-19 (`md-ledger`), UR-28 (`md-identity` and the `SignInChannel` port), UR-4 and UR-5 (`md-face`, `md-flags`).

## 7. Dependencies on other ADRs

- **ADR-001 to ADR-007:** every crate in AD-3 is cut from a named decision of these (cited in the table). Section 11 lists where they differ.
- **ADR-008 (driving telematics, reserved):** fills `md-sensing`. Not present when this file was written; this ADR changes nothing in AD-1 to AD-12 when it lands.
- **ADR-010 (device integrity):** records P22 appendix C behind the `md-integrity` port; this ADR only fixes the crate and its position.
- **ARCHITECTURE.md and MODULE-MAP.md:** other helpers' files; MODULE-MAP.md holds the decision rows for new crates and the per-crate blocks (AD-3, AD-9).
- **DEFINITION.md D-09 amendment:** pending; the architecture does not depend on its wording because storage is behind `MediaStore`.

## 8. Rejected and not taken

Rejections are in section 3 and in each decision. Not taken: a `libs/` folder (nothing is published, AD-1); mutually exclusive features (AD-11); a mock engine in place of SQLite or PostgreSQL in adapter tests (AD-10).

## 9. Open risks

- **R1 id coverage not yet extracted.** P36 did not pull the eight papers' appendix A ids, so ARC-04's check table belongs to the MODULE-MAP writer's read pass (`P36:L151`).
- **P22 appendix C not read by P36.** ADR-010 records it as written (`P36:L152`).
- **Behaviour on drivers' phones** (battery, OEM process killers, UniFFI sensor-batch cost) is a build and field-test risk, not a conclusion (A1 OR-2, OR-3, OR-5) (`P36:L153`).
- **Learning gaps** (`P36:L154-L159`): a server shell for a shared core is not described in any source read, so AD-2's shared domain crates are inferred from L#30-L#31; compile-time architecture (crate count against build time) not studied; XCFramework and Android packaging come only from Mozilla's notes (L#31); later parts of the Palmieri, Morrison and Vocke pages and of the Crux book were read only as tool summaries; MADR and C4 per-level detail not read.
- **Learning stance where sources differ** (`P36:L160`): Kladov favours whole-feature data-driven tests over mocks; Vocke and Morrison accept mocks. P36 follows Kladov for domain crates and uses hand-written port fakes only in `md-core` tests.
- **Enforcement of the architecture checks** depends on `xtask` tests that do not exist yet (no Rust code in the project); AD-10's invariants are intended, not yet shown failing once (ORCHESTRATION section 8: a check is shown failing before it is trusted).

## 10. Proposals (X3)

| Id | Proposal | Ruling |
|---|---|---|
| X3 (P36) | Run `md-flags` and the pay function on the employer's phone as well as the driver's, so an employer sees a flag even when the driver's phone stops syncing. No new requirement; a placement choice. | **ACCEPTED** by the orchestrator, 2026-12-05 (`P36:L161`). AD-8 unchanged. |

No new proposal was added by this write-up.

## 11. Conflicts found

Listed, not ruled on. Quotes are exact where marked.

1. **(Ruled OR-11, 2026-12-05 20:30-20:32: UR numbers are cited by DEFINITION section 1.2 only; ADR-004 and ADR-007 were corrected from UR-3 to UR-4 for face-check photos.)** **UR numbering differs between sources.** DEFINITION section 1.2 says UR-3 is "There is no legal deduction floor; the employer sets the floor" and UR-4 is the 30-day face-photo deletion (DEFINITION lines 63-64, **verified**). `.harness\ORCHESTRATOR-STATE.md:18` packs UR-1 to UR-8 into one line, and ADR-007 (and A2:16 per SL:76) cite face-photo deletion as UR-3. DEFINITION line 90 says its table is canonical and that the ADRs count differently. This ADR follows DEFINITION; ADR-007's text citing "UR-3" for face photos is the same rule as this ADR's UR-4. Still open: ADR-001 to ADR-007 are not corrected.
2. **(Ruled OR-2: the employer's device signs final pay and the server verifies; ADR-007 D3 and IDK-10 amended.)** **Final pay: who signs the figure.** AD-8 (conflict 6): the employer's device signs a final-pay record and the server verifies by recomputing. ADR-007 D3 (`ADR-007:L135`, **verified**): "Final pay is computed by the server from signed records only. It is itself a signed server record", and IDK-10 says "server-signed computation record". AD-8 states it keeps A2:79 and turns A7:133 into verification; ADR-007 is not amended, so the two texts disagree on the signer.
3. **(Ruled OR-1 and OR-7: AD-8 narrows ADR-004 A4's server flag engine; ADR-004 amended.)** **Server flag engine.** AD-8 (conflict 7) runs the flag engine on the server only for evidence phones cannot see. A4:153-156 (SL:82) lists the server as running the flag engine. AD-8 narrows it; ADR-004 is not amended.
4. **(Ruled OR-12: selfies, face-check photos and onboarding documents are stored on our server; the integrity crate does not own them.)** **Selfie and document storage against DEFINITION D-09.** D-09 (DEFINITION line 122, **verified**): "the selfie stays on the driver's phone and the employer may fetch any selfie on demand through the relay". A4 and A7 (D5) store them on the server. The orchestrator has settled server storage and D-09 is being amended; until that lands the text conflicts. FACE-CHECKS.md:287 (LT-1, via ADR-007 conflict 5) is superseded by the same ruling.
5. **(Ruled OR-8: the envelope gains ADR-007 D4's tree-head field; the log form stays open for P09.)** **Record and log form (open P09 task).** ADR-007 section 9 sets "one record and log form across ADR-002 and ADR-007, starting from ADR-007 D3/D4" as a P09 task. AD-7 fixes the envelope as the union of the two; the paper chains (INT-06, PAY-026, FUEL-016, PRV-005) are not reconciled here. Whether AD-7 closes that task is not stated.
6. **Posting device wording.** A6:110 and PAY-007 speak of "the posting device"; AD-8 (conflict 5) resolves it as "only the employer role's devices write money events". With accepted X3 the employer's phone also computes pay; the "one designated posting device" rule (ADR-007 conflict 7, PAY-LEDGER.md:227) is not restated and two co-equal owner devices have no hand-off rule here.
7. **Transport and employer wake.** AD-8 (conflicts 8-10) prefers A5 D3-D4 over A1:103, and the shell's `NetTransport` carries the duty WebSocket although A1:160 (CLI-5, SL:84) says sync transport goes through the shell's HTTP stack. The ADR-001 text is not amended.
8. **(Ruled OR-10: ADR-008 driving telematics, ADR-009 module structure, ADR-010 device integrity.)** **ADR numbering in P36 and in the step-2 brief.** `P36:L127` records the brief's ADR-008 module structure and ADR-009 device integrity. The orchestrator's settled numbering (ADR-008 telematics, ADR-009 module structure, ADR-010 device integrity) is used; any file that still cites the brief's numbers is stale.
9. **SMS wording in older text.** ADR-007 D1 was amended to UR-28 (passkey, invite code or QR, SMS later) per its section 4; SL:87 and `P36:L149` note "ADR-007 D1 is being amended". Any copy that still shows SMS-code enrolment as R1 conflicts with UR-28.

## 12. Journal (decisions / ruled out / corrections)

- 20:28 (clock): read ORCHESTRATION.md in full, `archive\.harness\P36-STATE.md`, ADR-007 (for form and the final-pay line), `source-lines.md` and the DEFINITION lines 61-90, 122. No decision was added, changed or dropped.
- Ruled out: re-reading ADR-001 to ADR-006 and the learning record; their content is cited through P36 and SL as given.
- ADR-008 file checked at 20:28: not present, so `md-sensing` is cited as reserved.
- The orchestrator's five settled items were recorded in section 2 and applied in AD-3 and AD-8 and section 10 as annotations; AD-1 to AD-12 text is otherwise P36's.
- 20:35 (clock): rulings OR-1, OR-2, OR-6, OR-8, OR-9, OR-10, OR-11, OR-12 applied (AD-3 `md-sensing` row and MediaStore note, AD-7, AD-8 conflict 7, section 11 entries 1, 2, 3, 4, 5, 8). Open for P09, not decided: the log form; LiteRT as a second native library and its place in the install-size budget; the arc42 quality scenarios (AD-12).

DONE 2026-12-05 20:30:00 +0500
