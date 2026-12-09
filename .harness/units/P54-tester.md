# P54-tester: end-to-end checks (VM, simulation, emulators)

Deliverable: this file. Tester only; nothing was fixed, nothing committed. Clock: PC local time (Git Bash `date`; it prints `PST`, the Linux side `PKT`; same clock). All logs: `C:\my-driver-work\p54\` (outside OneDrive) unless a row says otherwise.

**Builds tested.** Part 1 on `build` = cb02b88 (as briefed). Coordinator 3 had already landed (P53 `DONE 2026-12-10 02:12`), so `build` was 057d409 by the time Part 2 started: the C1 suite was re-run on 057d409, Part 2 ran on 057d409 (archive copy `C:\my-driver-work\p54\src2`, no change to the repo checkout). The repo was not modified except this file.

**Counts (distinct checks, last result per check):** passed 11, failed 4, flaky 2 (load_inv_002, server_metrics_inv_006; both inside C1). Details below.

## Results

| Id | Command (short) | Result | Failing condition | Log | Time |
|---|---|---|---|---|---|
| C1 cb02b88, run A | `MD_PG_URL=postgres://postgres@127.0.0.1:15432/postgres cargo test --workspace --offline --locked -- --include-ignored` in `mydriver-test` | FAIL (setup, not code) | the URL form of the environment record has no password; the Rust client does not read the passfile: `Pool(Backend(Error { kind: Config, cause: Some("password missing") }))`; 64 PostgreSQL tests failed. Re-run with the throwaway test password read from `~/.pgpass` inside the distro (not copied anywhere) | `p54\c1-run2-nopassword.log` | 01:58 |
| C1 cb02b88, run B (password in URL, `--no-fail-fast`, `--skip ndk_inv`) | same | FAIL, 5 tests | see rows below; 698 passed | `p54\c1-run3.log` | 02:01 |
| int_host_003 | in C1 run B | PASS | (failed in run A for the password only) | `p54\c1-run3.log` | 02:01 |
| int_host_005 | in C1 run B | PASS | same | same | 02:01 |
| int_host_006b | in C1 run B | PASS | same | same | 02:01 |
| other ignored PostgreSQL tests (x_server_pg, x_core_*, x_record_kinds_2, x_server_media/evidence/archive/idem/harden/rls, int_public, int_srv_invite ...) | in C1 run B | PASS (all PostgreSQL-gated tests pass with the password URL) | | same | 02:01 |
| x_load::load_inv_001..004 (ignored: need `MD_SLOW=1` and `MD_PG_URL`) | `MD_SLOW=1 ... -- x_load --include-ignored` | 001, 003, 004 PASS; 002 FAIL twice | `x_load.rs:318: goodput between 2x and 10x spans 252.0 to 389.0 per second` (needs lo >= 0.7 hi); failed twice at cb02b88, then PASSED in the full run on 057d409 (`MD_SLOW=1`, run with the rest of the suite). Listed **flaky** (timing-dependent, 24 cores shared) | `p54\c1b.log`, `p54\c1c.log`, `p54\c1-057d409.log` | 02:05, 02:07 |
| int_ffi_app_001_owner_signs_up_and_invites | `cargo test -p md-ffi --test it -- int_ffi_app_001` | **FAIL, fault** (3 runs on cb02b88, 2 on 057d409, each alone too) | `crates/md-ffi/tests/it/int_ffi_app.rs:447: no enrolment was sent; left: [] right: ["Post /v1/auth/nonce"]` (with a DER-signature passkey, `sign_up` is refused before any `POST /v1/auth/nonce`, the test expects the nonce request first) | `p54\c1b.log`, `p54\c1e.log`, `p54\c1-057d409.log` | 02:05, 02:38 |
| x_ops_scripts::ops_scripts_inv_003 | in C1 | **FAIL, fault** (deterministic, alone twice) | `x_ops_scripts.rs:287: ops/ files found: 21` (the test asserts exactly 12 files under `ops/`; the tree has 21: ops/vm-test and ops/android were added). Test is stale, not the code | same logs | 02:05, 02:38 |
| x_server_metrics::server_metrics_inv_006 | in C1 at 057d409 | PASS when alone; failed once inside the full run (`x_server_metrics.rs:334 assertion left == right`) | **flaky** (passes alone, 0.84 s) | `p54\c1-057d409.log`, `p54\c1e.log` | 02:38 |
| C1 at 057d409 (full, `MD_SLOW=1`) | same + `--skip ndk_inv` | FAIL, 3 listed above (704 passed, 3 failed; two of them flaky/stale as listed: effective faults = 2) | | `p54\c1-057d409.log` | 02:38 |
| ndk_inv_001..003 | `MD_ANDROID=1 cargo test -p md-ffi --test it -- ndk_inv --include-ignored` (Windows, NDK 28.2, `cargo ndk`) | PASS (4 of 4 incl. 004) | (on Linux they correctly fail with `MD_ANDROID=1 is not set`: expected, skipped there) | `p54\ndk.log` | 02:50 |
| V1 | `curl http://127.0.0.1:18080/v1/min-version`; `curl .../19000/objects/<32 hex>/<64 hex>` | PASS | `{"min_app_version":"0.0.0"}`; storage `404`. Needed md-storage, started by me (`md-storage --dir /tmp/p54-store --listen 127.0.0.1:19000`) because nothing listens on 19000 in `mydriver-test` | none (console) | 02:14 |
| V2 `--check pairing` | `md-loadsim --server http://127.0.0.1:18080 --households 1 --minutes 1 --check pairing` | PASS (first try FAIL: no md-storage, media `POST` answered 503) | owner enrolled, 2 invites, 2 drivers, 2 profile pictures read back byte for byte | `p54\check-pairing.log` | 02:17 |
| V3 `--check day` | same, `day` | PASS | day views hold 2 events | `p54\check-day.log` | 02:19 |
| V4 `--check flag` | same, `flag` | PASS | 1 deduction confirmed, driver lists the same ids | `p54\check-flag.log` | 02:20 |
| SIM 20 households, 5 min, restart at 2.5 min | `md-loadsim --server http://127.0.0.1:18080 --households 20 --minutes 5 --restart-at 2.5 --report p54\sim-20x5.json` | PASS, exit 0, all 5 properties | 480 cross-household requests all 404; 40 transactions compared; 8,235 records; 14,905 requests, slowest 1,044 ms, p95 23 ms; 10 failures inside the restart window (allowed); 60 device chains compared | `p54\sim-20x5.log` / `.json` | 02:20 to 02:25 |
| SIM 100 households, 10 min, restart at 5 min | same with `--households 100 --minutes 10 --restart-at 5 --report p54\sim-100x10.json` | PASS, exit 0, all 5 properties | 2,400 cross-household requests all 404; 200 transactions; 79,323 records; 141,981 requests, slowest 2,254 ms (limit 15 s), p95 45 ms; 312 failures inside the restart window (allowed); 156 requests re-sent with the same Idempotency-Key; 300 device chains compared. (The plan section 11 lists 20 households x 10 min and 100 x 5; I ran the sizes of the brief and used the plan's restart.) The emulator household and logcat lines of the plan were not part of these runs (`logcat: not in this run`) | `p54\sim-100x10.log` / `.json` | 02:26 to 02:36 |
| BUILD (debug APK) | `emu.ps1` BUILD step: `ops\android\build-lib.ps1` then `gradlew assembleDebug assembleDebugAndroidTest` (gradle exit 0) | PASS | `app-debug.apk` 45,041,776 bytes; androidTest apk 2,041,943 bytes; (first launch under `kit-queue` failed on the archive copy having no git repo / `.harness\bin`: my set-up, fixed by `git init` + copying `kit-queue.exe` into the copy) | `C:\my-driver-work\logs\emu-gradle.log`, `emu-build-lib.log` | 02:43 |
| AVD / BOOT | `emu.ps1` | PASS | `md-owner` and `md-driver` created, both booted, APKs installed | `p54\emu-run1.log` | 02:44 |
| E1 both emulators start, role screen | `emu.ps1` | PASS (2 runs) | role screen shown on both; no FATAL EXCEPTION or ANR in either logcat | `p54\emu-run1.log`, `p54\emu.log` | 02:45, 02:48 |
| E2 owner sign-up on the phone | `emu.ps1`: `am instrument ... E2eTest#e2_owner_signs_up` on `md-owner` | **FAIL, fault** (2 runs, both identical) | `E2 FAIL no recovery codes screen within 90 s`; the role screen and the sign-up screen are shown; the server saw exactly one request from the app, `POST /v1/auth/nonce` answered **400** (`latency 84 us`), no sign-up request followed. The Rust client in md-loadsim signs up against the same server, so this is in the app path (md-ffi `sign_up` / what the shell sends), not in the server set-up. This is the same area as the failing `int_ffi_app_001` | `p54\emu-run1.log`, `p54\emu.log`, `p54\logs-run1\instrument-md-owner-e2_owner_signs_up.log`, `p54\logs-run1\logcat-md-owner.txt` | 02:46, 02:49 |
| E3 pairing between two phones (8-digit code as 4+4) | not run | **NOT RUN** (depends on E2) | `emu.ps1` stops at the first FAIL, and the owner never signed up, so there is no code to type | | |
| E4 driver duty and checklist reach the owner phone; pay; DEMO-VIDEO-FLOW steps the emulators can show | not run | **NOT RUN** (depends on E2/E3) | same | | |
| SIM property "emulator household" (convergence, liveness logcat) | not run | NOT RUN | depends on E1-E4 | | |

## Failures, ranked (for the orchestrator)

1. **E2 owner sign-up on the phone fails** (blocks E3, E4 and the emulator household): app sends `POST /v1/auth/nonce`, server answers 400, nothing else happens. Same area as 2. Reproducible 2 of 2.
2. **md-ffi `int_ffi_app_001`** (`int_ffi_app.rs:447`): with the DER passkey, no `POST /v1/auth/nonce` is sent where the test expects one. Deterministic at both tips.
3. **`ops_scripts_inv_003`** hard-codes 12 files in `ops/` (there are 21): stale test.
4. Flaky (not faults): `load_inv_002` (goodput band, failed 2 of 3), `server_metrics_inv_006` (1 of 2, passes alone).

## Environment notes

- The environment record's `MD_PG_URL` (no password) does not work for the Rust tests; the test password is in `~/.pgpass` in the distro. md-storage must be running (not part of the distro's units) for V2/pairing and for any media upload.
- One unexplained stop: `md-server` was stopped by a `systemctl` stop at 02:09:47 while I was between runs (the journal shows "Stopping md-server.service"; I did not issue it). Another session may use the same distro. I restarted it and the results above came after.
- C: is 98 % full, 19 GB free at 02:50 (it was 42 GB free on 2026-12-09 03:34).

## Resources (server and database inside `mydriver-test`, sampled every 10 s; `ps` CPU is a running average per process, so read it as an upper-level indication)

| Run | md-server peak RSS | md-server CPU (avg / peak, % of one core) | PostgreSQL peak RSS (all processes) | PostgreSQL CPU peak (sum, % of one core) | md-loadsim on Windows | WSL free memory (min) |
|---|---|---|---|---|---|---|
| 20 x 5 min | 44 MB | 23 / 56 | 1,049 MB | 72 | peak working set 51 MB | 14,440 MB of 15,539 MB |
| 100 x 10 min | 82 MB | 114 / 169 | 2,311 MB | 243 | peak working set 233 MB | 14,250 MB |
| C1 `x_load` (MD_SLOW, 24 cores) | test process peak RSS 80 MB; 939 % CPU of one core | | | | | |

Samples: `p54\mon-20x5.txt`, `p54\mon-100x10.txt`, `p54\win-20x5.txt`, `p54\win-100x10.txt`.

## Cleanup (all verified)

- `md-server` binary in `/opt/md-server/` swapped twice and restored; SHA-256 equals the original (`1d8d1bb0...ee77`); service inactive, nothing on 18080, 19000, 19464.
- md-storage process ended; `/tmp/p54-store` removed; both emulators and the adb server stopped by `emu.ps1`; no emulator, qemu, adb, java, gradle, md-loadsim or md-server process left on Windows.
- The distro's clone `~/my-driver` is back on branch `build` at 1716d85 (it was there at the start); `mydriver-test` terminated (`Stopped`), as it was.
- Temporary files outside the repo: `C:\my-driver-work\p54\` (logs, two source copies `src`, `src2`, can be deleted), `C:\my-driver-work\target-p54`, `target-p54-and` (build outputs).

DONE 2026-12-10 02:52
