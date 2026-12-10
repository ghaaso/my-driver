# My Driver: build plan

Written 2026-12-05 by a build helper from P09's decisions (`docs\plan\work\P09\decision-record.md`, P9-1 to P9-15, cited "P9-n"), with `archive\.harness\P09-STATE.md`. This file writes the decisions up for the build coordinator and changes none. Process rules are not repeated here: read `docs\orchestration\ORCHESTRATION.md` §4, §5, §8, §9 and `docs\plan\staged\build-kit\merge-note.md` §6 (what each gate refuses, row format) and §8 (the landing check and kit configuration). Companion files: `docs\architecture\MODULE-MAP.md` (crate blocks, R1 id table), `.harness\build-plan\md-*.json` (unit rows), `docs\plan\staged\build\` (staged BUILD-STATE form, WIDTHS, builds.json and merge note). `.harness\BUILD-STATE.md` and `.harness\WIDTHS.md` do not exist yet and are not created by the plan's writers; they are placed when the build starts (section 9; first step: section 11).

The user's ruling UR-16 (`docs\product\DEFINITION.md` §1.2) outranks this plan: "the architecture split should be optimized to the maximum for parallelism and different writers on the same file the stuff we proved that is safe and works and is fast compared to one writer". All coding runs on Sonnet at medium or high effort, and no review sessions run (ORCHESTRATION §1 decisions 10, 11).

## 1. Workspace and crates (P9-1, P9-2, P9-3)

**Workspace folder** is the repository root: virtual root `Cargo.toml`, `crates\md-*\`, `crates\xtask\`, `rust-toolchain.toml` (channel `1.100.0`, clippy and rustfmt), `clippy.toml`, `.cargo\config.toml` (it does not set `net.offline`; offline is passed per command so the one fetch can run). `kit.json` therefore needs no `--workspace` (merge note §8), and `builds.json` `code` gets `"crates"` beside `"{copies}"` (a data edit by the orchestrator; run `build-kit.test.mjs` after it).

**Crates: 30.** AD-3's 26 crates stay (ADR-009 §4, `docs\architecture\ARCHITECTURE.md` §3). Four domain crates are added, each layer 1, pure, sans-IO, each needing a decision row in MODULE-MAP.md:

| Crate | Holds | Note |
|---|---|---|
| `md-workflow` | checklist templates and versions, schedules, instances, forward-only wizard, errands and transitions, waivers, pending-review items (WF-16..29, 38, 39) | 37 WF rows fit no AD-3 crate |
| `md-consent` | versioned hashed notices (English, Urdu), hash-chained consent log, monitoring-clause record, under-18 refusal, exports, retention deadlines (PRV rows not owned elsewhere) | |
| `md-traffic` | alert relevance to a car's corridor (H3), dedupe, expiry, owner wording, fleet speed aggregation (TRAF-001..005) | at risk (P37-1): default path only, our own fleet as source |
| `md-face-litert` | LiteRT C API binding, `unsafe` FFI, layer 3 | built only in the gated Android rows (P9-5) |

Totals: md-types, 17 domain crates, md-core, 10 adapters (including `md-face-litert`), xtask. Row mapping defaults (MOV, INT, FUEL, FACE, PAY, G, RWD, PROF, WATCH, FIND, DRIVE; hours and duty to `md-attendance`; evidence-gap report to `md-flags`; WF-35 to `md-ledger`; anything fitting no domain crate to `md-core`, marked "orchestration") are in P9-2 and are applied in MODULE-MAP.md.

**Weekly driving score (P9-3):** `md-sensing` owns `DrivingEvent`, `TripDrivingSummary` and the weekly score (module `score`, a pure function of signed summaries). It is compiled into every build; only `md-core`'s employer-role and server use cases call it; the driver role never does (OR-1). An `xtask` test checks no driver-role use case in `md-core` references `md_sensing::score`.

**Log form (P9-4):** per-device chain on every record (`md-records`), a per-household append-only Merkle log (RFC 9162 hashing, module `merkle`, pure, in `md-records`), tree heads signed by `md-server` through a `ServerSigner` port, each envelope quoting the latest tree head its author has seen.

**LiteRT (P9-5):** `md-face` holds the flow and a `FaceMatcher` port; no native ML code is in the host build. The Android row `md-x-size` measures base install, LiteRT runtime and model and fails above 40 MB; fallback is ONNX Runtime behind the same port (OPEN-RISKS AS-6).

**Scenarios that change the build (P9-6):** install size is the `md-x-size` row; battery, sync latency and find-my-driver cadence are device and field measurements (DRIVE-005, WATCH-006, FIND-001), listed as evidence rows, not built by cargo; cost per 10,000 users is the later operations row `md-x-load`; the `md-ledger` phone-versus-server parity test (AD-10) is a full-suite item.

## 2. Order of work (P9-7, P9-8)

Unit names start `md-` (builds.json prefix). Needs are code needs only (ORCHESTRATION §9 build-ahead). Every wave-3 unit needs only the contracts.

| Wave | Units | Needs |
|---|---|---|
| 0 | `md-skeleton` | the user's OK for D1 |
| 1 | `md-c-records` | `md-skeleton` |
| 2 | `md-c-ports`, `md-c-wire` (parallel) | `md-c-records` |
| checkpoint | full suite, meter reading, re-price (sections 6, 7) | waves 0-2 landed |
| 3 | 25 domain units and 8 adapter units, all in parallel (below) | contracts; adapters also `md-c-wire` |
| 4 | `md-core-driver`, `md-core-employer`, `md-core-session` | the domain crates each orchestrates |
| suite | full suite after wave 4 | wave 4 landed |
| 5 | `md-ffi`; `md-server-api` | `md-ffi`: all three core units; `md-server-api`: `md-core-employer`, `md-store-pg`, `md-server-edge`, `md-relay`, `md-push`, `md-archive` |
| end | `md-suite` (kind run, phase A, Sonnet judged): the full suite | everything above |
| held | `md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load` | Hold until the user's install OK (D3, D4) |
| AI-1 | `md-ai-contract`, then `md-ai-svc`, `md-ai-jobs`, `md-docread`, `md-readers-rules` (parallel), then `md-x-ai-wire`, `md-ai-ops`, `md-ai-bench`; held: `md-face-svc`, `md-x-face-wire`, `md-face-burst` | the user's go on wave AI-1 (UR-30); D7-D10 per row |

### Contract units (serial, then two parallel)

1. `md-skeleton` (build-invariant): root `Cargo.toml` with every member and every external dependency in `[workspace.dependencies]` (section 8 list), every crate folder with its complete `Cargo.toml` (all R1 dependencies, `workspace = true`), `lib.rs` with every module pre-declared (one empty file per module, header comment naming the owning unit), toolchain and clippy files, `[workspace.lints]` (`unsafe_code = "forbid"`, overridden in `md-ffi`, `md-store-sqlite`, `md-face-litert`), `[profile.dev] debug = "line-tables-only"`, `[profile.release]` per ADR-001 D9, all of `md-types`, and `xtask` with the invariant tests (ARCHITECTURE §8 items marked [test]; dependency direction; no serde or anyhow in domain crates; no `aws-lc-sys` or `openssl-sys` in `Cargo.lock`; the score check; every module file owned by exactly one unit). It runs `cargo generate-lockfile` and `cargo fetch` once, after the user's OK for D1. Everything afterwards is `--offline --locked`.
2. `md-c-records`: envelope, canonical CBOR by hand on `minicbor`'s encoder (no serde), per-device chain, `merkle` module, sealed `RecordKind` trait, record-type tag ranges allocated per crate (a table, so no crate edits another's tags), projection and upcaster traits.
3. `md-c-ports` (needs 2): every port trait with its error enum in each owning crate's `ports.rs`: the twelve shell traits mirrored in `md-core::ports` (bridged by `md-ffi`), `Store`, `MediaStore`, `PaymentRail`, `SignInChannel`, `FaceMatcher`, `ServerSigner`, `WakeChannel`, and an injectable `Clock`. Plus one in-memory fake per port in each crate's `testkit` module (feature `testkit`, additive).
4. `md-c-wire` (needs 2): `/v1` route list and DTO structs in `md-wire` (serde lives only here), problem+json error shape, PostgreSQL migration numbers allocated per adapter area (ranges, append-only within a range), SQLite schema version table.

### Wave 3, domain units (25; need `md-c-ports`)

`md-records-log`, `md-identity-enrol`, `md-identity-roles`, `md-integrity`, `md-attendance-duty`, `md-attendance-hours`, `md-location`, `md-maps-pack`, `md-maps-match`, `md-fuel`, `md-face`, `md-flags-engine`, `md-flags-evidence`, `md-ledger-book`, `md-ledger-pay`, `md-rewards`, `md-notify-outbox`, `md-notify-watchdog`, `md-sync`, `md-sensing-detect`, `md-sensing-score`, `md-workflow-checklists`, `md-workflow-errands`, `md-consent`, `md-traffic` (marked at risk).

### Wave 3, adapter units (8; need `md-c-ports` and `md-c-wire`)

`md-store-sqlite`, `md-store-pg`, `md-wire-codec` (hand conversions; needs `md-c-records` only), `md-relay`, `md-push`, `md-archive`, `md-mapbuild` (OSM PBF to road pack and place index; the Planetiler basemap is an operations row), `md-server-edge` (axum edge stack, auth, RLS tenant setting, jobs table).

**Totals:** 4 contract + 33 wave-3 + 3 wave-4 + 2 wave-5 + 1 suite = 43 host units; 4 gated rows; 47 rows in all. Wave AI-1 adds 11 rows (8 host, 3 held for the face licence).

### Row fields (merge note §6, "Row format")

`unit`, `phase` ("B" builders, "A" for `md-suite`), `kind`, `model` ("sonnet" for every row), `needs`, `expected_M`, `limit_M`, `skills`, `lane`, plus fields the gates ignore: `owns` (module files), `tests` (R1 ids to test functions `<area>_<nnn>` in `tests/it/<suffix>.rs`), `basis`.

- Kind `build-invariant`: `md-skeleton`, `md-c-records`, `md-c-ports`, `md-records-log`, `md-identity-enrol`, `md-integrity`, `md-ledger-pay`. Kind `build`: all other builders. Kind `run`: `md-suite`.
- Skills (ORCHESTRATION §13; letters R ownership, M error-handling, P async, C type-design, S security-audit, W unsafe-ffi): contract units `C,M`; domain units `C,M`; units taking untrusted input (`md-identity-enrol`, `md-integrity`, `md-records-log`, `md-wire-codec`, `md-server-edge`, `md-server-api`, `md-sync`) add `S`; async adapters (`md-store-pg`, `md-relay`, `md-push`, `md-archive`, `md-server-edge`, `md-server-api`) `P,M`; `md-store-sqlite` `M,W`; `md-ffi` `M,W,S`; `md-face-litert` `W,M`; `R` is never in a row (a builder reads it only on a borrow error); `md-suite` none.
- Rows with no R1 id (12 units: `md-c-ports`, `md-c-wire`, `md-core-session`, `md-face-litert`, `md-ffi`, `md-mapbuild`, `md-push`, `md-store-sqlite`, `md-wire-codec`, `md-x-android-lib`, `md-x-load`, `md-x-size`) each name their own invariant tests in `tests.ids` (`<area>_inv_<nnn>`) and their test file in `tests.file`; the list, with what each checks and its source, is MODULE-MAP.md section 5 ("Invariant tests of units with no R1 ids"). `md-x-size` keeps its file in `xtask` (no crate of that name exists) and `md-x-load` in `md-server`; their `tests.crate` says so. Gated ones (`MD_ANDROID=1`, `MD_SLOW=1`, `MD_PG_URL`) are `#[ignore]` with a reason and counted.
- Lanes: `contract` (4), `domain` (25), `adapter` (8), `core` (3), `top` (2), `suite` (1), `android` (4), `ai` (8 rows, 1 held; the three held face rows sit in `ai`, `top` and `android`).

### Wave AI-1, local AI on the user's PC (UR-30; P59)

Sonnet builders; E and limit from section 6 (builder 4/10 M, contract and core 6/12 M, build-invariant like `md-x-server-pg` 7/15 M, all `r57-0173`; run (judged) 1.4 M from `hc1-0110` with the run fence 2.6 M). Contracts C-1..C-7: .harness/units/P59-local-ai.md T2. Row files: `.harness/build-plan/<unit>.json`.

| # | Unit | Kind, lane | Needs | Owns | One check | E / limit M | Gate |
|---|---|---|---|---|---|---|---|
| 1 | `md-ai-contract` | build, ai | landed `build` tip | `crates/md-wire/src/ai.rs` (+1 `pub mod ai;` line in md-wire lib.rs); one `md-ai` 6000-6999 block in `pg_migrations.rs`; the `proposal` field in md-wire's media upload response type (own block); `contracts/ai/**` | `crates/md-wire/tests/it/ai_contract.rs`: ai_contract_inv_001-004 (every fixture parses with deny_unknown_fields; kind strings round-trip; ranges disjoint; response without `proposal` still parses) | 6 / 12 | none |
| 2 | `md-ai-svc` | build, ai | 1 | `cpp/md-ai/**` (CMake, C++17, ORT C++ CUDA EP, PP-OCRv5 server det+rec, C-3 routes) | in the test WSL distro: `cmake --build` + `ctest`: fixed image gives a response matching the C-4 fixture shape; `/live` with no GPU; `/ready` 503 until loaded; 504 past deadline | 6 / 12 | D7, D8 |
| 3 | `md-ai-jobs` | build-invariant, ai | 1 | `crates/md-ai-jobs/**` (migrations 6000-6001, queue, workers, breaker, stop switch, readiness poll, HTTP client on `reqwest`, fake md-ai replaying C-4) | `crates/md-ai-jobs/tests/it/ai_jobs.rs`: ai_jobs_inv_001-008 (idempotent enqueue; two workers never take one job; deadline drop; priority and shedding; one retry then `dead`; breaker; stop switch; not-ready gives `no_proposal`); PostgreSQL tests `#[ignore]` on `MD_PG_URL`, run quoted | 7 / 15 | none |
| 4 | `md-docread` | build, ai | 1 | `crates/md-docread/**` (`PdfText` via `lopdf`, QR via `rxing`) | docread_inv_001-003 (text layer read; QR decoded; malformed PDF refused without panic) | 4 / 10 | D9 |
| 5 | `md-readers-rules` | build, ai | 1 | `crates/md-readers/**` (pure functions: P1 pump/odometer parse and checks, P2 payout parsers and rules, P3 NIC/licence rules, shadow record type) | readers_inv_001-008 (litres x price near amount; odometer >= last; litres <= tank; receipt = pump amount; payout amount/date/reference/duplicate; NIC 5-7-1 and card = licence; expiry in future; shadow record holds no raw text) | 4 / 10 | none |
| 6 | `md-x-ai-wire` | build, top | 3, 4, 5 | `crates/md-server/src/x_ai.rs` (new); own blocks in `routes.rs` (media upload: enqueue, up to 3 s wait, C-5), `main.rs` (C-6, worker start), `metrics.rs` (queue depth, time in queue, per-kind latency, fallback rate, accepted/edited/rejected) | `crates/md-server/tests/it/x_ai.rs`: x_ai_inv_001-005 with the fake (proposal within 3 s; slow gives none, then via sync; md-ai down leaves server unaffected; owner-verify mismatch gives one flag; stop switch) | 6 / 12 | via 4 (D9) |
| 7 | `md-ai-ops` | build, ai | 2 | `ops/ai/**` (`models.lock`: file, URL, SHA-256, licence; fetch script refusing a hash mismatch; systemd `md-ai.service` with `Restart=on-failure`, backoff, start-limit cap), `docs/ops/LOCAL-AI.md` | in the test distro: `systemd-analyze verify md-ai.service`; fetch script dry run refuses a wrong hash | 4 / 10 | D7, D8 |
| 8 | `md-ai-bench` | run (judged), ai | 2, 6, 7 | `ops/ai/bench/**`; result `.harness/units/md-ai-bench.md` | on the 5070: per-kind latency p50/p95, total GPU memory peak (nvidia-smi totals; per-process not available in WSL), host RAM; the quality bar later from shadow labels | 1.4 / 2.6 | D7, D8 |
| 9 | `md-face-svc` | build, ai | 2 | `cpp/md-ai/src/face/**`, face tests | ctest: enrol gives a template; verify same person passes, different fails on fixtures | 4 / 10 | face licence, D10 |
| 10 | `md-x-face-wire` | build, top | 3, 9 | `crates/md-server/src/x_face.rs`, migration 6002 (templates), UR-4 deletion kept | x_face_inv_001-003 | 4 / 10 | face licence |
| 11 | `md-face-burst` | build, android | 1, 10 | phone capture and signed upload of bursts (OA-12) | Android unit test | 4 / 10 | face licence, D3 |

- Order: 1, then {2, 3, 4, 5} in parallel, then 6, then 7, then 8. Face rows 9-11 held. Width: within WIDTHS (at most 8 builders; md-server units 2).
- Repair reserve: 2 units x 4 / 10 M.
- Sums: rows 1-8 E 38.4 M (limits 83.6 M); face rows 12 M (30 M); repairs 8 M (20 M). Wave AI-1 without face E 46.4 M; with face 58.4 M. No measured Sonnet C++ builder record exists; rows 2 and 9 use the Rust builder basis.
- Existing rows: `md-face-litert` is retired (UR-30: phones carry no models; not built); `md-x-size` is re-pointed to "no ML runtime in the APK"; D4 (LiteRT) is not fetched.
- The C++ row's check is cmake/ctest run by its builder through kit-queue and quoted in its hand-back; `tools/landing-check.mjs` runs cargo only and is unchanged.

## 3. Shared-file rules (P9-7; ORCHESTRATION §9)

Two writers never edit one file at once; parallel writers each get their own copy and land one at a time through the check (ORCHESTRATION §9, merge note §8). UR-16's "different writers on the same file" is met only by the proven form: own copies, line-disjoint edits, serial landing through the check.

- Root `Cargo.toml` and `Cargo.lock`: written by `md-skeleton` only. A later unit needing a dependency raises a `Hold` and the coordinator runs a dependency unit; `--locked` refuses anything else.
- Each crate's `lib.rs`: fixed by the skeleton; units fill only the module files they own (header comment names the owner).
- `ports.rs` of each crate: written only by `md-c-ports`.
- `MODULE-MAP.md`: one block per crate.
- Record-type tags and PostgreSQL migrations: pre-allocated ranges per crate or area, never shared.
- `tests/it/main.rs` per crate: one `mod` per test file, sorted, one line per unit; two units adding different lines merge as a union, and kit-unit's exit 2 catches a collision.
- Every module file is owned by exactly one unit; an `xtask` test enforces it.

## 4. Widths, queue and disk rule (P9-12; ORCHESTRATION §4)

- Ceiling: at most 20 helpers running at once, helpers of helpers counted (ORCHESTRATION §4).
- Proposed `.harness\WIDTHS.md`, staged under `docs\plan\staged\build\` and placed only when the build starts (count-gate reads the live file at once): `width "build*: Rust md-*" 8` (8 unit copies x about 5 GB targets = about 40 GB of target folders at once; the coordinator first measures the free space of the drive that holds the target folders and holds new starts under 40 GB free; raise the 8 after wave 3 measures target size) and `width "*: Rust md-server*" 2` (two server units, heavy tokio and axum targets).
- Builders' cargo commands go through `kit-queue --dir .harness\lane-cargo`, at most 4 slots (ORCHESTRATION §4), so 8 writers share 4 compile slots. HE ran at most 2 gated builders at once and up to 21 units in all (`archive\docs\harness\PARALLEL-AUDIT.md`); the widths here are proposals to be measured, not measured figures.
- Disk rule: target folders live outside the repository and outside any synced folder (default `C:\my-driver-work\target-<unit>`, merge note §8; on a machine with another work folder, set `LANDING_TARGET` and `kit.json` `copies_dir` to it before the first start). The free space is measured on the machine the build runs on, never taken from this plan. The coordinator deletes a unit's target folder after its landing and holds new starts while C: has under 40 GB free. No `kit-unit` verb removes landed copies.

## 5. Landing and the full suite (P9-11)

- Each landing runs `tools\landing-check.mjs` as placed (touched crates; clippy `-D warnings` and `cargo test`, `--offline --locked`; merge note §8). The first landing (`md-skeleton`) touches the root, so it runs the whole workspace. Before the first `land`, in `md-skeleton`'s copy, plant a clippy lint and see the check fail (merge note §9 item 5), once.
- Full suite (ORCHESTRATION §8: before work starts on a newly landed dependency, and at the end): after waves 0-2, after wave 4, and at the end. It is `node tools\landing-check.mjs --all` through `kit-queue`; then `MD_SLOW=1 MD_PG_URL=<docker postgres> cargo test --workspace --offline --locked` (ignored fixture tests stay ignored and their count is reported); then `cargo test -p md-ledger --features phone` against `--features server` (parity); then `cargo build -p md-server --release --offline --locked`. Run by `md-suite` (kind run, Sonnet judged) on the merged `build` tip. A failing end suite is a fault, not a flake, unless it passes alone (ORCHESTRATION §8).
- Tests (P9-10): the 12 units with no R1 id get invariant tests named `<area>_inv_<nnn>` (MODULE-MAP.md section 5; for example every port has a fake that passes the port's contract tests, `md-store-sqlite` asserts SQLite 3.51.3 or later, `md-ffi` checks 128-bit integer support, `md-x-size` fails above 40 MB). Each of the 292 R1 rows gets one test function named after its id in the owning unit's `tests/it/<suffix>.rs`, the criterion sentence as doc comment; red lines RL-01..RL-27 each get one invariant test (in `xtask` where structural). Device, field and Play criteria get a host test of their logic with fixtures, or `#[ignore = "fixture: <name> pending (evidence row)"]`, counted and listed, never silent, and an entry in the evidence list (DRIVE-001/005, FACE-05/14/15, WATCH-006, FIND-001/002, MOV-004/005/019/039/040, PRV-021, INT-14). Time-passing criteria use the `Clock` port. Slow tests are gated by `MD_SLOW=1`, PostgreSQL tests by `MD_PG_URL`.

## 6. Price and cap (P9-13)

**Basis.** No measured record of a Sonnet Rust-crate builder exists (learning record Q8). The nearest measured basis is r57-0173, an Opus builder unit with all its helpers, 32.3 M, which included successors, helper fan-out and fix rounds. A single Sonnet builder with no helpers and no review is taken as expected 4 M, limit 10 M per unit (10.0 M is the Sonnet test-builder limit, ORCHESTRATION §5). Contract units, `md-ledger-pay`, `md-core-*`, `md-ffi` and `md-server-api`: expected 6 M, limit 12 M. `md-suite`: expected 1.4 M (run, hc1-0110), limit 2.6 M. These are estimates, not measurements, and the limit lines in briefs cite a record id (merge note §6, fan-out gate rule 2).

| Step | Count | Expected | Limit |
|---|---|---|---|
| Contract units | 4 | 24 M | 48 M |
| Wave-3 units | 33 | 132 M | 330 M |
| Core, top units | 5 | 30 M | 60 M |
| Suite runs (after wave 2, after wave 4, end) | 3 | 4.2 M | 7.8 M |
| Fetch and setup runs (Haiku run) | 2 | 0.8 M | 2.0 M |
| Repair units for failed landings (HE: 22 of 108 checked landings failed; assume 20 %) | 9 | 36 M | 90 M |
| Wave AI-1 units (P59) | 8 + 3 held | 38.4 M (face 12 M) | 83.6 M (face 30 M) |
| AI-1 repairs | 2 | 8 M | 20 M |
| Coordinator (Sonnet session; build root about 0.24 M a call, r57-0173; about 8 calls per unit) | 1 | 85 M | none |
| Total | | about 311 M (the rows sum to 312.0 M; P9-13 states about 311 M) | |

The 350 M cap proposal below predates wave AI-1; the AI-1 rows above are not in the total.

**Proposed cap: 350 M tokens** (expected plus about 13 %), with a checkpoint after the contract units (waves 0-2). HE's note that coordination cost is about as much as the building (merge note §8) puts the risk above this; the cap stops the job and asks the user (ORCHESTRATION §5). The cap is the user's to agree before the first wave; until then it is a proposal.

**What the first units measure.** Waves 0-2 measure the real token cost of a Sonnet Rust builder, of the four contract units, and of one landing check on cargo (which has never run on cargo, merge note §8). Before wave 3 the coordinator re-prices every remaining row from those figures (ORCHESTRATION §5) and checks the measured size of a unit target folder against the width proposal (section 4). If the re-price puts the total above the cap, the build stops and asks.

**Meter.** Stop line 95 %. The orchestrator reads the weekly and five-hour meter on the machine and account that run the build (the readings of 2026-12-05 taken when this plan was written do not carry over). How many tokens a weekly percent holds is not measured here (open decision C20), so the user decides whether the build starts before the next weekly reset. The meter is read in a message before each wave, never in the same message as the starts (ORCHESTRATION §5).

## 7. Checkpoint after the contract units

When `md-skeleton`, `md-c-records`, `md-c-ports` and `md-c-wire` have landed: (1) run the full suite (section 5) as `md-suite`; (2) record spent tokens per contract unit in `.harness\BUILD-STATE.md`; (3) re-price waves 3 to end against the measured figures; (4) read the meter and compare spent plus unused limits plus the next limits to the cap; (5) report to the orchestrator, who asks the user if the cap would be overrun. Wave 3 starts only after this checkpoint.

## 8. Download and install list (P9-14) and the one fetch (P9-9)

Nothing below is downloaded without the user's word (ORCHESTRATION §12; binding decision 1).

| # | Item | Gates | When |
|---|---|---|---|
| D1 | One `cargo generate-lockfile` and `cargo fetch` of the P9-9 crates and their dependencies (crates.io, a few hundred crates, tens of MB) | every unit (`--offline --locked` from then on) | before `md-skeleton` lands |
| D2 | Docker Desktop started by the user, plus one pull of the `postgres:17` image (or a native PostgreSQL 17 install) | `md-store-pg` integration tests and the full suite's PostgreSQL part; nothing else waits | before `md-store-pg` lands (its tests are gated by `MD_PG_URL` until then) |
| D3 | `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`; Android NDK r28 or later with SDK command-line tools and platform-tools/adb; `cargo install cargo-ndk` | the four gated Android and operations rows; no host unit | after the host build |
| D4 | LiteRT C API prebuilt for Android, with its model | `md-face-litert`, `md-x-size` | not fetched (UR-30) |
| D5 | Java 17 and Gradle; Planetiler and the `pmtiles` CLI | the Android shell (UI work, parked) and the basemap build job | later |
| D6 | Optional: cargo-nextest, cargo-deny with its advisory database, cargo-mutants | nothing required; each would add a check | the user's choice |
| D7 | C++ toolchain in the WSL distro: CMake, C++17 compiler, CUDA toolkit for WSL-Ubuntu 12.8+ or 13.x with no Linux driver, cuDNN 9, ONNX Runtime Linux GPU C++ release | `md-ai-svc`, `md-ai-ops`, `md-ai-bench` | before `md-ai-svc` |
| D8 | PP-OCRv5 server det + rec ONNX, Apache-2.0, pinned by SHA-256 | `md-ai-svc`, `md-ai-bench` | with D7 |
| D9 | Rust crates `lopdf` and `rxing` plus one lockfile update | `md-docread`, `md-x-ai-wire` | before `md-docread` |
| D10 | Face weights, after the licence is confirmed | `md-face-svc` | held |
| none | iOS (`aarch64-apple-ios`, XCFramework) | needs a Mac (ADR-001 A1:134); out of scope on a Windows machine | not planned |

**Fetch list (D1).** Declared in the root `[workspace.dependencies]` as `"<major.minor>"` requirements; `Cargo.lock` pins exact versions once. Versions were read from the crates.io sparse index on 2026-12-05 at 20:37 PST (newest non-yanked stable). `default-features = false` everywhere unless a feature list is given; the skeleton sets features and proves the lock holds no `aws-lc-sys` or `openssl-sys` (xtask test). All MSRVs are at most 1.89, below the 1.100.0 toolchain. `rand_core` is not declared directly.

| Crate | Version | Used by | Crate | Version | Used by |
|---|---|---|---|---|---|
| thiserror | 2.0.21 | all lib crates | tracing-subscriber | 0.3.23 | md-server |
| anyhow | 1.0.105 | md-server, xtask | reqwest (rustls, no aws-lc) | 0.13.5 | md-push, md-archive |
| p256 (ecdsa) | 0.14.0 | md-records, md-identity, md-push | rustls | 0.23.48 | via reqwest |
| ecdsa | 0.17.0 | md-records | rsa | 0.10.0 | md-push |
| ed25519-dalek | 3.0.0 | md-records, md-server | base64 | 0.23.1 | md-push, md-wire |
| sha2 | 0.11.3 | md-records, md-ledger, md-consent | hex | 0.4.3 | md-records, md-wire |
| minicbor | 2.3.1 | md-records, md-wire | aes-gcm | 0.11.1 | md-archive |
| serde (derive) | 1.0.229 | md-wire, md-server, md-ffi, xtask | zeroize | 1.9.2 | md-archive, md-identity |
| serde_json | 1.0.154 | md-wire, md-server, xtask | getrandom | 0.4.3 | adapters only |
| jiff | 1.1.0 | md-wire, md-server | bytes | 1.12.2 | adapters |
| h3o | 0.11.1 | md-traffic, md-mapbuild | futures-util | 0.3.34 | md-relay, md-server |
| rusqlite (bundled) | 0.43.0 | md-store-sqlite | uniffi | 0.33.0 | md-ffi, xtask |
| tokio | 1.54.1 | adapters, md-server | osmpbf | 0.3.8 | md-mapbuild |
| tokio-util | 0.7.20 | md-server | proptest (dev) | 1.12.0 | md-ledger, md-records, md-maps |
| tokio-postgres | 0.7.19 | md-store-pg | insta (dev) | 1.49.0 | domain crates |
| deadpool-postgres | 0.15.0 | md-store-pg | tokio-tungstenite (dev) | 0.30.0 | md-relay, md-server |
| postgres-types | 0.2.15 | md-store-pg | http-body-util (dev) | 0.1.5 | md-server |
| axum (ws) | 0.8.9 | md-server-*, md-relay | cargo_metadata | 0.23.1 | xtask |
| tower | 0.5.3 | md-server | tracing | 0.1.44 | md-core, adapters (facade only in md-core) |
| tower-http | 0.7.1 | md-server | | | |

Notes carried from P9-9: `rusqlite`'s bundled SQLite must be 3.51.3 or later (a test asserts it; a lower version is a value placeholder raised to the orchestrator); `uniffi`'s first test in `md-ffi` checks 128-bit integer support; `tokio` is never in `md-core` or domain crates; `serde` is never in domain crates.

## 9. BUILD-STATE and the held rows (P9-12)

Staged, not placed (files under `docs\plan\staged\build\`; the orchestrator places them per C3 style when the build starts):

- `.harness\BUILD-STATE.md` form (merge note §6): line 1 `Session <coordinator 8 hex>, kind orchestrate`; `Cap <n> M tokens` (section 6); `Meter line 95 %`; a units table (unit, agent id, started, landed exit, target size GB); the Hold line `Hold md-x-android-lib, md-face-litert, md-x-size, md-x-load: android and operations rows wait for the user's install OK (download list item D3), 4 rows`. The coordinator's `Session` line is the last Session line (floor-gate binds the last one). Builders are helpers of the coordinator, so no other Session line is needed.
- The gates stay dormant while `.harness\BUILD-STATE.md` and `.harness\build-plan\` do not both exist (merge note §6, unit-gate and floor-gate). Placing BUILD-STATE.md arms unit-gate and floor-gate for the named session; place it only with the 47 rows present and the staged `builds.json` in force.

**Held rows** (Hold `all-android` until the user's install OK, S2 Q3 ruling): `md-x-android-lib` (cargo-ndk build of `md-ffi` for arm64-v8a, armeabi-v7a, x86_64), `md-face-litert`, `md-x-size` (base install, LiteRT, model; 16 KB alignment by `llvm-objdump` and `zipalign`), `md-x-load` (server load test, an operations row). They need D3 and D4 (D2 for the load test's PostgreSQL), and no host unit waits on them.

**Evidence rows not built by cargo** (P9-6, P9-10): DRIVE-005, WATCH-006, FIND-001 field measurements; fixture-pending tests listed by the full suite with their count.

## 10. Small fixes (P9-15)

Separate from the build: `docs\architecture\adr\ADR-002-local-first-data.md` lines 16, 94, 97, "UR-3" for face photos becomes "UR-4" (DEFINITION §1.2; OR-11); ADR-004 R-16 gets "superseded by OR-7" in its "P09 task" wording; one journal line in each file. Done by a separate helper, not this plan's writer.

## 11. First step of the build (settled by P40)

The files staged in `docs\plan\staged\build\` (`builds.json`, `WIDTHS.md`, `BUILD-STATE.md`, `merge-note.md`) are **placed by the implementer's orchestrator at build start**, in the order of the merge note's section 4 (rows and plan present; place `builds.json` and run `build-kit.test.mjs`; place `WIDTHS.md`; place `BUILD-STATE.md` with the coordinator's id, last; start the coordinator as a fresh session). Nothing is placed earlier, because:

- `BUILD-STATE.md` needs the coordinator's session id (its first line is `Session <8 hex>, kind orchestrate`), which exists only once the coordinator session does; and placing it arms unit-gate and floor-gate for that session at once.
- `WIDTHS.md` is read at once by count-gate: placed early it would cap helpers that match `build*: Rust md-*` before the build exists.
- `builds.json`'s `code` entry `crates` refuses a writing helper whose prompt names `crates`, so it is placed only when the build is about to start (after it, a non-unit writing helper may not name `crates` in its prompt).

Before the first unit starts the orchestrator also measures, on the machine the build runs on: the free space of the drive that will hold the target folders (hold new starts under 40 GB free) and the processor count (the width of 8 and the 4 queue slots in `kit.json` are proposals, not figures of that machine), and sets the machine's own paths in `kit.json` (`check_one`, `check_all`, `copies_dir`) and `LANDING_TARGET`. The user's OK for download item D1 comes before `md-skeleton` lands (section 8).

DONE 2026-12-05 20:43:30
