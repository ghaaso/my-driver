# My Driver: integration plan (owner UI to backend, VM test)

Session P45 (eb20e782, kind analyse, Opus high), 2026-12-08; continued by P45b (b9e0b7d7, kind analyse, Opus high), 2026-12-08. **Status: complete (DONE line in §15). Section 0 is wave 1; §8-§14 are the rest, and they replace §5, §6 and §7.** The user's rulings of 2026-12-08 (teammate does nothing further; builders start at once; multi-user VM simulation) widen the scope. Sections 1-7 below stand as the owner-UI wiring part, amended where section 0 says so. Builders: Sonnet, medium or high, through the build kit. No review sessions (ORCHESTRATION §1 decision 10).

**Sources.** Four Sonnet lean-read results, read in full by the lead: `.harness\units\P45-int-server.md` (S), `P45-int-core.md` (K), `P45-int-ui.md` (U), `P45-int-adr.md` (A). Cited as `S§2` etc.; each holds the `path:line` evidence. The lead's own checks are marked *lead*. Hosting is P46's (`docs\ops\HOME-HOSTING.md`); this plan only names "the Linux environment P46 defines" (its test distro `mydriver-test`, HOME-HOSTING §3).

## 0. First wave (start here)

Everything the orchestrator needs to start wave 1 is in this section and in the coordinator's brief `.harness\briefs\P45b-coordinator.md`. It amends §3.1, §4 and §5 where it says so.

### 0.0 The user's ruling of 2026-12-08 about 23:10: phone apps are the product

The user's words (they outrank this plan): "Yes, I will approve, but yeah, building inside WSL, if that is better, then build it there, download the dependencies, etc. And what do you mean by a small Rust program on the owner's own computer plays the part of the owner's phone? I mean, like all the owner should have to do is download the app on his phone. The driver downloads their app on the phone, and the handshake process, everything as defined in the demo video we make, it progresses onward smoothly. No extra load or setup nonsense technical stuff on the owner or the driver. You have to automate it to that extent."

So the product is phone apps with the server address built in (`mydriver.cc`, the permanent tunnel). What ADR-001 fixes: Android: **one Android app for both roles**, the user picks driver or owner at sign-up (ADR-001:138), a Kotlin + Jetpack Compose shell over the Rust core through UniFFI (ADR-001:61-67), "No WebView" (ADR-001:145); the shell owns the bytes (`NetTransport`: OkHttp), the core owns the protocol, and a Rust HTTP/TLS stack inside the core is rejected (ADR-001:79-82); keys in the Android Keystore (ADR-007:101); owner sign-up by passkey through Credential Manager, driver joins by an invite code or QR shown on the owner's phone (ADR-007:93-97). The Android app, its Rust library (cargo-ndk) and the Android emulator can all be built and run on this PC.

**Android only (the user, 2026-12-08 22:50):** "fuck the iphone app for now focus intensely on the andriod apps". The iPhone app is parked by the user; this plan builds, sizes and prices nothing for it. The pairing (handshake) flow is taken from the user's demo video as written up by session P48 in `docs\design\DEMO-VIDEO-FLOW.md`; until that file has its DONE line, its details are a "value" entry condition (ORCHESTRATION §9): no wave-1 unit depends on them. Where the existing HTML owner UI meets "No WebView", and the full Android line, are in "Everything that is left" (later in this plan); wave 1 is chosen so that nothing it builds is lost on the phone path.

**The eight `md-x-int-*` rows against the phone path:**

| Row | On the phone path | Change |
|---|---|---|
| `md-x-int-skel` | reused: md-owner and md-client are compiled into the phone library | **re-scoped now** (wave 1): md-client goes through md-core's own `NetTransport` and `SecureKeyStore` ports (no Rust HTTP stack, ADR-001:79-82); the HTTP transport and the file key store move to the test vehicle (K6 and K8 below) |
| `md-x-int-ui-bridge` | reused: the same pages, the same K1/K2 answers, reached through the phone shell's native interface | **re-scoped now** (wave 1): two transports, the phone's `MDNative` interface (K9) and the test vehicle's XHR; at risk only if the user rejects the WebView deviation (later section) |
| `md-x-int-owner-core` | reused as is (the owner's read models and commands run in the phone core) | none |
| `md-x-int-views-day` | reused as is | none |
| `md-x-int-views-money` | reused as is | none |
| `md-x-int-client` | reused (protocol, sync step, SQLite store) | re-scoped in the rest of this plan: over the ports, synchronous; `md-driver-sim` moves to md-owner-host |
| `md-x-int-host` | **test-only**: the test vehicle for the VM checks and the multi-user simulation (also holds `ReqwestTransport`, `FileKeyStore`, `md-driver-sim`, `md-loadsim`); never shipped | re-scoped in the rest of this plan |
| `md-x-int-vm-scripts` | test-only | re-scoped in the rest of this plan (emulator checks, `mydriver-test` ports, simulation run) |

### 0.1 Where units edit, build and run their landing check: this Windows PC

**W1 (decided by P45b, on the evidence below; the user approved WSL "if that is better"): builders edit, build and run their landing check on Windows**, in copies under `C:\my-driver-work\units\` (the landing copy `C:\my-driver-work\units\_landing`), with Windows cargo, after a small first unit, `md-x-int-wingate`, makes the workspace check pass on Windows. **WSL is where the server runs and where the Unix-bound checks run**: md-server, PostgreSQL, the PostgreSQL tests and the two unix-only test modules (check C1), the VM checks and the multi-user simulation, all in the environment the orchestrator's run session is creating now (record `docs\ops\WSL-ENV-RECORD.md`, from HOME-HOSTING §2-§3; not planned again here). Why WSL is not better for the builders: the build kit is Windows programs (`.harness\bin\kit-unit.exe`, `kit-queue.exe`) working on git worktrees of this Windows checkout; builder helpers run their shell on Windows in this checkout; a WSL cargo would read the copies over `/mnt/c` (the slow cross-system file share) or need a second clone that `kit-unit` cannot land; and the phone line's Android toolchain and emulator run on Windows anyway (the emulator uses the Windows hypervisor). Why Windows works: the evidence below shows only three unix-only places. Evidence (*lead*, 2026-12-08, verified-by-command unless marked):
- The only unix-only code in `crates\` (grep for `os::unix|signal::unix|cfg(unix)|cfg(target_os|std::os::fd|libc::`): `crates\md-server\src\main.rs:36` — `use tokio::signal::unix::{SignalKind, signal};`; `crates\md-server\tests\it\x_ops_scripts.rs:70` — `std::os::unix::fs::PermissionsExt::from_mode(0o600)`; `crates\md-server\tests\it\x_server_metrics.rs:10` — `os::unix::fs::PermissionsExt,`. The two test modules also run `sh`, `psql` and `pg_dump` (`x_ops_scripts.rs:20`, `:74`); `x_server_metrics` uses `x_ops_scripts::{Dir, Pg, ...}` (`x_server_metrics.rs:31`), and no other module imports either. Gating these two `mod` lines with `#[cfg(unix)]` keeps them on Linux, where check C1 runs them with PostgreSQL.
- `crates\md-server\tests\it\x_load.rs:170` runs `ps` but returns `None` when it cannot (`.ok()?`): no change needed.
- The pinned toolchain is installed here: `cargo 1.100.0`, `rustc 1.100.0`, and `rust-toolchain.toml` pins `1.100.0` with clippy.
- At 22:42 WSL had one distro, `docker-desktop` (`wsl -l -v`); the Ubuntu environment is being made now by the orchestrator's run session. The teammate built on macOS (`.harness\kit.json` `copies_dir` = `/Users/eash/...`), which is why the server code assumes Unix.
- **Fallback (only on wingate's evidence):** if wingate finds a Windows test failure that is not a unix-only API, `sh`, `psql` or `pg_dump`, it changes nothing for it and reports it; the coordinator stops with `BLOCKED: W1 fallback needed`. Then the landing check's cargo runs in the WSL distro of `docs\ops\WSL-ENV-RECORD.md` (name it `<distro>`): `LANDING_CHECK_CARGO=["wsl","-d","<distro>","--","cargo"]`, `WSLENV=CARGO_TARGET_DIR:CARGO_BUILD_JOBS:CARGO_NET_OFFLINE`, `LANDING_TARGET` a Linux path such as `/home/<user>/target-landing` (`tools\landing-check.mjs:59` passes the target as `CARGO_TARGET_DIR`; `wsl` starts in the Windows folder's `/mnt/c` path), and builders call cargo the same way; edits stay in the Windows copies. This route is *inferred*, not run.

**W2: every copy is checked out with LF line endings.** Git here has `core.autocrlf=true` from `C:/Program Files/Git/etc/gitconfig` and the repo has no `.gitattributes`; the index is LF and the work tree CRLF (`git ls-files --eol`: `i/lf w/crlf` for `crates\md-ffi\src\lib.rs`, `surface.snap`, `md-server\src\main.rs`). `crates\md-ffi\tests\it\ffi.rs:78-79` builds its text with `"\n"` and compares it with `include_str!("surface.snap")`, so it fails on a CRLF checkout (*inferred* from the code), on Windows or under WSL alike; shell scripts for Linux break the same way. Fix: setup step S0 commits a `.gitattributes` with `* text=auto eol=lf` on `build` **before the first `kit-unit start`**; copies made after it check out LF. No landing copy exists yet (`git worktree list` shows only the main checkout), so `C:\my-driver-work\units\_landing` is made LF at the first landing. The main OneDrive checkout keeps its CRLF files; nothing builds there.

**W3: copies outside OneDrive.** `.harness\kit.json` `copies_dir` is `/Users/eash/my-driver-work/units` (the teammate's Mac); S0 sets it to `C:/my-driver-work/units` (`C:\my-driver-work` exists, outside OneDrive; 76 GB free at 22:33). Each builder's target folder is `C:\my-driver-work\target-<unit>`; the landing target is the default `C:\Users\User\my-driver-work\target-landing` (outside OneDrive; `landing-check.mjs` refuses a OneDrive path). A unit's target folder is deleted once it has landed.

**W4: who starts what.** The orchestrator starts **one session**, the coordinator (`build: integration coordinator`, Sonnet, high, brief `.harness\briefs\P45b-coordinator.md`). It does S0 (check D1 resolved, write `.gitattributes`, set `copies_dir`, commit those plus the rows and this plan on `build`), then runs `kit-unit start` and starts the three builders below as `lean-build` helpers, and lands them in order. P45b goes on with the rest of this plan meanwhile; later waves come to the coordinator by the orchestrator's message after the DONE line.

### 0.2 The units of wave 1 (they start together)

Every builder: kind `build`, model **Sonnet** (passed explicitly), helper type `lean-build`, description `build: <unit>`; prompt starts `Deliverable: C:/my-driver-work/units/<unit>/`, carries the limit line below and a `Skills:` line naming exactly its row's letters; cargo only through `.harness\bin\kit-queue.exe`, `--offline --locked`, clippy `-D warnings`; hands back in `C:/my-driver-work/units/<unit>/HANDBACK.md` with a DONE line last; never addresses the user.

| Unit (row file) | Effort | Token limit line (basis) | Skills: SKILL.md path, section (and no other) | Owns | The one check | Lands |
|---|---|---|---|---|---|---|
| `md-x-int-wingate` (`.harness\build-plan\md-x-int-wingate.json`, new) | high | `token limit 3 M (expected about 1.5 M, basis r57-0173)` — Sonnet runner/extractor in a build, 0.4-1.1 M, plus a three-place edit | P: `.claude\skills\rust-async-concurrency\SKILL.md`, whole (the SIGTERM listener is async code) | `crates\md-server\src\main.rs` (the signal block only: unix select under `#[cfg(unix)]`, `ctrl_c` alone under `#[cfg(not(unix))]`); `crates\md-server\tests\it\main.rs` (`#[cfg(unix)]` on `mod x_ops_scripts;` and `mod x_server_metrics;`); the fewest `cfg` attributes in `crates\md-server\tests\it\*.rs` that `-D warnings` then needs | in its copy: `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` then `cargo test --workspace --offline --locked` (replaces §5's C0) | first |
| `md-x-int-skel` (`.harness\build-plan\md-x-int-skel.json`, amended twice) | high | `token limit 4 M (expected about 2 M, basis r58-0104)` | C: `.claude\skills\rust-type-design\SKILL.md`, whole; M: `.claude\skills\rust-error-handling\SKILL.md`, whole | `crates\md-client\` (K6 stubs: `Device` generic over md-core's `NetTransport` and `SecureKeyStore`, synchronous, K8 envelope types; no reqwest, tokio or TLS crate), `crates\md-owner\` (K6 stubs), `crates\md-owner-host\` (the test vehicle: stubs of `FileKeyStore`, `ReqwestTransport` and three binaries `md-owner-host`, `md-driver-sim`, `md-loadsim`), every `tests\it\main.rs` with all units' `mod` lines, `crates\md-storage\` (skeleton: lib, bin that prints `md-storage: not built` and exits 2, `tests\it\main.rs`), `crates\xtask\src\workspace.rs` (four names in `ADAPTERS`), `Cargo.lock` | `cargo clippy -p xtask -p md-client -p md-owner -p md-owner-host -p md-storage --all-targets --offline --locked -- -D warnings` and `cargo test` of the same five packages; `cargo tree -p md-client -e normal --offline` shows no reqwest, hyper, tokio or rustls; tests `int_skel_001-004` | after wingate (its landing changes `Cargo.lock`, so the landing check runs the whole workspace) |
| `md-x-int-ui-bridge` (`.harness\build-plan\md-x-int-ui-bridge.json`, amended) | medium | `token limit 2 M (expected about 1 M, basis r58-0104)` | none (no Rust): `Skills: none` | `prototype\owner-ui\data\ffi-live.js` (new: phone `MDNative` transport, K9, else XHR to the test vehicle), `prototype\owner-ui\index.html` (script choice), `prototype\owner-ui\js\shell.js` (hide the state switcher when live), `prototype\owner-ui\test\bridge.test.mjs` | `node prototype\owner-ui\test\bridge.test.mjs` (ids 001-005) | any time; the coordinator reruns the check in `_landing` after it lands (the landing check runs nothing for a non-Rust diff) |

All three units edit, build and check in their copy on Windows; the landing check runs in `C:\my-driver-work\units\_landing` on Windows. No two units own the same file. Amendments to §4 made here: `md-server\src\main.rs` moves from skel to wingate; skel also makes the `md-storage` skeleton (so `Cargo.lock` and `ADAPTERS` keep one writer); `md-driver-sim` moves from md-client to md-owner-host and the multi-user simulator becomes md-owner-host's third binary (`src\bin\md-loadsim.rs`), so md-client stays phone-clean and no simulator crate is needed; **`md-x-int-vm-scripts` leaves wave A** and starts at the DONE line, because its checks change in the rest of this plan (emulator checks, the `mydriver-test` ports, the storage service, the simulation run).

**Contracts amended for wave 1 (they replace K6 of §3.1; K8 and K9 are new):**
- **K6'** — `md_owner::{Replica, query, handle, CommandCtx, CmdResult}` as in §3.1. `md_client::{Device, ClientError, Notice}` with `Device<T: md_core::ports::NetTransport, K: md_core::ports::SecureKeyStore>` (`crates\md-core\src\ports.rs:163-175`) and `Device::{open, enrol_owner, enrol_driver, upload, pull, outbox, invite, get_json, post_json}`, all synchronous (the core is synchronous; the shell calls it off the main thread, ADR-001:86). md-client holds no HTTP, TLS or async runtime crate. In the test vehicle `md-owner-host`: `FileKeyStore` (P-256 key file) and `ReqwestTransport` (sends a K8 envelope over HTTP; for the test vehicle only).
- **K8 — the `NetTransport` request bytes.** md-core's port is "bytes out, bytes back" with no framing defined (`ports.rs:172-175`; `md-ffi\src\bridge.rs:119-121`). Fixed here: the request is UTF-8 JSON `{"method":"GET|POST|PUT|DELETE","path":"/v1/...","headers":{"Authorization":"...","Idempotency-Key":"...","App-Version":"...","Content-Type":"application/json"},"body":"<base64 or empty>"}`; the response is `{"status":<int>,"headers":{...},"body":"<base64>"}`. The path is always relative: the base URL is the shell's (built into the phone app as the `mydriver.cc` server; the test vehicle's `--server` flag), so neither the owner nor the driver ever types an address. Types `md_client::envelope::{NetRequest, NetResponse}`, made by skel.
- **K9 — the phone shell's interface to the pages.** The Android shell exposes `window.MDNative` with synchronous `query(viewId: string, paramsJson: string) -> string` and `handle(commandJson: string) -> string`, returning the K1 and K2 answers as JSON text. `ffi-live.js` uses it when present, else synchronous XHR to the test vehicle (K1/K2 routes).

**Sum of wave 1's limits:** builders 3 + 4 + 2 = **9 M** (expected 4.5 M); with the coordinator session's 6 M (expected 3 M, basis r57-0173), **15 M** (expected 7.5 M). Against the job cap, raised by the user to **150 M**, with P45 18.6 M, P46 10.1 M, P45b 12 M, the WSL run session P47 2.6 M and the demo-video session P48 10.1 M counted at full limits (53.4 M): 68.4 M after wave 1, 81.6 M left for the later waves (priced in the rest of this plan).

### 0.3 Installs and downloads of wave 1

- **D1 only:** `cargo fetch --locked` in the repo on Windows (crates.io, the project's own `Cargo.lock`, nothing else); the orchestrator runs it. Proof it is done: `cargo metadata --offline --locked --format-version 1` exits 0 (S0 step 1). The new crates use only workspace dependencies already enabled (§3 Dependency rule), so no wave-1 unit downloads anything.
- The Linux side (Ubuntu 24.04, PostgreSQL 17, the Rust toolchain, a clone of `build`, the fetch inside the distro, a build of md-server) is the orchestrator's run session, recorded in `docs\ops\WSL-ENV-RECORD.md`; wave 1 does not need it (it is used by check C1 and the VM checks, and by W1's fallback if taken).
- The phone line's installs (Android SDK, NDK, emulator image, JDK, cargo-ndk, rustup Android targets) are listed with the waves that need them, later in this plan; no wave-1 unit needs them.

### 0.4 Before the orchestrator starts the coordinator

1. D1 has finished with exit 0.
2. A usage-meter reading in a message before the start (no older than 26 minutes).
3. The start message authorises the coordinator's one setup commit S0 on `build` and the merges `kit-unit land` makes there; nothing is pushed.
4. Keep-awake on for the wave (ORCHESTRATION §10).

## 1. What is built, as found

**Server.** One binary, `crates\md-server\src\main.rs:12-45`: axum over plain TCP, no TLS (S§1); config only from `MD_*` environment, five required (`MD_DATABASE_URL`, `MD_SIGNING_KEY_FILE`, `MD_ARCHIVE_URL`, `MD_ARCHIVE_KEY_FILE`, `MD_LISTEN_ADDR`; `routes.rs:3796-3916`). PostgreSQL with row-level security, migrations as Rust constants run at start (S§7). 37 routes under `/v1` (table S§2): enrolment (`POST /v1/auth/nonce`, `/v1/enrol/owner` with a passkey assertion, `/v1/enrol/driver` with an `mdinv1.` invite code, `/v1/auth/refresh` signed by the device key; `routes.rs:1661-1819`), records (`POST/GET /v1/households/{h}/records`, upload any role for its own chain, pull owner only; `routes.rs:898, 935`), outbox notices, invites, pay-book, workflow, fuel-stations, consent, exports, media, live car fix and a WebSocket. JSON bodies; every record inside is canonical CBOR in base64 (`md-wire\src\dto.rs:1-4, 108`). Auth: bearer access token 15 min plus single-use refresh token; mutating calls need `Idempotency-Key` (`routes.rs:1075-1086, 1442-1443`). No CORS, no static files, no HTML, no cookies, no `OPTIONS` (S§6). No route is a screen view; flags reach the owner only as outbox notices (S§5).

**Core (phone side).** `md-ffi` exports about 40 entries (K§1): setup (`Core::new`, `register_device`, `Workflow::new`), sync bytes (`Session::apply`, `replay`, `take_uploads`), driver writers, and six owner writers (`write_pay_transaction`, `write_template_published`, `write_errand_transition`, `materialise`, `mark_station`, `breach_record`). **It exports no owner view at all, and ADR-001's `query(viewId, params)` / `handle(command)` / `ingest(batch)` exist nowhere** (K§0, `bindings.rs`, grep). The owner reads exist only as Rust functions in md-core over domain structs: `EmployerData::{day, today, month, trip}` (`md-core\src\employer.rs:159-195`), `PayReplica::book` / `balances` / `daily_figure` (`x_pay.rs:257-787`), `WorkflowBook` (`x_workflow.rs:270-425`), flag and evidence types (K§2); the owner writes `flag_raised`, `flag_closed`, `shift_plan_published`, `final_pay` are md-core only (`x_records.rs:191-249`). The core makes **no network call**: no HTTP client, no server URL; `NetTransport` is a port nothing calls (K§4). md-ffi's `Store` is in memory; `md-store-sqlite` (`SqliteStore::open`, `records.db`) is wired into nothing; the only `SecureKeyStore` implementations are test fakes (K§4). No wasm target, no uniffi bindings generated, no binary but `md-server` and `xtask` (K§5).

**How a client reaches the backend today:** only the server's own tests do it, in process: md-core writers sign records, the test uploads them with `UploadRequest` to the router and reads back through routes (`crates\md-server\tests\it\x_core_pay.rs:1-3`, `x_server_signin.rs:71-104`, `x_server_main.rs:118-153`). No program does it over a socket, and no test runs the compiled binary (S§8, K§5).

**Owner UI.** `prototype\owner-ui`: 43 pages (home 7, setup 4, day 7, money 9, household 16) that call only `window.MD_FFI.query(viewId, params)` and `MD_FFI.handle(command)`, **synchronously**, through per-page wrappers that swallow errors (U§1, `shell.js:136`, `home.js:203-214`). 34 view ids, 29 commands (U§2). The stub `data\ffi-stub.js` answers from `data\stand-in.js`, whose view shapes are documented at `stand-in.js:20-98`. No `fetch`, XHR or WebSocket anywhere (U§1). The showcase is a self-playing animation with its own data, outside this plan (U§6).

**This PC** (*lead*, 2026-12-08 22:33): `cargo clippy --workspace --all-targets --offline --locked` on Windows stops at resolution: `no matching package named aes-gcm` (cargo cache lacks the lock's crates; log `C:\my-driver-work\p45-clippy.log`). So nothing builds here before one `cargo fetch` (user decision D1). `md-server\src\main.rs:36` uses `tokio::signal::unix` without a `cfg(unix)` gate, so md-server cannot compile for Windows as it stands (*lead*, read). Free space on C: 76 GB (*lead*, `df`).

## 2. Gaps

### 2.1 Per owner tab: what the pages need against what exists

| Tab (pages) | Views / commands the pages use (U§2-3) | Backend today | Gap |
|---|---|---|---|
| Home (7) | home, setup, inbox, flag, evidence, decision, find, errand; confirm_deduction, dismiss_flag, decide, start_find, request_errand, cancel_errand | flags as outbox notices (S§5); `flag_raised`/`flag_closed` md-core only (`x_records.rs:203-224`); no "dismiss" anywhere (K§2); errand writer exported; find/live routes exist (car id needed) | no view builder; owner never pulls; flag raising runs on the owner phone (`flag_raised` refuses a driver, `x_records.rs:209`) and nothing runs it |
| Setup (4) | setup; sign_up, invite_driver, accept_profile | enrol and invite routes exist (`routes.rs:1661-1846`) | no client calls them; no key store; passkey in a browser not possible (A§3) |
| Day (7) | day, month, trip, live, driving, face-checks, checklist-run | `EmployerData` day/month/trip; `WorkflowBook`; no driving score source on the owner side; face needs `md-face-litert` (not landed) | no one builds `EmployerData` from records (K§2) |
| Money (9) | money, payrun, payments, payment, record-payment, balances, loan, rewards, ledger; 8 commands | `PayReplica`, `balances`, `write_pay_transaction`; pay run, statement, rewards md-core only, no flat form (`md-ffi\src\x_pay.rs:4-5`) | view builders; pay run and rewards not exported |
| Household (16) | household, hh-driver, hh-places, hh-car, vehicle, hh-rules, delegates, export, end-employment, spot-check; 12 commands | `shift_plan_published`, template publish, station mark, `exports/household` route; places are in-memory only (`employer.rs:66-99`), no vehicle, delegate or service record | most views have no data source |

Five commands the pages send are missing from the stub (`change_loan_plan`, `add_service`, `set_delegate_access`, `revoke_delegate`, `export_records`), and five send fields the stub reads differently (`paymentId` vs `id`, `pin` vs lat/lng, ...; U§2b). **Rule:** the host reads commands exactly as the pages send them (U§2b "fields sent" column); no page is edited for field names.

### 2.2 Missing, by side

- **Server side: nothing blocks the slice.** The routes for enrol, upload, owner pull, outbox, invites, pay-book, workflow and exports exist. Missing but not needed here: a browser-facing surface (CORS, static, cookies), which this design avoids (section 3). md-server cannot build on Windows (§1); fixed in unit `md-x-int-skel`.
- **Client side: everything between the core and the UI.** A shell is missing: key store, local SQLite store, HTTP client, sync loop, the owner read models built from records, view JSON in the stand-in shapes, command mapping. ADR-001 puts this in the native shells (A§1); none exists (U§5).
- **UI side:** one bridge file replacing the stub; the state switcher hidden when live.

### 2.3 Driver side

**No driver UI exists in the repo** (U§5: no Kotlin, Swift, Dart, Android or second HTML app); ADR-001 plans native Kotlin/Swift shells, and the Android library row `md-x-android-lib` is not landed. So "wired up" in this plan means: **owner UI ↔ owner host ↔ md-server ↔ a driver simulator** that signs and uploads records with the same md-core writers a driver phone will call. A real driver phone is later work (the teammate's Android rows plus a driver UI that is not designed yet: `prototype\showcase\index.html:27`).

### 2.4 The four rows not landed (build-ahead rule, ORCHESTRATION §9)

| Row | What it is | Kind of dependency for this plan | Effect |
|---|---|---|---|
| `md-face-litert` | Android LiteRT face adapter | evidence/decision: the face-checks view only | face-checks stays `not_built`; nothing waits |
| `md-x-android-lib` | cargo-ndk build of md-ffi | operations/deploy: a real driver phone only | the driver simulator runs on the host target; nothing waits |
| `md-x-size` | Android install size | none | none |
| `md-suite` | full suite on the merged tip | operations: the teammate's final run | this plan runs its own full suite once (C1, C7); nothing waits |

No unit here owns a file those rows own: this plan adds new crates, `crates\xtask\src\workspace.rs` (lists), `Cargo.lock`, `md-server\src\main.rs` (one gate), `prototype\owner-ui\` and `ops\vm-test\`.

## 3. Wiring design

**Chosen: a local owner host.** A new Rust program, `md-owner-host`, is the owner's device: it holds the owner device key, keeps the household's records in SQLite, syncs with md-server over `/v1`, builds the owner read models with md-core, and serves the owner UI and a small JSON API on `127.0.0.1` only. The browser shows the UI from the same origin, so CORS, cookies and a browser key store are never needed.

Why this and not the others:
- It keeps ADR-002 and ADR-004: data lives on the owner's device and the server stays relay, anchor and archive; the server serves no views or HTML (A§2, ADR-009:145 "never authors household content"). It reuses md-core's owner functions as they are.
- Server-built views (the server answering `query`) would make the server author screens and hold the owner's decisions: against ADR-004/009, and every command would need a new server route.
- The core in the browser (wasm) has no target, no bindings and no browser key store (K§5, A§2); far more work.
- **Deviation, for the user (D2):** ADR-001 says native apps and "no WebView" (ADR-001:145), and ADR-007 puts keys in Keystore/Secure Enclave (ADR-007:101). The host is a desktop stand-in for the owner phone with a **software key in a file** and the passkey made in software, as the server tests already do. It is marked "test shell" in code and docs and is never the product's owner app.

**Shape (three new crates, one shared contract):**

| Crate | Kind | Holds | Depends on (workspace crates only) |
|---|---|---|---|
| `md-client` | lib (adapter layer) | `FileKeyStore` (`SecureKeyStore` over a P-256 key file), device folder (key, tokens, ids, `records.db` via `md-store-sqlite`), the `/v1` HTTP client (nonce, enrol owner with a software passkey, enrol driver, refresh, upload own chain, owner pull with cursor, outbox and ack, invites, GET/POST JSON), the sync step | md-core, md-records, md-wire, md-store-sqlite, md-identity, md-types |
| `md-owner` | lib (adapter layer) | `Replica` (owner read models built from records: rule book, sessions, trips, day-offs, pay book, workflow book, flags, notices, setup state); `query(view, params, &Replica) -> Option<Value>` and `handle(cmd, &Value, &Replica, &mut CommandCtx) -> Option<CmdResult>` dispatch; view and command modules per area | md-core, md-records, md-flags, md-ledger, md-attendance, md-workflow, md-types |
| `md-owner-host` | bin | axum on `127.0.0.1`; static files of `prototype\owner-ui`; `/api/*`; sync every 15 s; the server-calling commands (sign-up, invite, export) | md-client, md-owner, axum, tokio |
| `md-driver-sim` | bin, inside `md-client` (`src\bin\`) | enrol by invite; play a scenario file of driver writes; show the driver's server data | md-client |

**Dependency rule (fixes offline builds):** new crates use only dependencies and features already in the workspace `[workspace.dependencies]` and already enabled by an existing crate (axum, tokio, reqwest with md-server's features, serde, serde_json, p256, rusqlite through md-store-sqlite). No new external crate, no new feature (a new one can need a download). Static files are served by a small handler of our own (four MIME types), not `tower-http` `fs`.

**Sign-in.** Owner: `sign_up` makes the device key and a software passkey, calls `/v1/auth/nonce` then `/v1/enrol/owner` (`routes.rs:1661`), stores the tokens in the device folder; refresh signs the server nonce with the device key (`routes.rs:1785-1819`). Driver: `invite_driver` calls `POST /v1/households/{h}/invites` and returns the `mdinv1.` code; the simulator enrols with it (`routes.rs:1731`). The browser holds no secret. Transport: `https` always; plain `http` only to a loopback address (ADR-007:169 refuses plain HTTP in production; the test server is on loopback inside the Linux environment).

**Where the UI is served from.** By the host, from the folder `--ui` (default `prototype\owner-ui`), at `http://127.0.0.1:8781/`. The host refuses any `/api/*` request whose `Origin` header is present and not its own (CSRF guard for a loopback service).

**How stand-in data is replaced.** A new `prototype\owner-ui\data\ffi-host.js` defines the same `window.MD_FFI` with `query` and `handle` done as **synchronous same-origin XHR** to the host. Reason: every page calls `query`/`handle` synchronously (U§1); a synchronous bridge changes no page. Its cost (a deprecated browser feature, blocking for a few milliseconds on loopback) is acceptable for a local test shell; an async bridge is the change to make if the host is ever reached over a network. `index.html` loads the host bridge when served over http(s) and the stub when opened as a file or with `?standin`, so design work on stand-in data keeps working.

### 3.1 Contracts between parallel lines (fixed now)

| # | Contract | Producer | Consumers |
|---|---|---|---|
| K1 | `POST /api/query` body `{"view":"<id>","params":{...}}` → 200 with the view object in **the shape of `MD_STANDIN.views[<id>]` (documented `stand-in.js:20-98`)**, or `{"notBuilt":true}` for a view outside the slice; 404 `{"error":"unknown_view"}` for an id not in U§2a | md-owner (views), md-owner-host (route) | ffi-host.js, ops\vm-test |
| K2 | `POST /api/handle` body = the command object exactly as the pages send it (name under `cmd`, `type`, `name` or `command`; fields as U§2b) → `{"ok":bool,"error"?:string,"effects":[viewId...],"id"?:string}`; `error:"not_built"` outside the slice; `error:"auth_needed"` reserved | md-owner, md-owner-host | ffi-host.js, ops\vm-test |
| K3 | `POST /api/sync` → `{"ok":true,"uploaded":n,"pulled":n,"notices":n}`; `GET /api/health` → `{"ok":true,"household":"<hex32>"|null,"server":"<url>"}` | md-owner-host | ops\vm-test |
| K4 | CLI: `md-owner-host --server <url> --data <dir> [--listen 127.0.0.1:8781] [--ui <dir>]`; `md-driver-sim enrol --server <url> --data <dir> --invite <code>`; `md-driver-sim play --data <dir> <scenario.json>`; `md-driver-sim show --data <dir> pay-book|workflow|fuel-stations` (prints JSON). Exit 0 ok, 1 refused, 2 usage | md-owner-host, md-driver-sim | ops\vm-test |
| K5 | Scenario file: `{"steps":[{"write":"<writer>","args":{...}}|{"upload":true}|{"wait_ms":n}]}`; writers = the driver writers of md-core named as in md-ffi (`terms_accept`, `contract_sign`, `consent_decide`, `duty_start_check`, `write_duty_started`, `write_duty_event`, `write_parked_fix`, `record_fill`, `write_instance_answer`, `write_instance_finished`, `write_errand_transition`); times relative to now (`"at":"+5m"`) | md-driver-sim reads; scenario files written by `md-x-int-client` (`ordinary-day.json`) and `md-x-int-owner-core` (`flag-day.json`, the input that its flag rule raises) under `ops\vm-test\scenarios\` | md-driver-sim, ops\vm-test |
| K6 | Rust API, declared by `md-x-int-skel` with exact signatures and bodies that return `not_built` or an empty value: `md_owner::{Replica, query, handle, CommandCtx, CmdResult}`, one module file per area (`views\{home,day,money}.rs`, `commands\{home,day,money}.rs`); `md_client::{Device, FileKeyStore, ClientError, Notice}` with `Device::{open, enrol_owner, enrol_driver, upload, pull, outbox, invite, get_json, post_json}` | md-x-int-skel | every Rust unit |
| K7 | Flag kind: owner-core picks the one flag kind it raises end to end and writes it in the header of `ops\vm-test\scenarios\flag-day.json` (`"flag_kind"`); the VM check reads it from there | md-x-int-owner-core | ops\vm-test |

**The slice wired by this plan** (everything else answers `notBuilt` / `not_built`, and the page shows its empty state):
- Views (15 of 34): home, setup, inbox, flag, evidence (owner-core); day, month, trip, checklist-run, errand (views-day); money, ledger, balances, payments, record-payment (views-money).
- Commands (12 of 29): sign_up, invite_driver, accept_profile, export_records (host); confirm_deduction, dismiss_flag (owner-core; "dismiss" = `flag_closed` with no deduction, builder-designed and listed because no document defines it, K§2); request_errand, cancel_errand, save_checklist, save_shift (views-day); record_payment, withdraw_deduction (views-money).
- Not in this plan (later rows, each a view builder over data that does not exist yet or a crate not landed): decision, find, live, driving, face-checks, payrun, payment, loan, rewards, all 10 household views but export, and their commands.

## 4. Parallel split

Rows are in `.harness\build-plan\md-x-int-*.json` (existing row format; checked with `kit-unit start` in a scratch repo and the hooks' row readers, as P40 did). Every Rust unit: kind `build`, Sonnet, one target folder per unit under `C:\my-driver-work\`, cargo through `kit-queue`, `--offline --locked`, clippy `-D warnings`; no edit of `Cargo.lock` or the workspace `Cargo.toml` except in `md-x-int-skel`.

| Unit | Owns (files) | Its one check | Needs | Expected / limit (basis) |
|---|---|---|---|---|
| `md-x-int-skel` | `crates\md-client\` and `crates\md-owner\` and `crates\md-owner-host\` (Cargo.toml, `lib.rs`/`main.rs`, every K6 module file with its stub body), `crates\xtask\src\workspace.rs` (the three names in `ADAPTERS`), `Cargo.lock`, `crates\md-server\src\main.rs` (`cfg(unix)` gate on the SIGTERM listener, `ctrl_c` elsewhere) | `cargo clippy --workspace --all-targets` and `cargo test -p xtask -p md-client -p md-owner -p md-owner-host`; test file `crates\md-owner\tests\it\int_skel.rs` (dispatch answers `notBuilt` for all 34 ids and `unknown_view` otherwise) | none | 1.5 / 3 M (r58-0104) |
| `md-x-int-ui-bridge` | `prototype\owner-ui\data\ffi-host.js` (new), `prototype\owner-ui\index.html` (script choice), `prototype\owner-ui\js\shell.js` (hide the state switcher when `MD_FFI.live`), `prototype\owner-ui\test\bridge.test.mjs` | `node prototype\owner-ui\test\bridge.test.mjs` (fake XHR: K1/K2 envelopes, `notBuilt` → page null, stub still loads with `?standin`) | none | 1 / 2 M (r58-0104) |
| `md-x-int-vm-scripts` | `ops\vm-test\e2e.sh`, `ops\vm-test\README.md`, `ops\vm-test\lib.sh` | `sh -n` on each script plus `ops\vm-test\e2e.sh --print-plan` (lists V1-V7 without running) | none (contracts K1-K7) | 1.5 / 3 M (r58-0104) |
| `md-x-int-owner-core` | `crates\md-owner\src\replica.rs`, `views\home.rs`, `commands\home.rs`, `ops\vm-test\scenarios\flag-day.json`, `crates\md-owner\tests\it\int_owner_core.rs` | that test file: records written by md-core driver writers → `Replica` → home/inbox/flag/evidence JSON in stand-in shape; confirm_deduction writes `FlagClosed` plus a balanced pay transaction | skel | 7 / 11 M (r57-0173) |
| `md-x-int-views-day` | `crates\md-owner\src\views\day.rs`, `commands\day.rs`, `crates\md-owner\tests\it\int_views_day.rs` | that test file (builds `Replica` fields directly, not through `replica.rs`) | skel | 5 / 8 M (r57-0173) |
| `md-x-int-views-money` | `crates\md-owner\src\views\money.rs`, `commands\money.rs`, `crates\md-owner\tests\it\int_views_money.rs` | that test file | skel | 5 / 8 M (r57-0173) |
| `md-x-int-client` | `crates\md-client\src\*` except `lib.rs` declarations fixed by skel, `crates\md-client\src\bin\md-driver-sim.rs`, `ops\vm-test\scenarios\ordinary-day.json`, `crates\md-client\tests\it\int_client.rs` | that test file: key store sign/verify, SQLite round trip, scenario parse; the end-to-end test against `build_server` on `127.0.0.1:0` (pattern `x_server_relay.rs:112-155`) is `#[ignore]` with `MD_PG_URL` and runs in V-phase | skel | 7 / 11 M (r57-0173) |
| `md-x-int-host` | `crates\md-owner-host\src\*`, `crates\md-owner-host\tests\it\int_host.rs` | that test file: K1-K3 over a fixture `Replica`, static files, Origin refusal; server-calling paths `#[ignore]` with `MD_PG_URL` | skel (code); lands after client and owner-core | 7 / 11 M (r57-0173) |

`tests\it\main.rs` of each new crate is written by skel with every unit's `mod` line already present (the file then stays untouched).

**Start together:** wave A = `md-x-int-skel`, `md-x-int-ui-bridge`, `md-x-int-vm-scripts` (the last two need no Rust and can start at once). Wave B, the moment skel lands = `owner-core`, `views-day`, `views-money`, `client`, `host` (five Sonnet builders at once).
**Landing order:** skel first; ui-bridge and vm-scripts whenever green; then owner-core, views-day, views-money, client, in finishing order; host last (it calls client and the dispatch). The landing check runs nothing for a diff with no Rust crate (`tools\landing-check.mjs` header), so the two non-Rust units are landed only after the coordinator reruns their one check on the landed tip.

**Running the build.** One coordinator session (`build: integration coordinator`, Sonnet high: it starts lean-build helpers and runs `kit-unit start/land`, judging only check exits; decision 11 puts all coding on Sonnet). Before its first start: `kit.json` `copies_dir` set to `C:/my-driver-work/units` (outside OneDrive; `C:\my-driver-work` exists; the landing target default `%USERPROFILE%\my-driver-work\target-landing` is also outside OneDrive), and this plan plus the new rows committed on `build` by the orchestrator, because `kit-unit start` copies the tip of `build`.

**Where cargo runs.** Default: Windows, after D1 and check C0 pass. Fallback if C0 shows Windows failures that are not the one `main.rs` gate: run cargo inside a WSL build distro cloned from P46's base image (which carries the toolchain and the fetched crates), through `tools\landing-check.mjs`'s `LANDING_CHECK_CARGO` setting. The fallback has not been run here; it is used only on C0's evidence.

## 5. VM test plan

Server in P46's test distro `mydriver-test` (HOME-HOSTING §3: own PostgreSQL port 15432, reset by re-import); `md-owner-host` and `md-driver-sim` built and run inside the same distro; the browser on Windows reaches the host through WSL's localhost forwarding. All checks below are one script, `ops\vm-test\e2e.sh` (unit vm-scripts), which prints `V<n> PASS|FAIL <evidence>` per line and exits non-zero on the first FAIL. Only checks whose result changes what is done next:

| Id | Proves | Command | Pass | If it fails |
|---|---|---|---|---|
| C0 | The workspace builds and tests on Windows (decides where builders run cargo) | after D1: `cargo fetch --locked`; then `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` and `cargo test --workspace --offline --locked`, target `C:\my-driver-work\target-c0`, in the background with a log (one Haiku `run` helper) | exit 0 both, or the only error is `main.rs:36` (fixed by skel) | builders use the WSL fallback (§4) |
| C1 | The landed integration builds with PostgreSQL tests on Linux | in `mydriver-test`: `MD_PG_URL=... cargo test --workspace --offline --locked -- --include-ignored` | exit 0 | the failing crate's unit is reopened |
| V1 | Server up | `curl -fsS http://127.0.0.1:$MD_PORT/v1/min-version` | JSON with `min_app_version` | P46's runbook, stop |
| V2 | Owner sign-up through UI path | start host; `POST /api/handle {"cmd":"sign_up","role":"owner"}`; `GET /api/health` | `ok:true`; `household` is 32 hex | client/host |
| V3 | Invite and driver enrolment | `POST /api/handle {"cmd":"invite_driver"}` → `id` starts `mdinv1.`; `md-driver-sim enrol --invite <id>` | exit 0 | client |
| V4 | Driver data reaches owner screens | `md-driver-sim play ordinary-day.json`; `POST /api/sync`; `POST /api/query` for `day`, `trip`, `checklist-run` | `pulled > 0`; `day.events` non-empty; a trip with `km` > 0; checklist answers present | owner-core / views-day |
| V5 | Flag to deduction to ledger, both phones agree | `play flag-day.json`; sync; query `inbox` (an item of K7's kind); `handle confirm_deduction`; sync; query `ledger`; `md-driver-sim show pay-book` | inbox item present; `ok:true`; a deduction row; the driver's pay-book holds the same transaction id | owner-core / views-money |
| V6 | Owner writes reach the driver | `handle save_checklist`, `request_errand`, sync; `md-driver-sim show workflow` | template and errand present | views-day / client |
| V7 | Survives restart | stop host and `systemctl restart md-server`; start host; repeat the V4 queries | same counts as V4 | host / client store |

After V7 passes, the orchestrator opens `http://127.0.0.1:8781/` for the user (the user reviews the prototype; no walk-through session). Phone-side checks: none, because no driver client exists (§2.3). Through-the-tunnel checks are P46's.

## 6. Price

| Item | Expected | Limit | Basis |
|---|---|---|---|
| 8 build units (§4) | 35.0 M | 57 M | r57-0173, r58-0104 |
| Build coordinator session (Sonnet high) | 3.0 M | 6 M | r57-0173 |
| C0 run helper (Haiku) | 0.8 M | 2 M | r57-0173 (reader/runner 0.4-1.1 M) |
| VM test run session (Sonnet, judged; C1, V1-V7) | 2.5 M | 5 M | hc1-0110 (run 1.4 M) |
| **Total** | **41.3 M** | | |

Against the 80 M job cap: 29 M is reserved for P45 and P46. P45 had used 13.0 M by creep-gate's count when the rows helper started, before 22:39 (input + cache, its four readers included), so it closes at about 14 M of its 18.6 M. With P45's unused part released: 80 - 14 - 10.4 (P46's share of the reserve) = about 55.6 M left, against 41.3 M expected: it fits, with 14 M of margin. The fanout rule (spent + unused limits of running units + new limit under the cap) bounds wave B: its five limits sum to 49 M; if the coordinator's cap does not hold that, it starts `host` after the first wave-B unit lands, which costs time, not tokens.

## 7. Decisions that are the user's

| Id | Decision | Gates | Recommended |
|---|---|---|---|
| D1 | OK to download the crates on this PC: one `cargo fetch --locked` in the repo (Windows), as README item D1 requires. P46's U13 covers the Linux side. | all building (C0 and every unit) | **Yes** |
| D2 | Accept the owner host as the test owner app: a local program on the owner's computer, browser UI on `127.0.0.1`, owner key held in software in a file. It departs from ADR-001 (native app, no WebView) and ADR-007 (hardware keys) and is marked "test shell"; the Android/iPhone apps stay later work. | the whole wiring design (§3) | **Yes**; the alternative is to wait for native shells, which no row in the repo builds |

Decided here, with the reason:
- Server serves no views (ADR-004/009); the owner host computes them (§3).
- Synchronous bridge, no page edits (all pages call synchronously, U§1).
- Commands read as pages send them; the stub's field names are not a contract (U§2b).
- Slice of 15 views and 12 commands, the rest `notBuilt` (least work that proves every tab end to end).
- "Dismiss" = close with no deduction (no function or document defines it; listed as builder-designed).
- Driver simulator instead of a driver UI (none exists; U§5).
- Host binds loopback only and refuses foreign `Origin`; reaching it over the tunnel is not in this plan (it would need an access gate and an async bridge).
- Coordinator on Sonnet high; builders lean-build Sonnet; `copies_dir` `C:/my-driver-work/units`.

---

Sections 8-14 are P45b's, written after the user's rulings of 2026-12-08 (phone apps are the product; Android only). They **replace §5 (by §11), §6 (by §13) and §7 (by §14)**, and they amend §2.3, §2.4 and §3 where they say so. Sources: P45b's readers, read in full by the lead: `.harness\units\P45b-android.md` (AN), `P45b-design.md` (DS), `P45b-server.md` (SV), each with its `path:line` evidence. Where a row's `owns` text and these sections differ, these sections win.

## 8. Everything that is left

Order: the shortest path to "owner and driver Android apps, paired, working against the real server hosted on this PC" goes first. Nothing on it waits on the iPhone.

| # | Item | Needed for the paired Android apps? | Unit(s) and wave (§10) | Depends on |
|---|---|---|---|---|
| 1 | Owner read models, views and commands (md-owner) | yes: every owner screen | `md-x-int-owner-core`, `-views-day`, `-views-money` (rows as written), wave B | skel |
| 2 | Client protocol and sync over md-core's ports (md-client) | yes: the core's way to the server | `md-x-int-client` (re-scoped §0.0), wave B | skel |
| 3 | Storage service `md-storage` (§9) | **yes**: the driver's profile carries NIC, licence and selfie (PROF-001, DS§2), which are media, and media upload answers 503 without it (SV§2) | `md-x-int-storage` (new row), wave B | skel (its skeleton) |
| 4 | Public files on the server: `/.well-known/assetlinks.json` (passkeys on Android need it on the relying-party domain), the APK download page `/app/`, and the server's acceptance of Android passkey origins | yes: owner sign-up by passkey (ADR-007:93-97) and getting the app | `md-x-int-public` (new row), wave B | none |
| 5 | The app's core library: md-ffi exports `OwnerApp` and `DriverApp` (UniFFI objects wrapping md-client `Device` and md-owner `query`/`handle` over the shell's `NetTransportFfi` and `SecureKeyStoreFfi`) | yes | `md-x-int-ffi-app` (new row), wave C | client, owner-core |
| 6 | `md-x-android-lib` (teammate row, held for install OK D3 of BUILD-PLAN:45, AN§1): cargo-ndk build of md-ffi for `arm64-v8a`, `armeabi-v7a` and `x86_64` (emulator), plus Kotlin bindings (no `uniffi-bindgen` exists in the repo, AN§5) | yes | the row, **re-scoped** by §10 (adds the bindgen step and the `phone` feature its test `ndk_inv_004` expects, AN§2), wave C | ffi-app, installs I2 |
| 7 | **The Android app** (one app, two roles: ADR-001:136-139 ruling P-1 "one Android app; the user picks driver or owner at sign-up. One build, one Play listing, one signing flow"; PROF-007, DS§1): Kotlin shell, role choice, the owner UI and later the driver UI in a WebView from the app's assets, the `MDNative` bridge (K9), `SecureKeyStore` in the Android Keystore, `NetTransport` over `HttpURLConnection` with the server address built in, passkey sign-up through Credential Manager, invite code and QR entry, sync on open and every 15 minutes | yes | `md-x-int-android-shell` (new row), wave D | android-lib; flow details from P48 (value) |
| 8 | Driver UI: **not designed** ("the driver side is not designed yet", `docs\design\showcase\STORYBOARD.md:19`; DS§3). Material: features DR-01..DR-34 (`docs\learning\P42-ui-learning-record.md`), `P44-driver-scenarios.md`, about 25 sketch screens `d-*` in `prototype\showcase\js\screens.js` | yes, for the driver's side of the pairing and of a working day | a design line under the user's UI method: one Opus design lead (`analyse: driver UI design`) that learns first and writes `docs\design\DRIVER-UI.md` plus its build rows; then its build | DEMO-VIDEO-FLOW (P48) |
| 9 | Pairing end to end with zero setup (§8.2) | yes | spread over 4, 5, 7, 8; checked by E3 (§11) | the above |
| 10 | Getting the app onto phones (§8.3) | yes | `md-x-int-public` (download page), release signing in the shell unit, run R-APK (§11) | D6, D7 |
| 11 | Test vehicle on this PC: `FileKeyStore`, `ReqwestTransport`, `md-driver-sim`, `md-loadsim` in `md-owner-host` | no (test only), but the VM checks and the simulation need it | `md-x-int-host` **re-scoped**: test vehicle only, no browser UI server (§10), wave C | client, owner-core |
| 12 | VM checks and simulation scripts | test | `md-x-int-vm-scripts` (re-scoped, §11), wave B; `md-x-int-android-checks` (new row, emulator checks), wave D | contracts only |
| 13 | `md-face-litert` (held for D4 of BUILD-PLAN: LiteRT prebuilt and model; skeleton only in `crates\md-face-litert\`, AN§1-2) | no for pairing and the owner path; yes for the driver's face checks (FACE-02/03) | the row as written, after D5 (§14), wave E | android-lib |
| 14 | `md-x-size` (40 MB base-install line, AN§3) | no | the row, wave E, run on the release APK | android-shell |
| 15 | `md-suite` (full suite on the merged tip; a run row with no crate) | no | run once at the end, together with C1 in WSL | all Rust units |
| 16 | Server gaps found by P45: `App-Version` header unread (S§3), seven routes missing from md-wire's ROUTES list (S§2), problem `detail`/`instance` not sent (S§3) | no | not planned (no app behaviour depends on them) | — |
| 17 | Owner wake by push (FCM, ADR-005:67) | no: ADR-005 keeps "polling always" | not planned; needs the user's Firebase project (D8) | D8 |
| 18 | Hosting (`docs\ops\HOME-HOSTING.md`, P46) plus two amendments for its owner: the tunnel also routes `mydriver.cc` (root) to md-server for `/.well-known/` and `/app/`, and md-storage runs as a service on `127.0.0.1:9000` (`MD_ARCHIVE_URL=http://127.0.0.1:9000`) | yes, at go-live | the hosting run session after wave D | public, storage |
| 19 | iPhone app | — | **parked by the user, 2026-12-08** | — |

### 8.1 The Android app's design (fixed here; the shell unit builds it)

- **One app, package `cc.mydriver.app`, two roles** (ADR-001:136-139). First screen: "I employ a driver" / "I am a driver"; the other role's screens are unreachable in that install (PROF-007).
- **UI in a WebView from the app's assets (default path, D3).** The existing owner UI is WebView-ready: classic scripts, no network resources or web fonts, no storage APIs, `history.replaceState` in try/catch, a viewport meta, a 360x780 frame going full width at 420 px or less with `100dvh` and safe-area insets, click-only touch (DS§4: `shell.js:3, :314`, `tokens.css:22-23`, `index.html:5`, `base.css:89`). Loaded through `WebViewAssetLoader` at `https://appassets.androidplatform.net/` (no `file://`). The one Blob download (`household.js:1086`, export) is handed to the shell. This departs from ADR-001:145 ("No WebView") and UI-PLAN:166, :186 (Compose): see D3.
- **Bridge:** `addJavascriptInterface(..., "MDNative")` with synchronous `query`/`handle` (K9); Android's JavaScript interface methods are synchronous, which matches every page's synchronous calls (U§1). They call the UniFFI `OwnerApp`/`DriverApp` objects on a worker thread the interface already runs on.
- **Core:** `libmd_ffi.so` for `arm64-v8a`, `armeabi-v7a`, `x86_64` (AN§3) and the generated Kotlin bindings (uniffi 0.33, AN§3), packaged in `jniLibs`.
- **Keys:** `SecureKeyStoreFfi` over the Android Keystore, P-256, non-exportable, StrongBox when present (ADR-007:101); `require_user_auth = true` signs through `BiometricPrompt` with a `CryptoObject` (ADR-007:136).
- **Network:** `NetTransportFfi` over `HttpURLConnection` (ADR-001:79-82 allows it; no OkHttp download), executing K8 envelopes against the built-in base URL: release `https://api.mydriver.cc`; debug build `http://10.0.2.2:18080` (the emulator's address for this PC, where WSL forwards `mydriver-test`'s md-server port, SV§4), cleartext allowed in the debug build only (ADR-007:169).
- **Sign-up:** the owner creates a passkey through Credential Manager for relying party `mydriver.cc`; the debug build also has a software passkey (as the server tests make one) so emulator checks need no Google account; the release build has only the real one.
- **Background:** sync on open, after each local write and every 15 minutes through WorkManager; no push (item 17).
- **Versions (decided here; nothing in the repo pins them, AN§3):** `minSdk 28` (Android 9: Keystore P-256 and Credential Manager passkeys), `targetSdk` and `compileSdk 35`, AGP 8.5.1 or later and NDK r28 or later (ADR-001:117), Java 17, Gradle through the Gradle wrapper.

### 8.2 Pairing with zero setup

Source of the flow: **the user's demo video as written up by P48 in `docs\design\DEMO-VIDEO-FLOW.md`**. At P45b's close that file did not yet exist (DS§2; checked again at the DONE line, see §15). The only storyboard in the repo is `docs\design\showcase\STORYBOARD.md` (19 scenes, 4:52). Until P48's file has its DONE line, its details are a **value** entry condition (ORCHESTRATION §9): the shell and driver-UI units build the order below with a named placeholder `FLOW-P48` for screen texts and code presentation, and **do not land before it is filled**; nothing else waits. The order the documents define (DS§2): the role is picked first; the owner signs up with a passkey (PROF-008); the owner's phone shows an invite code and a QR (PROF-009); the driver installs the same app, picks "I am a driver" and scans the QR or types the code (single use, 10 minutes, at least 8 characters, refused after 5 wrong tries, D-48); the phone key is enrolled (INT-01); the driver sends the profile with NIC, licence and selfie (PROF-001, needs md-storage); the owner accepts (PROF-002); permissions (DR-03), consent and the monitoring contract (PRV-005, PRV-006, PRV-024); face enrolment (FACE-02/03, after `md-face-litert`). Neither person types a server address or sets anything up. **Code format:** the server issues `mdinv1.` codes of at least 8 characters (D-48, `routes.rs:1731`); the storyboard's 4 digits (`STORYBOARD.md:64`) and the stub's 3+3 digits (`ffi-stub.js:151`) are presentation only and follow `FLOW-P48`; the QR carries the full code.

### 8.3 How the app reaches phones

A release APK, signed with the project's release key (D7), offered for download at `https://mydriver.cc/app/` (unit `md-x-int-public`; the tunnel routes it, item 18). The owner opens the link on the phone, taps the APK and allows the one system prompt Android shows for apps installed outside a store; the driver does the same from a link or QR the owner shares. A Google Play listing (the documents' plan: PRV-021, INT-14, DS§5) removes that prompt but needs the user's Play developer account and a review (D6). Updates: the app compares its version with the server's `GET /v1/min-version` (V1) and offers the new APK.

## 9. Storage service `md-storage`

The HTTP object store md-server's `HttpBackend` expects at `MD_ARCHIVE_URL` (HOME-HOSTING O1; contract SV§1, `crates\md-archive\src\objects.rs:250-343`): `PUT`, `GET` and `DELETE {base}/objects/{household: 32 hex}/{sha256: 64 hex}` with headers `x-kind`, `x-created`, `x-delete-after`, returned unchanged on `GET`; `GET {base}/expired?now=<ms>` answering lines `<household> <id> <kind>`; 2xx success, 404 missing, anything else Unavailable. No authentication (`MD_ARCHIVE_KEY_FILE` is the encryption master, `routes.rs:3919-3931`), so md-storage binds loopback only. Disk-backed under `--dir`, writes atomically (temp file, then rename), checks that the body's SHA-256 equals the id on `PUT` (else 400), path parts validated as hex (no path escape). CLI `md-storage --dir <path> --listen 127.0.0.1:<port>`; ports 19000 in `mydriver-test`, 9000 in production. Its test reuses the fake-host test of `crates\md-archive\tests\it\x_archive.rs:50-140` against the real service. Needed on day one of the paired apps (§8 item 3).

## 10. Waves and units after wave 1

Rules for every unit: §0.2's builder rules and W1 (edit, build and land on Windows); Kotlin and Gradle units are checked by the coordinator rerunning their one check on the landed tip (the landing check runs nothing for a non-Rust diff). Skills letters as in BUILD-PLAN (M error-handling, P async, C type-design, S security-audit, W unsafe-ffi), each loaded by its SKILL.md path under `.claude\skills\`; Kotlin units load none.

| Wave | Unit (row) | Kind, model, effort | Limit (expected, basis) | Skills | Starts when | One check |
|---|---|---|---|---|---|---|
| B | `md-x-int-owner-core` | build, Sonnet, high | 11 M (7, r57-0173) | C, M | skel landed | its test file (row) |
| B | `md-x-int-views-day` | build, Sonnet, medium | 8 M (5, r57-0173) | M | skel landed | its test file |
| B | `md-x-int-views-money` | build, Sonnet, medium | 8 M (5, r57-0173) | M | skel landed | its test file |
| B | `md-x-int-client` (re-scoped: over the ports, synchronous, K8; no `md-driver-sim`) | build, Sonnet, high | 11 M (7, r57-0173) | M, P, S | skel landed | its test file; the end-to-end test against `build_server` uses a test transport into the router in process (pattern `x_server_relay.rs:112-155`) |
| B | `md-x-int-storage` (new) | build, Sonnet, high | 7 M (4, r57-0173) | M, P, S | skel landed | `crates\md-storage\tests\it\int_storage.rs` |
| B | `md-x-int-public` (new) | build, Sonnet, high | 4 M (2, r58-0104) | M, S | at DONE | `crates\md-server\tests\it\int_public.rs` |
| B | `md-x-int-vm-scripts` (re-scoped, §11) | build, Sonnet, medium | 3 M (1.5, r58-0104) | none | at DONE | `sh -n` on each script and `ops\vm-test\e2e.sh --print-plan` |
| B | run I2: Android toolchain installs (§12) | run (judged), Sonnet, medium | 2.6 M (1.4, hc1-0110) | none | at DONE, after the orchestrator's go for D4 | `sdkmanager --list_installed`, `rustup target list --installed`, `cargo ndk --version`, `java -version` recorded in `docs\ops\ANDROID-ENV-RECORD.md` |
| B | `analyse: driver UI design` (Opus design lead, learns first) | analyse, Opus, high | 18.6 M (8.1, hc1-0110) | the design skills of ORCHESTRATION §13 (picture case), named in its brief | at DONE; its flow needs P48's file | writes `docs\design\DRIVER-UI.md` and the driver-UI build rows |
| C | `md-x-int-host` (re-scoped: test vehicle only: `FileKeyStore`, `ReqwestTransport`, `md-driver-sim`, `md-loadsim`; no browser UI server) | build, Sonnet, high | 14 M (9, r57-0173) | M, P, S | client and owner-core landed | `crates\md-owner-host\tests\it\int_host.rs` and `int_loadsim.rs` |
| C | `md-x-int-ffi-app` (new) | build, Sonnet, high | 8 M (5, r57-0173) | M, P, W | client and owner-core landed | `crates\md-ffi\tests\it\int_ffi_app.rs` |
| C | `md-x-android-lib` (teammate row, re-scoped) | build, Sonnet, high | 6 M (3, r57-0173) | W, M | ffi-app landed and I2 recorded | `ops\android\build-lib.ps1` produces the three `.so` files and the Kotlin bindings |
| D | `md-x-int-android-shell` (new) | build, Sonnet, high | 14 M (9, r57-0173) | none (Kotlin) | android-lib landed | `android\gradlew.bat assembleDebug testDebugUnitTest` |
| D | driver UI build rows (from the design lead) | build, Sonnet | re-priced by the design lead; reserve 11 M (7, r57-0173) | none | design lead DONE | its rows |
| D | `md-x-int-android-checks` (new) | build, Sonnet, medium | 7 M (4, r57-0173) | none | android-shell landed | `ops\vm-test\emu.ps1 --print-plan` |
| E | run: VM checks, emulator checks, simulation (§11) | run (judged), Sonnet, medium | 5 M (2.5, hc1-0110) | none | all above landed | the PASS lines of §11 |
| E | `md-x-size`, `md-suite` (teammate rows) | run, Sonnet, medium | 2.6 M each (1.4, hc1-0110) | none | release APK; all units | the rows' checks |
| E | `md-face-litert` (teammate row) | build, Sonnet, high | 11 M (7, r57-0173) | W, M | D5 decided and I3 installed | the row's check |

The coordinator continues through the waves (new session at its hand-over line; about 6 M more). Landing order within a wave: finishing order, except `md-x-int-host` and `md-x-int-ffi-app` after both client and owner-core, and the Android shell's landing waits for `FLOW-P48` (§8.2).

## 11. Checks: VM, emulator and multi-user simulation

All server-side checks run against P47's `mydriver-test` copy (HOME-HOSTING §3, SV§4): PostgreSQL `127.0.0.1:15432`, md-server `127.0.0.1:18080`, md-storage `127.0.0.1:19000`, metrics `127.0.0.1:19464`, env file `/etc/md-server/md-server.env`; reset by terminate, unregister and re-import from `C:\wsl\mydriver-base.tar`, never `wsl --shutdown`. WSL forwards those ports to Windows `127.0.0.1`, so the Windows-built test vehicle reaches them directly and the emulators reach them at `10.0.2.2`. `ops\vm-test\e2e.sh` (in the distro) and `ops\vm-test\emu.ps1` (on Windows) print `<id> PASS|FAIL <evidence>` per line and exit non-zero on the first FAIL. Only checks whose result changes what is done next:

| Id | Proves | How | Pass |
|---|---|---|---|
| C1 | The landed code passes the full suite on Linux, with PostgreSQL and the two unix-only test modules | in the distro's clone of `build`: `MD_PG_URL=postgres://postgres@127.0.0.1:15432/postgres cargo test --workspace --offline --locked -- --include-ignored` (after a `cargo fetch --locked` there when `Cargo.lock` changed) | exit 0 |
| V1 | Server and storage up | `curl -fsS http://127.0.0.1:18080/v1/min-version`; `curl -o /dev/null -w '%{http_code}' http://127.0.0.1:19000/objects/<32 hex>/<64 hex>` | JSON with `min_app_version`; `404` |
| V2 | Pairing at protocol level | `md-loadsim --server http://127.0.0.1:18080 --households 1 --minutes 1 --check pairing` (owner enrols, invites, driver enrols, profile media uploaded, owner accepts) | PASS line, media `GET` returns the bytes |
| V3 | A working day reaches the owner's views | `--check day` (driver plays `ordinary-day.json`, owner syncs and queries `day`, `trip`, `checklist-run`) | non-empty day, a trip with km > 0, checklist answers |
| V4 | Flag to deduction, both sides agree | `--check flag` (`flag-day.json`, K7 kind; `confirm_deduction`; ledger row; driver pay-book holds the same transaction id) | all present |
| E1 | The APK installs and starts on two emulators | `emu.ps1`: start AVDs `md-owner` and `md-driver` (`system-images;android-35;google_apis;x86_64`), `adb install` the debug APK on both | both reach the role screen; no `FATAL EXCEPTION` in logcat |
| E2 | Owner sign-up on the phone | instrumented test drives the owner app: role, software passkey, sign-up | household id shown; server has the owner |
| E3 | **Pairing between two phones, zero setup** | owner app shows the code; the driver app on the second emulator enters it (QR content passed by the test), sends a profile with a picture, owner accepts | both apps show the paired state; no address typed |
| E4 | Driver writes reach the owner phone | driver app records a duty start and a checklist; owner app syncs and opens Day | the entries appear within one sync |
| SIM | Multi-user simulation (below) | below | every property PASS |

**Multi-user simulation.** Built by `md-x-int-host` as `md-loadsim` (reusing the pattern of `crates\md-server\tests\it\x_load.rs`: households of devices with tokens, workers stepping load, no unexpected answers, SV§3), but over the real socket and the real client code: H households, each 1 owner (md-owner `Replica` + md-client `Device`) and 2 drivers (md-client `Device` playing K5 scenarios), as threads; plus the two emulators of E1-E4 as one more household using the real app. Runs, from Windows against `mydriver-test`: `md-loadsim --server http://127.0.0.1:18080 --households 20 --minutes 10 --restart-at 5 --report C:\my-driver-work\sim-20.json`, then `--households 100 --minutes 5 --report C:\my-driver-work\sim-100.json`; the restart is `wsl -d mydriver-test -- systemctl restart md-server`, issued by md-loadsim at the given minute (the clients run on Windows, so they outlive it; no second distro is needed). Properties, asserted during and after the run, each a PASS/FAIL line in the JSON report; exit non-zero on any FAIL:
1. **Isolation:** no pull, pay-book, workflow, outbox or media answer for household A holds a record or id of B, and A's token on B's paths answers 404 on every route (ADR-007 D6, 404 not 403).
2. **Money:** every household's pay book balances, and after the final sync the owner replica and the driver's pay-book list the same transaction ids.
3. **Convergence:** after a quiet final sync, each owner replica's record count equals the server's count for its household, and the emulator household's owner app shows the driver's last entry.
4. **Liveness:** no request answers 5xx outside the restart window or takes over 15 s; no thread passes its deadline; no `ANR in cc.mydriver.app` or `FATAL EXCEPTION` in either emulator's logcat.
5. **Restart:** after the restart, clients retry with the same `Idempotency-Key`; afterwards no record is lost or duplicated (each device's sequence is contiguous on the server and its count equals what the client sent).

After E4 and SIM pass, the orchestrator gives the user the release APK link for their own phones (the user reviews; no walk-through session). Through-the-tunnel checks stay P46's.

## 12. Installs and downloads, wave by wave

| Wave | Where | Install or download (exact) | Approval |
|---|---|---|---|
| 1 | Windows | D1: `cargo fetch --locked` (done, exit 0) | taken (D1) |
| 1 (parallel) | WSL | P47's environment: Ubuntu 24.04 base distro `mydriver-base` and the `mydriver-test` copy, PostgreSQL 17, the Rust toolchain 1.100.0, a clone of `build` at `/home/builder/my-driver`, `cargo fetch --locked` inside, a build of md-server (record `docs\ops\WSL-ENV-RECORD.md`; at P45b's close it recorded only the base distro, SV§5) | approved by the user (WSL) |
| B (I2) | Windows | JDK 17 (Eclipse Temurin 17); Android SDK command-line tools (`commandlinetools-win` latest) into `C:\Android\sdk`; with `sdkmanager`: `platform-tools`, `platforms;android-35`, `build-tools;35.0.0`, the newest `ndk;28.*` listed, `emulator`, `system-images;android-35;google_apis;x86_64`; `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`; `cargo install cargo-ndk --locked`; about 15-20 GB | D4 (§14) |
| B (I2) | Windows | Windows feature "Windows Hypervisor Platform" for emulator acceleration, if `Get-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform` shows it disabled (may need a restart) | D4, the user's machine |
| C | Windows | for `md-x-android-lib`: uniffi's command-line bindgen (the `cli` feature of the workspace's uniffi 0.33), which may add crates to `Cargo.lock` and need one `cargo fetch` | D4 |
| D | Windows | Gradle wrapper's Gradle distribution; Maven packages from `google()` and `mavenCentral()`: AGP 8.5.1+, Kotlin Gradle plugin, `androidx.webkit`, `androidx.biometric`, `androidx.credentials` (+ `credentials-play-services-auth`), `androidx.work`, `androidx.camera` and an on-device barcode scanner for the QR, `androidx.test` + `espresso-web` for E2-E4 | D4 |
| D | Windows | the release signing key, made with the JDK's `keytool`, kept outside the repo and outside OneDrive at `C:\my-driver-secrets\release.jks` | D7 |
| E (I3) | Windows | the LiteRT C API prebuilt for Android and the face model file (none pinned in the repo, AN§3) | D5 |

## 13. Price against the cap

Cap 150 M (the user). Counted at full limits so far: P45 18.6, P46 10.1, P45b 12, P47 2.6, P48 10.1 = **53.4 M**; wave 1 (coordinator plus three builders) 15 M → **68.4 M**; left **81.6 M**.

| Wave | Expected | Limits |
|---|---|---|
| B (7 units, I2, design lead) | 41.0 M | 73.2 M |
| C (host, ffi-app, android-lib) | 17 M | 28 M |
| D (shell, driver UI build, android-checks) | 20 M | 32 M |
| E (runs, size, suite; face-litert) | 5.3 M + 7 M | 10.2 M + 11 M |
| Coordinator after wave 1 | 3 M | 6 M |
| **Total after wave 1** | **93.3 M** | **160.4 M** |

**Shortfall.** Expected spend after wave 1 is 93.3 M against the 81.6 M left: short by about **12 M** (about 5 M without `md-face-litert`). Starts are checked at full limits (spent + unused limits of running units + the new limit), so with waves run one after another the peak need is about 68.4 + B and C spent at expected (58) + D's limits (32) = 158 M before wave D. **A cap of 180 M** covers waves B-E at full limits with the actual spend counted. Ordered so the main line fits first: waves B and C (to the app's core library) fit under 150 M; the shell (wave D) is the first start the present cap may refuse.

## 14. Decisions that are the user's (replaces §7)

| Id | Decision | Gates | Default built meanwhile |
|---|---|---|---|
| D1 | `cargo fetch` on this PC | all building | taken by the orchestrator, done |
| D2 | (superseded by the user's 23:10 ruling: the computer stand-in is a test vehicle only) | — | — |
| D3 | The owner UI (and the driver UI) shown in a WebView inside the Kotlin app, instead of a Compose rewrite: departs from ADR-001:145 "No WebView" and UI-PLAN:166, :186. Reason: the 43 owner pages exist, are the user's reviewed design and run in a WebView as they are (§8.1); a Compose rewrite is a second UI build of comparable size to P42b's | the shell's UI part, ui-bridge's phone branch | **WebView**, built as the default path and marked at risk |
| D4 | The Android toolchain installs of §12 waves B-D (BUILD-PLAN D3), and enabling Windows Hypervisor Platform | waves C-E | nothing Android builds before it; the orchestrator judged D1 covered by the user's words, and may judge this the same under "focus intensely on the andriod apps"; the Windows feature is the user's machine |
| D5 | Face model and LiteRT runtime (BUILD-PLAN D4): which model (the documents say only "MobileFaceNet-class", at most 5 MB, `FACE-CHECKS.md:67`) and its licence | `md-face-litert`, face enrolment | face checks off; pairing goes on without them |
| D6 | Distribution: APK download from `mydriver.cc/app` now (recommended), Google Play later with the user's developer account | §8.3 | the download page |
| D7 | The release signing key: made on this PC, stored at `C:\my-driver-secrets\`, and backed up by the user offline (if it is lost, installed apps cannot be updated) | the release APK | debug-signed builds for emulators |
| D8 | Owner push through FCM (needs the user's Firebase project) | instant owner notices | polling (ADR-005 "polling always") |

## 16. Amendments after wave B (P45b, 2026-12-09)

Source: the coordinator's result `.harness\units\P45b-coordinator.md` lines 17, 38-40 (waves 1 and B landed, `build` = `d4028f9`). Where a row or an earlier section differs, this section wins.

1. **Storage key.** md-archive names an object by the hash of the **plaintext** and sends the **sealed** bytes (`crates\md-archive\src\objects.rs:2, :24, :166-187, :289-298`), so §9's "PUT checks sha256(body) = id" breaks every real upload. Fix: md-storage treats the id as an opaque key (household and id still hex-checked); integrity is the reader's, because `Archive::get` opens the AEAD with the id in its associated data (`objects.rs:147`). New row **`md-x-int-storage-fix`** (wave C, first; it owns md-storage's PUT handler and `int_storage.rs` tests 002 and 004, with 004 made real through md-archive's `HttpBackend`). It lands before `md-x-int-host`, which now needs it.
2. **Real-server tests** go into `md-x-int-host`: `int_host_005` (md-client over `ReqwestTransport` + `FileKeyStore` against `build_server` on `127.0.0.1:0`, the real version of `int_client_005`) and `int_host_006` (md-server with `MD_ARCHIVE_URL` at a running md-storage stores and returns a media object). The `Cargo.lock` edits they need are in scope: dev-dependencies on workspace crates only (md-server, md-storage for host; md-archive, md-types for storage-fix), so **no download**; §12's only wave-C download stays uniffi's `cli` feature for `md-x-android-lib`. Units that edit `Cargo.lock` land one at a time; each merges the current `build` into its copy and lets cargo regenerate the lock before landing.
3. **Shared files, named in the rows:** `crates\md-ffi\tests\it\main.rs` (ffi-app appends `mod int_ffi_app;`, android-lib appends `mod x_android_lib;`, one line each, nothing else); `crates\md-owner\src\lib.rs` (ffi-app appends `pub mod cycle;`); `crates\md-ffi\Cargo.toml` (ffi-app, then android-lib). Changed earlier tests: `int_storage_002` and `_004` now belong to storage-fix. Rule for every later row: a new test file under an existing `tests\it\` harness appends its one `mod <name>;` line to that `main.rs` and nothing else.
4. **Owner-side notes:** new file `crates\md-owner\src\cycle.rs` (owned by ffi-app) is the one owner cycle for `OwnerApp` and `md-loadsim`: after each sync it writes every `Replica::pending_raises` entry as a FlagRaised record and uploads it, and after each `handle()` it signs and uploads every write in the `CommandCtx` (pay transactions included). `Replica` values are built with `..Default::default()`. Wages are posted before `confirm_deduction`. Home views answer `None` until `Replica::built`. Flags are soft unless the key is hardware-attested. `enrol_owner` takes the `begin_owner_enrolment()` nonce first. Passkey: md-server's `PasskeyPolicy` (rp id `MD_PASSKEY_RP_ID`, default `mydriver.cc`; Android origins from `MD_ANDROID_APK_HASHES`) expects a raw 64-byte r||s signature: the Android shell converts the DER signature and implements `PasskeyFfi`; the release certificate hash goes into `MD_ANDROID_APK_HASHES` and `assetlinks.json`.
5. **Deduction amount.** PAY-012 (`docs\product\DEFINITION.md:435`) lets the employer confirm "the amount the flag proposes or an amount the employer enters", but no document says how a flag computes its proposed amount (searched DEFINITION.md and `docs\product\design\*.md`). **U-1, the user's question:** "When the app flags something, such as a fuel gap, should it suggest a deduction amount, and if so how is it worked out? Recommended: it suggests none for now, and the owner types the amount when confirming." Built meanwhile: the confirm screen and `confirm_deduction` take the amount the owner enters; no proposed amount is shown.
6. **Skel's wave-1 deviations are accepted as landed:** `crates\xtask\tests\it\invariants.rs` counts 34 crates and skips `src\bin\*.rs`; the four new crates are path entries in the root `[workspace.dependencies]`; md-owner declares its modules inline in `lib.rs`. So no later unit adds a crate (md-x-android-lib's bindgen is a binary `crates\md-ffi\src\bin\uniffi-bindgen.rs` behind feature `bindgen`).

**Wave C, in start order:** `md-x-int-ffi-app` (8 M, being started now; its row gained the `cycle.rs`, passkey and nonce notes), `md-x-int-storage-fix` (3 M), `md-x-int-host` (15 M, after ffi-app and storage-fix land), `md-x-android-lib` (6 M, after ffi-app lands and run I2 is recorded). Rows changed in this amendment: storage-fix (new), ffi-app, host, android-lib, android-shell; each passed `kit-unit start` in a scratch copy (5 of 5), and the row reader read 92 rows with 0 bad (04:07).

## 15. Status

- Rows: 15 rows (`md-x-int-*` and the re-scoped `md-x-android-lib`) each passed `kit-unit start` in a scratch copy (15 ok, 0 failed), and the hooks' row reader read all 91 rows of `.harness\build-plan\` with 0 bad (P45b, 23:01). New rows: `md-x-int-wingate`, `-storage`, `-public`, `-ffi-app`, `-android-shell`, `-android-checks`. Re-scoped: `-skel`, `-ui-bridge`, `-client`, `-host`, `-vm-scripts`, `md-x-android-lib` (skills W, M). Unchanged: `-owner-core`, `-views-day`, `-views-money`.
- Session briefs for the orchestrator: `.harness\briefs\P45b-coordinator.md` (wave 1 and, by message, later waves), `P45b-android-env.md` (run I2), `P45b-driver-ui-lead.md` (driver UI design lead).
- `docs\design\DEMO-VIDEO-FLOW.md` did not exist at 23:01: the pairing details are the value placeholder `FLOW-P48` (§8.2).

DONE 2026-12-08 23:01 +0500

Amendments after wave B: section 16, DONE 2026-12-09 04:07 +0500
