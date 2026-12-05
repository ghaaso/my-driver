# P09 learning record: architecture and build plan (step 1, learning only)

Session kind analyse, Opus high. Step 1 started 2026-12-05 about 20:25 PST. **Nothing is decided here**; step 2 comes from the orchestrator.

Short names: OD = `docs\orchestration\ORCHESTRATION.md`; MN = `docs\plan\staged\build-kit\merge-note.md`; P36 = `.harness\P36-STATE.md`; D = `docs\product\DEFINITION.md`. Helper digests (Sonnet `lean-read`, started together after a meter reading of 35 % 5-hour / 78 % weekly): R1 = `.harness\units\P09-r1-machinery.md` (build machinery), R2 = `.harness\units\P09-r2-design.md` (ADR-001..008, P36/P38 learning records), R3 = `.harness\units\P09-r3-definition.md` (DEFINITION, PRINCIPLES, OPEN-RISKS). Facts from a digest are cited `R<n> §x` and carry the digest's own `path:line` quote; facts I read myself cite the file directly. Marks: [file] read in this run; [cmd] verified by command on this PC 20:30; [inferred] my own reasoning or Rust/Cargo knowledge, not fetched in this run (no web search was made).

## Step table (resume journal)

| Step | State |
|---|---|
| Read OD in full | done |
| Read brief, MN, P36 | done; the brief file is a stub (see Q1) |
| Tool facts on this PC | done 20:30 [cmd] |
| R1, R2, R3 digests | done 20:32-20:33 (all end with DONE) |
| This record | done |

## 1. What I learned

### 1.1 The rules that shape a build plan (OD, read in full)

1. No review or refute sessions; correctness comes from tests, clippy `-D warnings`, the landing check on the merged result and live checks. OD:36 "Correctness comes from checks: tests, clippy `-D warnings`, the landing check on the merged result". So the plan's test units are the only quality gate: each R1 acceptance criterion must become a check that runs.
2. All coding on Sonnet, medium or high; builds in parallel. OD:37, OD:75-76. Build rows therefore carry `"model": "sonnet"`, kind `build` or `build-invariant`.
3. Width: at most 20 helpers at once, helpers of helpers counted. OD:103. Heavy test commands through a queue of at most 4 slots. OD:104. No middle helper (a helper never starts helpers). OD:105. Never `isolation: "worktree"` for a helper. OD:109. A unit is started once, by one parent; its agent id goes into the parent's state file in the same call. OD:108.
4. Every brief: `Deliverable:` first, `token limit N M (expected about E M, basis <record id>)`, E from a measured role. OD:114-115, OD:143. Measured roles: Sonnet builder of one small script 0.20 M (r58-0104), Opus builder unit with all its helpers 32.3 M (r57-0173); Sonnet test builder limit 10.0 M. OD:121, OD:125, OD:128. Plans by guess ran 1.8-3.8x low. OD:115.
5. Tests: split long test files and run them side by side (596 s → 120.4 s). OD:183. A full suite runs only before work starts on a newly landed dependency and at the end; a faulty merge is undone. OD:197. Check on the merged result. OD:195. A check is shown failing once before it is trusted. OD:193. Flaky = fails under load, passes alone. OD:196. Builders spent 4-10 % of their time in tests. OD:182. A done claim is not evidence (7 of 20 units contradicted later; a passing check alone caught about 1 of 92). OD:175.
6. Parallel writers: two writers never edit the same file at the same time; each gets its own copy and lands one at a time through the check, which undoes a failing landing. OD:202. Each line of work owns named files; shared files are named with their rule (own block; append-only; sorted so a rebase is a union). OD:203. Contracts between lines fixed in advance. OD:204. Build-ahead classes code / value / operations / evidence; only *code* stops a build. OD:205. No undeclared splits. OD:206. Who lands is the user's (C2). OD:207.
7. Processes: shell calls under 240 s, longer work in the background with a log. OD:213. An app restart kills every process a session launched; long-lived services (Docker) are started outside a session or by the user. OD:217. A session never starts or reconfigures infrastructure the user owns. OD:225. Keep-awake before each wave. OD:222.
8. Rust row of the failure table: "clippy loops, disk, cargo lock, unapproved downloads" → "clippy `-D warnings`, one target dir per unit outside OneDrive, `--offline --locked`, no download without the user's word"; clippy PROVEN, rest UNPROVEN. OD:297. No install or download without the user's word. OD:238.
9. Skills: a brief names the SKILL.md paths its session loads and says it loads no others. OD:252. Row `skills` letters map R M P C S W to the six skills (MN:110).

### 1.2 The build machinery (pointed at, not paraphrased)

- Row format: MN §6 L142. Gate behaviour: MN §6 L131-140 (unit-gate U1-U4, U6; floor-gate). Landing check and kit config: MN §8 L171-173. Placement order and what is not created yet: MN §3 L52-56. Live checks still owed: MN §9 L181-182 (items 4, 5: the throwaway build and the planted clippy lint are "for the first Rust build wave").
- Exact parsing (R1 §1-§7, from the gate code): every `Session <8 hex>` line of `.harness\BUILD-STATE.md` is held by unit-gate (`unit-gate.mjs:196`) but floor-gate binds only the LAST one (`floor-gate.mjs:126`); `Hold <unit|all>: <reason with a digit>` (`floor-gate.mjs:310-311`). Row fields read: `kind`, `model`, `needs`, `phase`, `limit_M`, `skills`, `lane`, `on_finding`; `expected_M` is read by no gate (R1 §2). Unit-gate accepts a hand-back for a need only when the needed row is not phase B; floor-gate accepts one for any need (`unit-gate.mjs:506` vs `floor-gate.mjs:199`). Lanes meet `.harness\WIDTHS.md` lines `width "<pattern>" <n>: <reason ≥12 chars with a digit>`; a malformed width line refuses every start (`count-gate.mjs:31-36, 374`).
- Start form of a unit helper: description `<kind>: Rust md-<name>`; phase B prompt needs a `Deliverable:` line naming `C:/my-driver-work/units/<unit>`, exactly the row's skills, and a `limit` line equal to `limit_M` within 0.051 (`unit-gate.mjs:630-657`, R1 §7). Fanout-gate also wants the meter read in an earlier message and a basis record id present in `.harness\journal\basis.jsonl` (MN:123-124).
- Landing check: `git diff --name-only HEAD^1 HEAD` → touched crates; a changed root `Cargo.toml`, `Cargo.lock`, `rust-toolchain`, `.cargo/` or clippy config means the whole workspace; runs `cargo clippy … --all-targets --offline --locked -- -D warnings` then `cargo test … --offline --locked` with `CARGO_TARGET_DIR=C:/my-driver-work/target-landing`, 4 jobs (`tools/landing-check.mjs:31, 80-84, 137`, R1 §6). It has never run on cargo (MN:171). `--workspace` must be added to `kit.json` if the workspace is a subfolder (MN:171); `builds.json` `code` must name the workspace folder (MN:133).
- kit-unit exit codes: 0 landed, 1 check failed (undone), 2 textual conflict, 4 recheck failed, 5 no result, 6 nothing to merge, 64 usage / another landing running, 70 internal; gates count 0 and 6 as landed (R1 §4, quoting `pa-rustkit.md:112`). `start` branches `u/<name>` from the `build` tip into `C:/my-driver-work/units/<name>`; the first `start` makes `build` from HEAD (MN:56). No verb removes landed copies (MN:173).
- Not created yet [cmd]: `C:\my-driver-work\`, `.harness\BUILD-STATE.md`, `.harness\build-plan\`, `.harness\build-handback\`, `.harness\WIDTHS.md`, branch `build` (R1 §9).

### 1.3 Evidence for "proven safe and fast" parallel writing (UR-16)

- HE's Rust move: 196 landings through `kit-unit`; 89 of 112 units reached a passing landing; median 16.9 min start to landing; up to 21 units at once; 45 pieces in about 2.5 h (lb7-0117, measured). `docs\harness\PARALLEL-AUDIT.md:7`.
- Same run: at most 2 gated cargo builders at once against 7 planned; one target folder 16 GB; release builds 2-4 min; incremental 25-30 s (lb7-0119). `PARALLEL-AUDIT.md:124-127`. Coordination "cost about as much as the building". MN:173.
- Conflicts: "86 passed, 22 failed their check and were undone, 7 conflicts (6 on the one shared targets.json)" (R1 §8, quoting `harness-inventory.md:541`). A single shared data file edited by many units was the conflict source.
- What "different writers on the same file" means mechanically [inferred from MN:181 and git]: two units may edit the same file in their own copies; `git merge --no-ff` at landing unions edits on different lines and stops the second unit with exit 2 when lines overlap. So same-file writing is safe (never silently wrong) but costs a redo when lines collide; the sorted/append-only/own-block rules of OD:203 keep edits on different lines.
- UR-16 as recorded: D:76 "Maximum parallel building: the architecture split is optimised for parallelism, with different writers on the same file where proven safe." The orchestrator's message quotes the user's words. A grep of `docs\product\work\P37\amendment.md` for "parallel", "writer" and "optimi" found nothing [cmd], so the verbatim text is not where the brief says (Q11).
- The records lb7-0117 and lb7-0119 are **not** in `.harness\journal\basis.jsonl` (18 ids there, none `lb7-`; [cmd]); no record measures a Sonnet Rust-crate builder.

### 1.4 The design as it stands (P36 decision record, read in full)

- AD-1 flat virtual workspace `members = ["crates/*"]`, `resolver = "3"`, `workspace.dependencies/package/lints`, `unsafe_code = "forbid"` except FFI and SQLite adapter, `xtask` crate. P36:9.
- AD-2 four layers (L0 `md-types`, L1 sans-IO domain crates, L2 `md-core`, L3 adapters); domain crates compiled into phone library and server. P36:13-19.
- AD-3 crate set: 14 domain crates (`md-records`, `md-identity`, `md-integrity`, `md-attendance`, `md-location`, `md-maps`, `md-fuel`, `md-face`, `md-flags`, `md-ledger`, `md-rewards`, `md-notify`, `md-sync`, `md-sensing`), `md-core`, 9 adapters (`md-wire`, `md-store-sqlite`, `md-ffi`, `md-server`, `md-store-pg`, `md-relay`, `md-push`, `md-archive`, `md-mapbuild`), plus `md-types` and `xtask` = 26 crates. P36:23-51. "Further splits inside a crate are allowed. New crates need a decision row in MODULE-MAP.md." P36:53.
- AD-4 three API boundaries; no serde on domain types. P36:56-63. AD-5 errors. P36:65-73. AD-6 types (Money integer PKR minor units; typestate for flags and payments). P36:76-83. AD-7 one record envelope, upcasters, idempotent apply, blobs outside the log. P36:85-93. AD-8 conflict rulings (sealed chunk wire unit; employer-only money writer; every party recomputes final pay). P36:95-103.
- AD-9 parallel building: "Contracts land first, in one small wave: `md-types`, every port trait, the `md-records` envelope and `md-wire` schemas. Then every other crate is owned by one writer"; shared files: root `Cargo.toml` (sorted), MODULE-MAP.md (one block per crate), migration list (append-only). P36:105-110.
- AD-10 tests by layer: domain `check` helpers, fixtures, snapshots, given/when/then; `md-ledger` property and exhaustive small-case tests plus a phone/server parity test; real SQLite and real PostgreSQL for store adapters; slow tests gated by an environment variable; no test uses the network; architecture invariants as `#[test]` in `xtask`. P36:112-118. AD-11 additive features, `phone` / `server`. P36:120.
- ARC-01..14 requirements in outline. P36:131-144.

### 1.5 Build-relevant facts from the ADRs (R2)

- All of ADR-001..008 end with DONE lines (20:13-20:29); ADR-009 and ADR-010 exist with DONE lines (20:30) and were not read in step 1 (R2 §0). ARCHITECTURE.md and MODULE-MAP.md do not exist yet [cmd, `ls docs\architecture` at 20:29].
- No ADR names a crate version or feature flag; UniFFI is "one pinned version" (R2 §1, A1:67). rusqlite/libsql "not studied" (A2:155); SQLite must be ≥ 3.51.3 (A2:62). Server: tokio, axum, tower layers, tokio-util (A4:84, A4:106). No Tokio in the core (A1:87). Signatures P-256 (device), Ed25519 (server), SHA-256, deterministic CBOR (A7:62, A7:139).
- Targets: Android arm64-v8a, armeabi-v7a, x86_64 emulator via cargo-ndk, NDK r28+ for 16 KB pages (A1:116-117); iOS `aarch64-apple-ios` + simulator staticlib into an XCFramework, which needs macOS (A1:119, A1:134, OR-7 A1:217); release profile `lto`, `codegen-units=1`, `strip`, opt-level by measurement, `panic` unwind (A1:120-121); server a Linux VM with hermetic `--locked` builds (A4:84, A4:106).
- Second native library: LiteRT C API for face matching, ~15 MB model downloaded after install; binding open, "P09 chooses the binding (ONNX Runtime fallback)" (A1:224; OPEN-RISKS AS-6, R3 §7).
- Tasks the ADRs hand to P09 (R2 §7): one location-upload form (A4:194; P36 AD-8 already rules the sealed chunk); one record and log byte form across ADR-002/007 (A7:259; P36 AD-7 rules the union envelope); measure base install, face model, map tiles (A1:225); whether UniFFI carries a 128-bit integer (A1:281); 16 KB alignment check in CI (A1:117); re-map NTF rows (A5:172); hosting options (A4:179-180).
- Map build needs Planetiler (a JVM tool) and the `pmtiles` CLI and a daily network pull (A3:80, A3:83) — not Rust and not buildable offline.

### 1.6 Test units from the definition (R3)

- D now has 1,143 lines and ends `DONE 2026-12-05 17:18 (P08); amended by P37 2026-12-05 20:15` (D:1142), but UR-28 (D:88, about 20:20) postdates the stamp; no pass-2 marker exists (R3 §0).
- 356 requirement rows, 292 R1, every R1 row with exactly one acceptance criterion in column 5 of its §3 row; D's own Counts table (D:655: 338 / 275) is stale (R3 §0, §3). Example: D:219 MOV-009 "Staying within 100 m for 5 minutes writes one stop record; leaving at 4 minutes writes none."
- Per area R1 counts: MOV 48, INT 29, FUEL 28, FACE 18, WF 37, PAY 37, RWD 15, PRV 19, G 29, PROF 8, DRIVE 5, WATCH 8, TRAF 5, FIND 6 (R3 §3).
- Criteria that a host `cargo test` cannot settle (R3 §4): reference-phone measurements (DRIVE-001, DRIVE-005, FACE-05, FACE-14, FACE-15, WATCH-006, FIND-001/002); Android OS behaviour (MOV-004/005/006/007/008/019/039/040, notifications); network-capture checks (~14 ids, some build-time dependency-list checks: FACE-04, PRV-010, WATCH-005); relay/archive/PostgreSQL (MOV-035, MOV-036, INT-09, PAY-021, PRV-001 …); injectable clock (~12 ids, 15 min to 91 days); camera (FUEL-001, PROF-001 …). R3 notes its list is a keyword read and may miss rows.
- Red lines RL-01..RL-27 each carry a "How it is checked" sentence (PRINCIPLES:34-62) — candidates for invariant tests (e.g. RL-26 "all consumers use the one flag engine", RL-16 no analytics SDK).
- OPEN-RISKS P37-1 is top severity and "blocks building TRAF until settled" (no public traffic source) (O:30); O:5 "a top-severity open risk blocks the phase that touches its area until settled".

### 1.7 This PC [cmd, 20:30]

- rustc / cargo 1.100.0, host `x86_64-pc-windows-msvc`; installed targets only `x86_64-pc-windows-msvc` and `wasm32-unknown-unknown` (no Android, no iOS targets); clippy, rustfmt, cargo-tauri, wasm-bindgen present; no `~/.cargo/config*`; `CARGO_HOME` default.
- The cargo cache holds 430 `.crate` files (e.g. `serde 1.0.229`, `tokio 1.54.1`, `serde_json 1.0.154`) but none of uniffi, rusqlite, axum, sqlx, ciborium, proptest, insta, ring, rustls — so the first fetch needs the network.
- Docker client present but the daemon was **not running** ("failed to connect to the docker API … dockerDesktopLinuxEngine"). No Java, no Android SDK folder.
- Disk C: 931 G, 199 G free (79 % used); 24 processors.

### 1.8 Rust/Cargo practice for many parallel writers [inferred; not fetched in this run]

1. `Cargo.lock` is one file for the whole workspace and `--locked` refuses any change to it. Any unit that adds a dependency changes it (a whole-workspace landing per `landing-check.mjs:31`, and a likely exit-2 conflict with another unit doing the same). A unit building `--offline` also cannot fetch a new crate. So every external dependency of every crate must be declared (root `workspace.dependencies` plus each member's `[dependencies]`) before the one `cargo fetch`, and units edit only `src/`, `tests/`, `benches/` of their own crate.
2. The lockfile is made by `cargo generate-lockfile` (or the first build), which needs the registry index: the "one fetch" is really lockfile generation plus `cargo fetch`. `cargo fetch` without `--target` downloads for every platform in the lock (Android/iOS-only deps included), so later `--offline` builds for any target work if the target's std is installed.
3. `members = ["crates/*"]` means a new crate needs no root edit, but `--locked` still fails if its manifest names a dependency not in the lock; so creating all 26 crate skeletons with full manifests in the first (contract) wave keeps the root and the lock fixed for the rest of the build.
4. Inside one crate, `lib.rs` `mod` declarations are a shared file; pre-declaring every module (empty files) at skeleton time lets several units own different module files of one crate (UR-16's "different writers on the same file" then reduces to different files plus a fixed `lib.rs`).
5. One target dir per unit means every unit compiles its dependency closure from scratch; a sans-IO domain crate with few deps is cheap, adapters with tokio/axum/sqlx/uniffi are dear. With 199 GB free, 16 GB per target (HE) would allow about 12 at once; dev-profile `debug = "line-tables-only"` (or 0) shrinks targets a lot. Landed copies are never removed by kit-unit (MN:173), so disk cleanup must be planned.
6. Each file in `tests/` is its own test binary (a link each); one `tests/it/main.rs` per crate with modules is the usual fast form. `kit.json` `test_files` is `**/tests/*.rs` (R1 §5), so the test-file layout interacts with `check_one`.
7. Build scripts that reach the network or need tools break `--offline` or the PC: `sqlx::query!` macros need a live database or `.sqlx` offline data; `aws-lc-rs` (rustls's default provider) needs CMake/NASM on Windows; `rusqlite` with `bundled` compiles SQLite C with MSVC (present) and fixes the SQLite version in the lock (relevant to "≥ 3.51.3", A2:62). Choices to check in step 2, not facts proven here.
8. Without nextest, `cargo test` runs test binaries one after another and tests inside a binary in parallel; slow tests gated by env var (AD-10) keep landing checks short.
9. Android cross-builds of crates with C code (rusqlite bundled) need the NDK's clang; pure-Rust crates need only `rustup target add`. iOS needs macOS. Host-only tests on Windows exercise all Rust logic; the shells and device criteria are outside cargo.

## 2. Questions this raises (for step 2; none blocks step 1)

- **Q1. Brief file.** `docs\plan\briefs\P09-architecture.md:1-3` says "SUPERSEDED, do not start … Replaced by: P36". I followed the orchestrator's message as the brief. Step 2's message should carry the full problem, since no brief file holds it.
- **Q2. The one download.** One `cargo fetch` (and lockfile generation) is a download; so is `rustup target add` for Android targets and any NDK. OD:238, OD:297 need the user's word. Which does the user approve, and who runs it (a Haiku `run` session) and when?
- **Q3. Scope of the R1 build on this PC.** Android libraries need NDK + targets (missing); iOS XCFramework needs macOS (A1:134); Planetiler needs Java; shells need Gradle/Xcode. Is the R1 build plan the Rust workspace built and tested on the Windows host only, with cross-builds, shells and device criteria as later or separate rows (build-ahead class *operations/evidence*, OD:205)?
- **Q4. PostgreSQL tests.** AD-10 wants real PostgreSQL (P36:115); Docker's daemon was not running and a session may not start it (OD:217, OD:225); psql is missing. Does the user start Docker Desktop for a pinned postgres image (itself a download), or are `md-store-pg` integration tests gated by env var and run only at the end?
- **Q5. Where the workspace lives.** Repo root vs a subfolder decides `kit.json` `--workspace` and `builds.json` `code` (MN:133, MN:171) — both data edits the orchestrator places. ADR-009/ARCHITECTURE.md may already fix it.
- **Q6. Commits.** kit-unit's first `start` makes `build` from HEAD (MN:56). HEAD is `e62c91a`; the architecture docs and every learning record are uncommitted, so unit copies would not contain them. UR-17 (D:77) allows save-point and kit-unit commits on `build`. Does the user want a save-point commit before the first `start`, and is the skeleton/contract wave itself a kit-unit unit landing on `build`?
- **Q7. Who is named in BUILD-STATE.md** (MN:140): a separate Sonnet build coordinator, whose `Session` line must be LAST for floor-gate, with a `Cap` line copied in for fanout-gate. What cap does the user set for the product build?
- **Q8. Cost basis.** No Sonnet Rust-crate builder record exists in `.harness\journal\basis.jsonl`; the closest are r58-0104 (0.20 M, small script) and r57-0173 (32.3 M, Opus unit). lb7-0117/0119 are not in the journal. Rows need `limit_M` and a citable basis; should the plan price units on r57-0173 scaled, and is adding lb7 records to the journal (a data edit) wanted?
- **Q9. Width.** HE ran up to 21 units at once but at most 2 gated cargo builders (PARALLEL-AUDIT.md:7, :124); queue 4 slots (OD:104); disk allows about 12 targets of 16 GB. The plan needs `.harness\WIDTHS.md` lane widths from these, not a preference (OD:239).
- **Q10. Unit grain.** AD-3 gives one writer per crate (26 crates) but allows splits inside a crate (P36:53). UR-16 asks for maximum parallelism: big crates (md-ledger, md-sync, md-core, md-server, md-maps) could split into module-file units with a fixed `lib.rs`. How fine is right is a step-2 decision; HE's 16.9-min median unit is the only timing evidence.
- **Q11. UR-16 verbatim.** The orchestrator's message says the stakeholder's words are in `docs\product\work\P37\amendment.md`; a grep found no "parallel" or "writer" there. D:76 holds a paraphrase. Where is the verbatim text?
- **Q12. Definition state.** D's DONE stamp (20:15) predates UR-28 (20:20) and its Counts table is stale (338/275 vs 292 R1 rows by script). Step 2 needs the final pass-2 file with a DONE line after its last edit.
- **Q13. Blocked areas.** P37-1 (top severity) blocks building TRAF (O:30, O:5): TRAF rows should carry a `Hold` or be left out until it is settled.
- **Q14. Missing tools that matter.** nextest (faster suites), cargo-deny/cargo-audit (P36 L36:86 hygiene; advisory DB is a download), cargo-mutants (OD:175 "a stronger check … mutations"). All are downloads (OD:238). Which, if any, does the user want for the end-of-build full suite?
- **Q15. Face matching binding.** LiteRT C API vs ONNX Runtime (AS-6) is a native dependency with its own download and `unsafe` FFI; it may be a *value/evidence* build-ahead item (port only in R1 host build).

## 3. Not done in step 1

- ADR-009, ADR-010, ARCHITECTURE.md, MODULE-MAP.md and the definition's pass 2 were not read (step 2 inputs; ADR-009/010 already carry DONE lines).
- No skill loaded; nothing installed, downloaded, run beyond read-only commands; nothing committed.

LEARNING DONE 2026-12-05 20:34:51 PST
