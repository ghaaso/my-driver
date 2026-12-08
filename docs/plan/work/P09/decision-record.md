# P09 decision record (step 2): workspace, contracts, units, fetch, widths, cost

Written 2026-12-05 from 20:40 PST by the P09 session (kind analyse, Opus high), from: my learning record `docs\learning\P09-learning-record.md` (cited "LR §x"); the orchestrator's step-2 message of 20:36 (cited "S2"); ADR-009 §4 AD-1..AD-12 (read L53-175); `docs\architecture\ARCHITECTURE.md` §3-§10 (read L43-226); `docs\architecture\work\ADR-RULINGS-2026-12-05.md` (read in full); the R1 row titles of WF, PRV, G, PROF, WATCH, TRAF, FIND (grep of DEFINITION §3). Process rules are ORCHESTRATION §4, §5, §8, §9 and merge note §6, §8; this record points at them. **AD-1..AD-12 are kept unchanged.** Decisions are P9-n. Sonnet helpers write up the deliverables from this record and decide nothing.

The user's words for UR-16, verbatim, relayed by the orchestrator on 2026-12-05: "the architecture split should be optimized to the maximum for parallelism and different writers on the same file the stuff we proved that is safe and works and is fast compared to one writer".

## P9-1. Workspace folder

The workspace is the **repository root**: root `Cargo.toml` (virtual), `crates\md-*\`, `crates\xtask\`, `rust-toolchain.toml` (channel `1.100.0`, components clippy, rustfmt), `clippy.toml`, `.cargo\config.toml` (only `[net] offline = true` is **not** set there: offline is passed per command so the one fetch can run). So `kit.json` needs no `--workspace` (MN:171), and `builds.json` `code` gets `"crates"` added beside `"{copies}"` (a data edit for the orchestrator, MN:133; run `build-kit.test.mjs` after it). Reason: AD-1 virtual root; landing-check's default is the copy's top (R1 §6); one fewer data edit.

## P9-2. Crate set: AD-3 plus four domain crates (decision rows for MODULE-MAP)

AD-3's 26 crates stay. Added (AD-3: "a new crate needs a decision row in MODULE-MAP.md"), each layer 1, pure, sans-IO:
- `md-workflow`: checklist templates and versions, schedules (DAILY/WEEKLY/MONTHLY), instances, the forward-only wizard state, errands and their transition table, waivers, pending-review items (WF-16..WF-29, WF-38, WF-39). Reason: 37 WF rows fit no AD-3 crate; one writer per bounded context.
- `md-consent`: notice texts (versioned, hashed, English + Urdu), the granular hash-chained consent log with its ordering guard, monitoring-clause contract record, under-18 refusal, self-export and household export shapes, retention deadlines as data (PRV-001..029 where not owned elsewhere). Reason: privacy rows otherwise spread over md-identity and adapters.
- `md-traffic`: alert relevance to a car's corridor (H3 cells), dedupe, expiry, owner-side wording, fleet per-edge speed aggregation (TRAF-001..005). **At risk** (P37-1, S2): built on its default path only, our own fleet as the source.
- Hours and duty rules go to `md-attendance` (WF-01..WF-15 duty events, rule sets, hours, classify_day, leave); evidence-gap report and the needs-attention digest (WF-30..WF-34) to `md-flags`; WF-35 hand-over to `md-ledger`.
- Mapping defaults for the R1 table: MOV → `md-location`/`md-attendance`/`md-maps`; INT → `md-integrity`/`md-identity`/`md-records`; FUEL → `md-fuel`; FACE/LT → `md-face`; PAY and G (money, ledger, chain) → `md-ledger` (G-17..G-21 chain → `md-records`); RWD → `md-rewards`; PROF → `md-identity` (PROF-004 call/WhatsApp → `md-core` command + `Telephony` port); WATCH → `md-notify`; FIND → `md-maps` (bearing, distance, parked fix) + `md-relay` (latest-value channel); DRIVE → `md-sensing`. A row whose logic fits no domain crate maps to `md-core` and is marked "orchestration" in the table.

Total 30 crates (md-types, 17 domain, md-core, 10 adapters, xtask).

## P9-3. The weekly driving score (OR-9)

`md-sensing` owns `DrivingEvent`, `TripDrivingSummary` **and** the weekly driving score, in its module `score`: a pure function of signed summaries. It is compiled into every build (one Android app serves both roles); only `md-core`'s employer-role and server use cases call it; the driver role never calls it (OR-1: evidence, not verdicts). An `xtask` test checks that no driver-role use case in `md-core` references `md_sensing::score`. Reason: one context owns the event types and the function over them; ADR-008 D6 says the score feeds neither pay nor rewards in R1, so `md-rewards` is the wrong owner.

## P9-4. The log form (open by OR-8; mine)

Both, layered, as ARCHITECTURE §6 already describes: (1) every record carries its author device's previous-record hash (P22's per-device chain: authorship continuity offline, gap detection per device); (2) the server appends every accepted record to a per-household append-only Merkle log (RFC 9162 hashing) and signs tree heads and time anchors (ADR-007 D4: ordering, consistency proofs, the employer and driver both checking the same history); (3) each envelope quotes the latest tree head its author has seen (OR-8). Owners: chain and envelope `md-records`; Merkle log hashing, inclusion and consistency proofs `md-records` (module `merkle`, pure); signing tree heads `md-server` through a `ServerSigner` port. Reason: the two forms answer different attacks (a device rewriting its own past vs the server forking a household's history), and the envelope already has both fields; choosing one would drop a guarantee another ADR relies on.

## P9-5. LiteRT (open; mine)

`md-face` holds the face-check flow and a `FaceMatcher` port (embedding in, score out). No LiteRT, ONNX Runtime or other native ML code is in the host build. The binding is a separate adapter crate `md-face-litert` (layer 3, `unsafe` FFI to the LiteRT C API, loads `rust-unsafe-ffi`), built only in the Android rows, which are gated on the user's install OK (S2 Q3 ruling). LiteRT is a second native library loaded by the shell beside `md-ffi`'s cdylib; its runtime counts inside the 40 MB base install, the ~15 MB model does not (downloaded after install, ADR-001 D10). Its share is **measured, not assigned**: the Android row `md-x-size` measures base install, LiteRT runtime and model (ADR-001 A1:225) and fails above 40 MB. Fallback if LiteRT's runtime does not fit: ONNX Runtime (OPEN-RISKS AS-6), behind the same port. Reason: keeps the host build free of native downloads; the port makes the binding a late, swappable decision.

## P9-6. arc42 scenarios (only where they change the build)

- Install size: the `md-x-size` Android row (above). Changes the build: yes (a failing check).
- Battery, sync latency, find-my-driver cadence: device and field measurements (DRIVE-005, WATCH-006, FIND-001); no cargo row; listed in the build plan's "evidence rows, not built by cargo".
- Cost per 10,000 users: one load test of `md-server` (ADR-004 D14), a later operations row `md-x-load`, not in the host build.
- Host build only: the `md-ledger` parity test (phone feature set vs server feature set, AD-10) is a full-suite item.

## P9-7. Contracts that land first (ORCHESTRATION §9 L204)

Four serial contract units, then everything else in parallel:
1. `md-skeleton` (kind build-invariant): root `Cargo.toml` with every member and **every external dependency** in `[workspace.dependencies]` (P9-9), every crate folder with its **complete** `Cargo.toml` (all dependencies it will ever need in R1, `workspace = true`), `lib.rs` with **every module pre-declared** (one empty file per module, header comment naming its owning unit), `rust-toolchain.toml`, `clippy.toml`, `[workspace.lints]` (`unsafe_code = "forbid"`, overridden in `md-ffi`, `md-store-sqlite`, `md-face-litert`), `[profile.dev] debug = "line-tables-only"`, `[profile.release]` per ADR-001 D9; **all of `md-types`** (ids, `Money`, time, geometry newtypes; small and needed by all); `xtask` with the invariant tests (ARCHITECTURE §8 items marked [test]; dependency direction; no serde/anyhow in domain crates; no `aws-lc-sys`/`openssl-sys` in `Cargo.lock`; P9-3's score check; every module file owned by exactly one unit). It runs `cargo generate-lockfile` and `cargo fetch` **once**, after the user's OK (download list item D1). Everything afterwards is `--offline --locked`.
2. `md-c-records`: the envelope, canonical CBOR encoding (by hand on `minicbor`'s encoder, no serde), per-device chain, `merkle` module, the sealed `RecordKind` trait, **record-type tag ranges allocated per crate** (a table of ranges, so no crate ever edits another's tags), projection and upcaster traits.
3. `md-c-ports` (needs 2): every port trait with its error enum, in each owning crate's `ports.rs` (written only by this unit): the twelve shell traits mirrored as Rust traits in `md-core::ports` (bridged by `md-ffi`), `Store`, `MediaStore`, `PaymentRail`, `SignInChannel`, `FaceMatcher`, `ServerSigner`, `WakeChannel`, `Clock` (injectable: ~12 criteria need time passing, R3 §4). Plus one in-memory fake per port in each crate's `testkit` module (feature `testkit`, additive), so every later unit tests against fakes.
4. `md-c-wire` (needs 2; parallel with 3): `/v1` route list and DTO structs in `md-wire` (serde lives here only), problem+json error shape, **PostgreSQL migration numbers allocated per adapter area** (ranges, append-only within a range), SQLite schema version table.

Shared files and their rule (ORCHESTRATION §9 L203; UR-16 "different writers on the same file"): root `Cargo.toml` and `Cargo.lock` are written by `md-skeleton` only (a later unit that needs a dependency raises a `Hold` and the coordinator runs a dependency unit; `--locked` refuses anything else); each crate's `lib.rs` is fixed by the skeleton; MODULE-MAP.md one block per crate; record tags and migrations by pre-allocated range; `tests/it/main.rs` per crate lists one `mod` per test file, **sorted, one line per unit** (two units adding different lines merge as a union; kit-unit's exit 2 catches a collision, R1 §5). That is the proven form of several writers on one file: own copies, line-disjoint edits, serial landing through the check (archive\docs\harness\PARALLEL-AUDIT.md:7, MN:181).

## P9-8. Units (many small ones; one writer per module set)

Unit names start `md-` (builds.json prefix). Each unit owns named module files of one crate; its tests live in that crate's `tests/it/<unit-suffix>.rs`. Needs are code needs only (§9 build-ahead); every wave-3 unit needs only the contracts.

- Wave 0-2: `md-skeleton` → `md-c-records` → (`md-c-ports`, `md-c-wire`).
- Wave 3, domain (needs `md-c-ports`; 25 units): `md-records-log` (log, projections, upcasters), `md-identity-enrol` (passkey, invite/QR, new device, revocation), `md-identity-roles` (households, roles, delegates, driver profile PROF), `md-integrity`, `md-attendance-duty` (duty, presence, geofence, stops), `md-attendance-hours` (rule sets, hours, classify_day, leave), `md-location` (cleaning, compression, sealed chunks), `md-maps-pack` (road pack and place-index readers), `md-maps-match` (HMM matcher, bounded A*, speed limits, distance, bearing, parked fix), `md-fuel`, `md-face`, `md-flags-engine`, `md-flags-evidence` (evidence-gap report, digest, citations kept), `md-ledger-book` (two-sided money, advances, loans, G ledger rules), `md-ledger-pay` (the pay function, final pay, rounding rule), `md-rewards`, `md-notify-outbox`, `md-notify-watchdog`, `md-sync`, `md-sensing-detect` (alignment, harsh events, speeding), `md-sensing-score` (trip summary, weekly score), `md-workflow-checklists` (templates, schedules, instances, wizard), `md-workflow-errands` (errands, transitions, waivers, pending review), `md-consent`, `md-traffic` (Hold-free, marked at risk).
- Wave 3, adapters (needs `md-c-ports` and `md-c-wire`; 8 units): `md-store-sqlite`, `md-store-pg`, `md-wire-codec` (hand conversions; needs `md-c-records` only, uses domain types through ports' signatures), `md-relay`, `md-push`, `md-archive`, `md-mapbuild` (OSM PBF to road pack and place index; Planetiler basemap is an operations row), `md-server-edge` (axum edge stack, auth, RLS tenant setting, jobs table).
- Wave 4 (code needs on the domain crates they orchestrate): `md-core-driver` (driver-role use cases), `md-core-employer` (employer-role use cases incl. flags, pay, score), `md-core-session` (`Core`, `Session`, `Store` objects, effects, transactions).
- Wave 5: `md-ffi` (needs all three core units), `md-server-api` (route handlers; needs `md-core-employer`, `md-store-pg`, `md-server-edge`, `md-relay`, `md-push`, `md-archive`).
- End: `md-suite` (kind run, phase A): the full suite (P9-11).
- Gated later rows (Hold `all-android` until the user's install OK, S2 Q3): `md-x-android-lib` (cargo-ndk build of `md-ffi` for arm64-v8a, armeabi-v7a, x86_64), `md-face-litert`, `md-x-size` (base install, LiteRT, model; 16 KB alignment `llvm-objdump`/`zipalign`), `md-x-load` (server load test, operations).

Total: 4 contract + 33 wave-3 + 3 + 2 + 1 = **43 host units**, 4 gated.

Row fields (merge note §6 L142 format): `unit`, `phase` "B" (builders; "A" for `md-suite`), `kind` (`build-invariant` for `md-skeleton`, `md-c-records`, `md-c-ports`, `md-records-log`, `md-identity-enrol`, `md-integrity`, `md-ledger-pay`; `build` otherwise; `run` for `md-suite`), `model` "sonnet" for every row (`md-suite` is a judged run, so Sonnet too), `needs`, `expected_M`, `limit_M`, `skills`, `lane`, plus extra fields the gates ignore: `owns` (module files), `tests` (R1 ids → test functions `<area>_<nnn>` in `tests/it/<suffix>.rs`), `basis`.

Skills letters (ORCHESTRATION §13; R ownership, M error-handling, P async, C type-design, S security-audit, W unsafe-ffi): contracts `C,M`; domain units `C,M` (new domain types and error types); units taking untrusted input (`md-identity-enrol`, `md-integrity`, `md-records-log`, `md-wire-codec`, `md-server-edge`, `md-server-api`, `md-sync`) add `S`; async adapters (`md-store-pg`, `md-relay`, `md-push`, `md-archive`, `md-server-edge`, `md-server-api`) `P,M` (+`S` as above); `md-store-sqlite` `M,W` (its `unsafe` statement); `md-ffi` `M,W,S`; `md-face-litert` `W,M`; `R` is never in a row (loaded only on a borrow error, ORCHESTRATION §13: the builder may read it then; unit-gate checks only the start prompt). `md-suite`: none.

Lanes: `contract` (4), `domain` (25), `adapter` (8), `core` (3), `top` (2), `suite` (1), `android` (4).

## P9-9. The one fetch: crate list (versions from the crates.io sparse index, read 2026-12-05 20:37 PST by `curl` of `index.crates.io`, newest non-yanked stable)

Declared in root `[workspace.dependencies]` as `"<major.minor>"` requirements; `Cargo.lock` pins exact versions once. `default-features = false` everywhere unless a feature list is given; the skeleton unit sets features and proves the lock has no `aws-lc-sys` or `openssl-sys` (xtask test).

| Crate | Version | Used by | Notes |
|---|---|---|---|
| thiserror | 2.0.21 | all lib crates | error structs/enums (AD-5) |
| anyhow | 1.0.105 | md-server, xtask | top level only |
| p256 (ecdsa) | 0.14.0 | md-records, md-identity, md-push | device signatures, APNs ES256 |
| ecdsa | 0.17.0 | md-records | with p256 |
| ed25519-dalek | 3.0.0 | md-records, md-server | tree-head key |
| sha2 | 0.11.3 | md-records, md-ledger, md-consent | |
| minicbor | 2.3.1 | md-records, md-wire | canonical CBOR by hand, no derive |
| serde (derive) | 1.0.229 | md-wire, md-server, md-ffi, xtask | never in domain crates |
| serde_json | 1.0.154 | md-wire, md-server, xtask | |
| jiff | 1.1.0 | md-wire, md-server | ISO dates at the edge only |
| h3o | 0.11.1 | md-traffic, md-mapbuild | H3 res 8 corridors |
| rusqlite (bundled) | 0.43.0 | md-store-sqlite | test asserts SQLite ≥ 3.51.3 (A2:62); a lower bundled version is a value placeholder raised to the orchestrator |
| tokio | 1.54.1 | adapters, md-server | never in md-core or domain (ADR-001) |
| tokio-util | 0.7.20 | md-server | CancellationToken, TaskTracker |
| tokio-postgres | 0.7.19 | md-store-pg | no sqlx: no macros needing a live DB |
| deadpool-postgres | 0.15.0 | md-store-pg | in-process pool (A4 R1) |
| postgres-types | 0.2.15 | md-store-pg | |
| axum (ws) | 0.8.9 | md-server-*, md-relay | TLS ends at the reverse proxy |
| tower | 0.5.3 | md-server | edge stack |
| tower-http | 0.7.1 | md-server | timeout, body limit, trace |
| tracing | 0.1.44 | md-core, adapters | facade only in md-core |
| tracing-subscriber | 0.3.23 | md-server | |
| reqwest (rustls, no aws-lc) | 0.13.5 | md-push, md-archive | features chosen by the skeleton so the lock has no aws-lc-sys |
| rustls | 0.23.48 | via reqwest | ring provider |
| rsa | 0.10.0 | md-push | FCM service-account JWT (RS256) |
| base64 | 0.23.1 | md-push, md-wire | |
| hex | 0.4.3 | md-records, md-wire | |
| aes-gcm | 0.11.1 | md-archive | per-object encryption (ADR-007 D7) |
| zeroize | 1.9.2 | md-archive, md-identity | |
| getrandom | 0.4.3 | adapters only | domain crates take randomness through ports |
| bytes | 1.12.2 | adapters | |
| futures-util | 0.3.34 | md-relay, md-server | |
| uniffi | 0.33.0 | md-ffi; xtask (bindgen feature) | one pinned version (ADR-001 D2); check 128-bit integer support (A1:281) in `md-ffi`'s first test |
| osmpbf | 0.3.8 | md-mapbuild | |
| proptest | 1.12.0 | dev: md-ledger, md-records, md-maps | |
| insta | 1.49.0 | dev: domain crates | snapshots checked in; no cargo-insta needed |
| tokio-tungstenite | 0.30.0 | dev: md-relay, md-server | localhost only |
| http-body-util | 0.1.5 | dev: md-server | oneshot tests |
| cargo_metadata | 0.23.1 | xtask | dependency-direction test |

The index read `rand_core 0.1.1` as newest, which is wrong for its ordering; `rand_core` is not declared directly (it comes through p256/getrandom). All MSRVs ≤ 1.89, below the 1.100.0 toolchain.

## P9-10. Tests from the acceptance criteria

Every R1 row (292) gets one test function named after its id (`mov_009`, `int_05`, `g_17`) in the owning unit's `tests/it/<suffix>.rs`; the criterion sentence is its doc comment. A row with two owners gets its test in the unit that computes the result; the other crate tests only its part. Device, field and Play criteria (R3 §4: DRIVE-001/005, FACE-05/14/15, WATCH-006, FIND-001/002, MOV-004/005/019/039/040, PRV-021, INT-14 "release APK") get a host test of their logic part with fixtures (labelled-drive, image-pair and network-capture fixtures are files under `crates/<crate>/tests/fixtures/`; where a fixture set does not exist yet the test is `#[ignore = "fixture: <name> pending (evidence row)"]`, counted and listed, never silent) and an entry in the build plan's evidence list. Time-passing criteria use the injectable `Clock` port. Red lines RL-01..RL-27 each get one invariant test (in `xtask` where structural, e.g. RL-16 "no analytics SDK" = a `Cargo.lock` scan; else in the owning crate). Slow tests are gated by `MD_SLOW=1`, PostgreSQL tests by `MD_PG_URL`.

## P9-11. Full suite and the landing check

- Each landing: `tools\landing-check.mjs` as placed (touched crates; clippy `-D warnings` + `cargo test`, `--offline --locked`, MN §8). The first landing (`md-skeleton`) touches the root, so it runs the whole workspace; MN §9 item 5 (plant a clippy lint, see it fail) is done once in `md-skeleton`'s copy before the first `land`.
- Full suite (ORCHESTRATION §8 L197: before work starts on a newly landed dependency, i.e. after waves 0-2 and after wave 4, and at the end): `node tools\landing-check.mjs --all` through `kit-queue`, then `MD_SLOW=1 MD_PG_URL=<docker postgres> cargo test --workspace --offline --locked` (ignored fixture tests stay ignored and their count is reported), then `cargo test -p md-ledger --features phone` vs `--features server` parity, then `cargo build -p md-server --release --offline --locked`. Run by `md-suite` (kind run, Sonnet judged) on the merged `build` tip; a failing end suite is a fault, not a flake, unless it passes alone (ORCHESTRATION §8 L196).

## P9-12. BUILD-STATE.md, WIDTHS.md (staged, not placed)

- `.harness\BUILD-STATE.md` form (MN §6 L126, L139-140; R1 §1): line 1 `Session <coordinator 8 hex>, kind orchestrate`; `Cap <n> M tokens` (P9-13); `Meter line 95 %`; a units table (unit, agent id, started, landed exit, target size GB); `Hold md-x-android-lib, md-face-litert, md-x-size, md-x-load: android and operations rows wait for the user's install OK (download list item D3), 4 rows`; the coordinator's `Session` line is the **last** Session line (floor-gate binds the last one). Builders are helpers of the coordinator, so no other Session line is needed.
- Proposed `.harness\WIDTHS.md` (staged under `docs\plan\staged\build\`; count-gate reads the live file at once, so it is placed only when the build starts): `width "build*: Rust md-*" 8: 8 unit copies x about 5 GB targets = 40 GB of 199 GB free; raise after wave 3 measures target size` and `width "*: Rust md-server*" 2: two server units, heavy tokio/axum targets`. Cargo commands of builders go through `kit-queue --dir .harness\lane-cargo` (4 slots, ORCHESTRATION §4 L104), so 8 writers share 4 compile slots; HE ran at most 2 gated builders at once (archive\docs\harness\PARALLEL-AUDIT.md:124) and up to 21 units (archive\docs\harness\PARALLEL-AUDIT.md:7). Disk floor: the coordinator deletes `C:\my-driver-work\target-<unit>` after each landing and holds starts while C: has under 40 GB free.

## P9-13. Price (tokens; every step; bases)

No measured record of a Sonnet Rust-crate builder exists (LR Q8). Nearest measured basis: r57-0173, an Opus builder unit with all its helpers, 32.3 M, which included successors, helper fan-out and fix rounds; a single Sonnet builder with no helpers and no review is taken as **expected 4 M, limit 10 M** per unit (10.0 M is the Sonnet test-builder limit, ORCHESTRATION §5 L128). Contract units and `md-ledger-pay`, `md-core-*`, `md-ffi`, `md-server-api`: expected 6 M, limit 12 M. `md-suite`: expected 1.4 M (run, hc1-0110), limit 2.6 M. **Wave 0-2 measures the real figure** and the coordinator re-prices the rest from it before wave 3 (ORCHESTRATION §5 L115).

| Step | Count | Expected | Limit |
|---|---|---|---|
| Contract units | 4 | 24 M | 48 M |
| Wave-3 units | 33 | 132 M | 330 M |
| Core, top units | 5 | 30 M | 60 M |
| Suite runs (3: after wave 2, after wave 4, end) | 3 | 4.2 M | 7.8 M |
| Fetch and setup runs (Haiku run) | 2 | 0.8 M | 2.0 M |
| Repair units for failed landings (HE: 22 of 108 checked landings failed, R1 §8; assume 20 %) | 9 | 36 M | 90 M |
| Coordinator (Sonnet session; build root about 0.24 M a call, r57-0173; about 8 calls per unit) | 1 | 85 M | — |
| Total | | **about 311 M** | |

Note: wave 3 is 33 units x 4 M = 132 M. Proposed cap for the build: **350 M tokens** (expected plus about 13 %), with a checkpoint after wave 2. HE's note "coordination cost about as much as the building" (MN:173) puts the risk above this; the cap stops and asks. Meter: 79 % weekly at 20:36; stop line 95 %; how many tokens a weekly percent holds is not measured here (C20), so the user decides whether the build starts before the 2026-12-10 reset.

## P9-14. One install and download list for the user

| # | Item | Gates | When |
|---|---|---|---|
| D1 | One `cargo generate-lockfile` + `cargo fetch` of P9-9's crates and their dependencies (crates.io, a few hundred crates, tens of MB) | every unit (`--offline --locked` from then on) | before `md-skeleton` lands |
| D2 | Docker Desktop started by the user, plus one pull of the `postgres:17` image (or a native PostgreSQL 17 install) | `md-store-pg` integration tests and the full suite's PostgreSQL part; nothing else waits | before `md-store-pg` lands (its tests are gated by `MD_PG_URL` until then) |
| D3 | `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`; Android NDK r28 or later (with SDK command-line tools and platform-tools/adb); `cargo install cargo-ndk` | the four gated Android/operations rows; no host unit | after the host build |
| D4 | LiteRT C API prebuilt for Android, with its model | `md-face-litert`, `md-x-size` | with D3 |
| D5 | Java 17 and Gradle; Planetiler and the `pmtiles` CLI | the Android shell (UI work, parked) and the basemap build job | later |
| D6 | Optional: cargo-nextest (faster full suite), cargo-deny with its advisory database (licence and advisory check, P36 L36:86), cargo-mutants (stronger check, ORCHESTRATION §7 L175) | nothing required; each would add a check | the user's choice |
| — | iOS (`aarch64-apple-ios`, XCFramework) | needs a Mac (ADR-001 A1:134); out of scope on this PC | — |

## P9-15. Small fixes for a helper (S2)

`docs\architecture\adr\ADR-002-local-first-data.md` lines 16, 94, 97: "UR-3" for face photos → "UR-4" (DEFINITION §1.2; OR-11). ADR-004 R-16: add "superseded by OR-7" to its "P09 task" wording. One journal line in each file.

## Deliverables and who writes them (successor briefs Sonnet helpers; nothing below is decided by them)

1. `docs\architecture\MODULE-MAP.md`: one block per crate (P9-2, AD-3, ARCHITECTURE §3) with owner unit(s), module files, ports, invariants; the decision rows for `md-workflow`, `md-consent`, `md-traffic`, `md-face-litert`; the R1 id table (292 rows: id → crate(s) → unit → test function), from DEFINITION §3 by P9-2's defaults. Split over 2-3 read/write helpers by area, then one helper merges.
2. `docs\plan\BUILD-PLAN.md`: P9-1, P9-7..P9-14 written up for the coordinator, pointing at ORCHESTRATION and MN, not paraphrasing them.
3. `.harness\build-plan\md-*.json` (47 rows; gates stay dormant while `.harness\BUILD-STATE.md` does not exist, R1 §1), with `tests` lists from deliverable 1.
4. Staged: `docs\plan\staged\build\BUILD-STATE.md`, `WIDTHS.md`, `builds.json` (with `"crates"` in `code`) and a merge note for the orchestrator (C3 style).
5. P9-15 fixes.

DONE (decision record) 2026-12-05 20:39:50 PST (clock read before writing; record written after)
