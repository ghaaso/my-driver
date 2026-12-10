# P59-read-defplan (read helper output)

Files read: ORCHESTRATION.md in full (read gate required it), DEFINITION.md:55-111 (§1.2 and the §1.5 table that follows it), BUILD-PLAN.md in full, md-x-server-pg.json in full.
Extra ranges read: none. §1.2 cross-references no AI/OCR ruling. A grep of DEFINITION.md for OCR gave lines 105, 327, 468, 704 (quoted in part 4, not read beyond the grep line). Statements are verified-in-file, no verdicts.
Not found anywhere in these files: any ruling on a "home PC", GPU, local models, C++, or an external-AI-API ban. Those exist only in the user's memory notes, not in these files.

## 1. DEFINITION §1.2 rulings (docs\product\DEFINITION.md:59-89)
Star = touches AI/ML, OCR, local models, server PC, hosting, data on phones, languages, costs, no external APIs.
- :61 UR-1 ★ — "phone's own location services ... allowed; every Google Maps cloud API ... is not" (no cloud API; on-phone sensing)
- :62 UR-2 — without a licensed custodian R1 only records payouts made through an outside rail
- :63 UR-3 — no legal deduction floor; employer sets it
- :64 UR-4 ★ — face-check evidence photos deleted 30 days after the flag closes (data; face check)
- :65 UR-5 — failed face check goes to the employer as a flag
- :66 UR-6 — league not in R1; room kept
- :67 UR-7 — driver may not pause location on duty
- :68 UR-8 ★ — "long-term storage goes on a separate, own, cheap-storage server" (hosting)
- :69 UR-9 ★ — no privacy limits, everyone consents; except face photos deleted 30 days; "raw signed fixes kept"
- :70 UR-10 — every flag goes to employer; pay cut only on employer confirmation
- :71 UR-11 — P08 decides minor proposals itself
- :72 UR-12 — no review of this deliverable; commit nothing
- :73 UR-13 ★ — "All coding runs on Sonnet at medium or high effort" (process/cost)
- :74 UR-14 — no payments partner in R1; app records bank/wallet payments
- :75 UR-15 ★ — "Our server may fetch Google's public revoked-keys list daily" (the server may fetch public data)
- :76 UR-16 ★ — maximum parallel building; different writers on same file where proven safe (process)
- :77 UR-17 — save-point commit and kit-unit commits on a `build` branch allowed
- :78 UR-18 ★ — payments without a gateway; employer sends transfer receipt (photo or PDF) into the app; app records payment (data: photo/PDF upload; no OCR stated)
- :79 UR-19 — advances and loans ledger per driver; final pay computed automatically
- :80 UR-20 ★ — onboarding asks for photos, NIC, driving licence and a selfie (images stored; see OA-10)
- :81 UR-21 ★ — "Owner first ... features are simple, specific, and a convenience the owner cannot get elsewhere"
- :82 UR-22 ★ — driving performance from "the phone's sensors" (on-phone sensing)
- :83 UR-23 ★ — owner notifications as a watchdog; "R1's smartness is decided within UR-21 and the small-server cost line" (cost, server)
- :84 UR-24 ★ — traffic alerts; "no Google Maps cloud API (UR-1); public sources fetched by our server allowed (as UR-15)"
- :85 UR-25 — find my driver, live from driver's phone location
- :86 UR-26 — one-tap call/WhatsApp through the phone's own apps
- :87 UR-27 — driver profiles as a network: not in R1
- :88 UR-28 — passkey sign-up, invite code/QR, no SMS in R1
- :89 UR-29 ★ — planning team builds nothing; teammate builds from this repo alone "with Claude Code under this repo's setup" (build process; note the memory file says the teammate is now out, not in these files)

Related rulings right after §1.2 (DEFINITION.md:99-110, section 1.5):
- :107 OA-9 ★ — "server archive is R1 ... photos upload to our storage ... records and photos stay 90 days on the phone and long term on the server"
- :108 OA-10 ★ — selfies, face-check photos, onboarding documents "stored on our server and the employer can see them"
- :110 OA-12 ★ — "Play Integrity is not used anywhere"; hardware key attestation plus Google's revoked-keys list (UR-15)
- :105 OA-7 — "X3-3 (receipt reading) ... later"
- :106 OA-8 ★ — offline maps; map matching, small offline place index R1
- :109 OA-11 — GPS every 1 s on duty; weekly driving score (a pure function in md-sensing)

AI/OCR rows (grep hits, DEFINITION.md):
- :327 FUEL-020 — "reads the pump display, receipt and odometer by on-device OCR." status "later"
- :468 PAY-045 — "Receipt reading: amount and date pre-filled ... by on-device OCR shared with FUEL-020." later
- :704 — "No on-device OCR of pumps or receipts ... (FUEL-020, PAY-045 ... FACE-19, FACE-18: later) ... The app does not read receipts either (PAY-032)."

## 2. BUILD-PLAN (docs\plan\BUILD-PLAN.md)
Row format (:66): `unit`, `phase` ("B" builders, "A" for `md-suite`), `kind`, `model` ("sonnet" every row), `needs`, `expected_M`, `limit_M`, `skills`, `lane`, plus fields gates ignore: `owns`, `tests` (R1 ids to test functions `<area>_<nnn>` in `tests/it/<suffix>.rs`), `basis`. Row format source: merge note §6 (:65).
- Kinds (:68): `build-invariant` for md-skeleton, md-c-records, md-c-ports, md-records-log, md-identity-enrol, md-integrity, md-ledger-pay; `build` for other builders; `run` for md-suite.
- Skill letters (:69): R ownership, M error-handling, P async, C type-design, S security-audit, W unsafe-ffi; async adapters `P,M`; `md-store-sqlite` `M,W`; `md-face-litert` `W,M`; `md-ffi` `M,W,S`; R never in a row; md-suite none.
- Rows with no R1 id (12) name their own `<area>_inv_<nnn>` tests in `tests.ids` and a `tests.file` (:70); list in MODULE-MAP.md section 5. Gated tests (`MD_ANDROID=1`, `MD_SLOW=1`, `MD_PG_URL`) are `#[ignore]` with a reason and counted (:70).
- Lanes (:71): contract 4, domain 25, adapter 8, core 3, top 2, suite 1, android 4.
- Waves (:34-45): 0 md-skeleton (needs user OK for D1); 1 md-c-records; 2 md-c-ports + md-c-wire parallel; checkpoint (full suite, meter, re-price); 3 = 25 domain + 8 adapter units, all parallel (need contracts; adapters also md-c-wire); 4 md-core-driver/employer/session; suite after wave 4; 5 md-ffi, md-server-api (needs md-core-employer, md-store-pg, md-server-edge, md-relay, md-push, md-archive); end md-suite (kind run, Sonnet judged); held: md-x-android-lib, md-face-litert, md-x-size, md-x-load until user's install OK (D3, D4).
- Totals (:62): 4 contract + 33 wave-3 + 3 wave-4 + 2 wave-5 + 1 suite = 43 host units; 4 gated; 47 rows. 30 crates (:11).
- Widths (:85-90): at most 20 helpers at once; proposed `.harness\WIDTHS.md` `width "build*: Rust md-*" 8` (about 5 GB targets each, about 40 GB) and `width "*: Rust md-server*" 2`; hold new starts under 40 GB free. Cargo via `kit-queue --dir .harness\lane-cargo`, at most 4 slots. Widths are proposals, not measured.
- Cargo (:9, :49, :90, :94): offline passed per command, not set in `.cargo\config.toml`; one `cargo generate-lockfile` + `cargo fetch` after D1, then `--offline --locked` always; target folders outside repo and any synced folder, default `C:\my-driver-work\target-<unit>`, set `LANDING_TARGET` and kit.json `copies_dir`; coordinator deletes a unit's target after landing; no kit-unit verb removes landed copies.
- Landing (:92-96): each landing runs `tools\landing-check.mjs` (touched crates; clippy `-D warnings` and `cargo test`, `--offline --locked`; merge note §8); first landing (md-skeleton) runs the whole workspace; plant a clippy lint once in skeleton copy and see the check fail before first `land` (merge note §9 item 5). Shared files (:73-83): root Cargo.toml/Cargo.lock by md-skeleton only (a later dependency need raises a `Hold` and a dependency unit runs; `--locked` refuses otherwise); lib.rs fixed by skeleton; ports.rs only by md-c-ports; MODULE-MAP one block per crate; tags/migrations pre-allocated ranges; `tests/it/main.rs` one `mod` per file, union merge, kit-unit exit 2 catches collision; every module file owned by exactly one unit (xtask test). "kit-unit" "own copies, line-disjoint edits, serial landing through the check" (:75). kit-queue: ORCH:105 heavy commands queue, 4 slots.
- Full suite (:95): `node tools\landing-check.mjs --all` through kit-queue; then `MD_SLOW=1 MD_PG_URL=<docker postgres> cargo test --workspace --offline --locked`; `cargo test -p md-ledger --features phone` vs `--features server`; `cargo build -p md-server --release --offline --locked`. Run after waves 0-2, after wave 4, end.
- Tests (:96): each of 292 R1 rows gets one test function named after its id; red lines RL-01..27 one invariant test each; device/field criteria get fixtures or `#[ignore = "fixture: <name> pending (evidence row)"]`; `Clock` port for time.
- Price (:100-113): Sonnet builder expected 4 M, limit 10 M; contract, md-ledger-pay, md-core-*, md-ffi, md-server-api expected 6 M, limit 12 M; md-suite 1.4 M / 2.6 M. Totals: contract 24/48 M; wave-3 (33) 132/330; core+top (5) 30/60; suite runs 4.2/7.8; fetch/setup 0.8/2.0; repairs (9) 36/90; coordinator 85 M; about 311 M. Proposed cap 350 M tokens (user's to agree); checkpoint after waves 0-2; meter stop line 95 %. Basis: "No measured record of a Sonnet Rust-crate builder exists"; nearest r57-0173 32.3 M Opus unit.
- Download list (:127-135): D1 cargo lockfile + fetch of listed crates (before md-skeleton lands); D2 Docker Desktop started by the user + `postgres:17` image or native PostgreSQL 17 (gates md-store-pg integration tests and full-suite PG part); D3 rustup Android targets, Android NDK r28+, SDK tools/adb, cargo-ndk (gates 4 gated rows, after host build); D4 LiteRT C API prebuilt for Android with its model (gates md-face-litert, md-x-size, with D3); D5 Java 17, Gradle, Planetiler, `pmtiles` CLI (later); D6 optional cargo-nextest, cargo-deny, cargo-mutants (user's choice); none: iOS. "Nothing below is downloaded without the user's word" (:125).
- Fetch list (:139-160) includes tokio 1.54.1, tokio-postgres 0.7.19, deadpool-postgres 0.15.0, axum 0.8.9, tower 0.5.3, reqwest 0.13.5 (rustls, no aws-lc), uniffi 0.33.0, rusqlite bundled 0.43.0; no AI/ML/inference crate (no onnx, candle, image) is listed. md-server uses tokio/axum/tower/tower-http/anyhow/serde/tracing-subscriber/ed25519-dalek.
- Server/PG/AI mentions: md-server-edge "axum edge stack, auth, RLS tenant setting, jobs table" (:60); md-store-pg async adapter (:60, :69); md-archive, md-push, md-relay adapters (:60); two server units width (:88); "No native ML code is in the host build" (:26 LiteRT: md-face holds flow and `FaceMatcher` port; Android row `md-x-size` fails above 40 MB; fallback ONNX Runtime behind the same port, OPEN-RISKS AS-6); `md-load` at MD_SLOW; PG test gate `MD_PG_URL` (:70, :95).
- Non-Rust (:18, :26, :69, :131-135): md-face-litert is the only FFI/C-binding crate ("LiteRT C API binding, `unsafe` FFI, layer 3", built only in gated Android rows); `unsafe_code = "forbid"` workspace lint, overridden in md-ffi, md-store-sqlite, md-face-litert (:49). Nothing in BUILD-PLAN mentions C++ by name, a GPU, or CUDA.
- Hand-off (:179-187): staged files placed by the orchestrator at build start in merge-note §4 order; BUILD-STATE.md (`Session <8 hex>, kind orchestrate`, `Cap <n> M tokens`, `Meter line 95 %`, units table, Hold line) placed last, arms unit-gate and floor-gate; WIDTHS read at once by count-gate; `builds.json` `code` entry `crates` refuses writing helpers naming `crates`.

## 3. Unit row md-x-server-pg.json (.harness\build-plan\md-x-server-pg.json)
- :2 unit = "md-x-server-pg"; :3 phase = "B"; :4 kind = "build-invariant"; :5 model = "sonnet"
- :6-8 needs = ["md-server-api"]
- :9 expected_M = 7; :10 limit_M = 15; :36 basis = "r57-0173"
- :11-15 skills = P, M, S; :16 lane = "top"
- :17-23 owns (5 entries, text not file paths):
  1. md-server's in-memory state (crates/md-server/src/routes.rs `State_`, `shortcut:` comment lines 5-7) moves to PostgreSQL via md-store-pg: accepted records and each household's acceptance order, last upload times, push tokens, outbox notices and acks; chunks stay (md-x-server-archive owns them)
  2. PostgreSQL implementation of md-server's `Directory` trait: devices (household, role, public key, revoked flag), car ownership, bearer tokens stored as SHA-256 hashes, constant-time compare; `Directory` and handlers become async; no `block_on` inside Tokio
  3. md-store-pg additions only: paged list operation on `PgStore` returning a household's records in acceptance order after a position; md-records `Store` port unchanged
  4. new tables are migrations in md-store-pg's range (raise `used` in crates/md-wire/src/pg_migrations.rs); each new table ENABLE + FORCE ROW LEVEL SECURITY with the `household_isolation` policy pattern (crates/md-store-pg/src/rls.rs:38-47); server queries run as the non-owner role md-x-server-rls set up
  5. existing md-server tests adjusted only where they built `Api` with in-memory state
- :24-35 tests: crate "md-server"; file "crates/md-server/tests/it/x_server_pg.rs"; ids server_pg_inv_001..005; ids_source: parent session decision 2026-12-07 "on the user's 'Yes, add them' (/Users/eash/my-driver-work/NIGHT-DECISIONS.md)", from md-server-api's hand-back gap and ADR-004 D5. 001 records uploaded via router returned by pull in same order from a new `Api` over the same DB; 002 two households, pull never returns other's; 003 push token, queued notice and ack survive restart; 004 revoked device's token refused after restart; 005 tokens table holds only hashes. All are PostgreSQL tests: `#[ignore]` with `MD_PG_URL` from `.harness/md-driver-pg.env`; builder quotes its `--include-ignored` run in the hand-back.
- Fields absent from this row compared with the BUILD-PLAN field list: none missing (row has unit, phase, kind, model, needs, expected_M, limit_M, skills, lane, owns, tests, basis). `owns` here holds prose describing changes, not file lists; it names files only inside the prose. The row is a later addition (names md-x-server-archive, md-x-server-rls, dated 2026-12-07; not among the 47 rows of BUILD-PLAN).

## 4. Non-Rust components: build, test, land (what these files say)
- Only one non-Rust-adjacent item: LiteRT C API for Android (BUILD-PLAN:18, :26, :132). It is built through `md-face-litert` (Rust crate with `unsafe` FFI, skills W,M), only in the gated Android rows, held until the user's install OK (D3 + D4) (:45, :171). Tested by `md-x-size`: measures base install, LiteRT runtime and model, fails above 40 MB (:26); landed in lane `android` (:71).
- No file here says how a C++ process, a model file served by the backend, or a GPU would be built, tested or landed. No wave, crate, download item, test gate or cost row exists for them. D1-D6 contain no GPU driver, CUDA, inference runtime for server or model download.
- Existing hooks for gated tests: `MD_ANDROID=1`, `MD_SLOW=1`, `MD_PG_URL` env gates with `#[ignore]` (BUILD-PLAN:70) are the only pattern for tests needing outside resources; a heavy-test queue of 4 slots (ORCH:105); a session never starts or reconfigures infrastructure the user owns such as Docker (ORCH:226); an app restart kills processes a session launched, so long-lived services are started outside a session (ORCH:218); no download without the user's word (ORCH:239, BUILD-PLAN:125); only Rust skills exist, none for C++ or GPU (ORCH:248-266); ORCH:96 unsafe-ffi skill applies to `unsafe`/`extern` diffs.
- ORCH:298 failure row: "Rust: clippy loops, disk, cargo lock, unapproved downloads ... one target dir per unit outside OneDrive, `--offline --locked`, no download without the user's word".
- Process rules from ORCHESTRATION that bind any P59 plan: C19 BLOCKED (:35), no review sessions (:36), all coding on Sonnet medium/high (:37), every brief has `Deliverable:` and a token limit line with a record-id basis (:115, :140-144), measured costs table (:118-127: Sonnet builder one small script 0.20 M r58-0104; research collect/read/run/extract 3.2/1.8/1.4/0.83 M hc1-0110).

DONE Thu Dec 10 04:37:53 PST 2026
