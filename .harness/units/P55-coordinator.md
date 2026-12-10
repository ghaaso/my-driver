# P55: integration coordinator 4 (record)

Deliverable of session 4377bab3 (kind build, Sonnet, effort high), started by orchestrator session local_af5c18e1. **Outcome: items 1-5 of the tester fixed or listed, and two further causes found and fixed on the way (cause 5 here and the fresh-process sync); E1-E3 (sign-up, pairing) pass on two emulators; E4 and the demo flow fail at `duty_start` for a third new cause (6, a test input gap) and stop here under the loop rule; the meminfo table lacks the 10-minute duty column.** Four units landed on `build`, tip f71c45c; nothing pushed.

## Goal and items
The phone path (owner sign-up, pairing with the 4+4 code, duty and pay, demo flow) passes end to end on the merged `build` tip. Items from the P54 tester: (1) E2 owner sign-up 400 at `POST /v1/auth/nonce`; (2) `int_ffi_app_001`; (3) `ops_scripts_inv_003` hard-codes 12 files, there are 21; (4) flaky `load_inv_002` and `server_metrics_inv_006`; (5) setup gaps: the `MD_PG_URL` form has no password, nothing on 19000 (md-storage), md-server stopped by a `systemctl stop` at 02:09:47 by another session.

## Causes (read from code; 1-3 and 5 also shown by a failing-then-passing run)
1. **E2 400.** `android/app/src/main/java/cc/mydriver/app/duty/Attestation.kt:123` (`ServerNonce.fetch`) built the K8 envelope with `"headers" to emptyMap()`, so `POST /v1/auth/nonce` carried no `Idempotency-Key`. `crates/md-server/src/routes.rs:1078-1090` (`require_idempotency_key`) answers 400 "idempotency-key" for every non-GET without it. `AttestedKeys.publicKey` (Attestation.kt:74-80) turned the failure into `SecureKeyStoreFfiException.Unavailable`, the core answered "offline", and md-ffi's own nonce request (`crates/md-ffi/src/x_app.rs:398`, which gets its key from `crates/md-client/src/device.rs:276-284`) was never reached: the tester saw exactly one request. Fixed by unit signup: a fresh random UUID `Idempotency-Key` header; it was the only hand-built envelope in `android/app/src/main`. New JUnit test `int_shell_duty_005` failed against the old code (IllegalStateException, DutyTest.kt:324) and passes.
2. **`int_ffi_app_001`.** A test fault: `crates/md-ffi/tests/it/int_ffi_app.rs:445` passed `&Tmp::new("001b")` as a temporary; `Tmp::drop` (69-73) removed the folder before `sign_up`, so the idempotency counter could not be saved and no request was sent. On WSL it failed before and passes after (4 passed); on Windows it passed before because an open file blocked the removal. No production code changed.
3. **`ops_scripts_inv_003`, `server_metrics_inv_006`, `load_inv_002`.** The `x_ops_scripts.rs` guard is now `all.len() >= 12`; `ops/android/README.md:25` (a literal host alias the scanner flagged) was reworded. `server_metrics_inv_006` failed because `ops_scripts_inv_002` runs `weekly-drill.sh` on the same cluster at the same time: a shared `drill_lock()` in `x_ops_scripts.rs` now serialises both (before: 2 of 3 runs failed; after: 3 of 3 passed; the whole x_server_metrics file passed twice, 8 tests). `load_inv_002` is a measurement flake, not a test fault: a quiet run passed (lo/hi 0.91), a run with 20 CPU burners failed at 146-345 per second with shedding 0 in every step; the tester's 252-389 fits other sessions sharing the 24 cores. `x_load.rs` is unchanged; it is listed as flaky. (The three x_load tests run only with `MD_SLOW=1`.)
4. **Setup gaps** (unit vmsetup). `ops/vm-test/lib.sh` builds `MD_PG_URL` at run time from `~/.pgpass` (plan and result lines show `***`; with no passfile line it keeps the no-password form and prints a `hint:`); new `ensure_storage` and `ensure_server` start md-storage on 19000 and md-server when down and stop them at the end only if the script started them; `e2e.sh --ensure-up/--ensure-down`; `emu.ps1` calls them (`--keep` leaves them up); the literal host alias was removed from `emu.ps1` and `lib.sh` for the leak scanner (the emulators still reached the server at run time: E2 passed). The cause of the 02:09:47 `systemctl stop` is outside this repo (another session) and stays open.
5. **E3c (found on the first emulator run; the tester never reached E3).** The owner app's `decision` view answered "Nothing waiting here" for 90 s after the driver app ran `send_profile` and synced. `crates/md-owner/src/replica.rs:318-320` makes the owner's `DecisionKind::Profile` entry only from a driver-authored `TermsAccepted`; the driver writes that at `contract_sign` (`crates/md-driver/src/commands/duty.rs:503-507`, `build_terms`), after the owner accepted (driver UI order: profile page, status, owner accepts, consent page, contract_sign); `send_profile` writes only the `profile_sent` DriverAction (`duty.rs:111`, `:480-486`). Server log of that run: the driver's one `POST .../records` returned 200 and the owner pulled (176 `GET .../records` 200), so the gap is in the owner's fold, not in transport. Unit md-x-int-w4-profile (below).

## Units
| Unit | Agent id | Landing | Tip | What it changed |
|---|---|---|---|---|
| md-x-int-w4-signup | ad83100ab5fe5dbee | c903f63 | 6f63525 | Attestation.kt nonce header; DutyTest.kt test; int_ffi_app.rs `other_tmp` |
| md-x-int-w4-tests | aa7012b8beebf3f08 | 0b8fc69 | 51f49a1 | x_ops_scripts.rs guard and `drill_lock()`; ops/android/README.md:25 |
| md-x-int-w4-vmsetup | a0e0830a55de7191c | da77db8 | 4c0cb34 | ops/vm-test (lib.sh, e2e.sh, emu.ps1, README), WSL-ENV-RECORD.md, HOME-HOSTING.md |
| md-x-int-w4-profile | a6429023e817c4f3d | 6d591fd | b16be15 | md-owner `replica.rs` `Home2::fold`: one Profile decision from a driver `profile_sent` action or a driver TermsAccepted; test `int_own_home2_006` (shown failing once) |
| md-x-int-w4-e4sync | a04d2f7fd691f9fd7 | f71c45c | 174160b | `E2eTest.kt` e4a waits for the paired status (sync loop) before consent and duty |

The helpers' own handbacks are `C:/my-driver-work/units/<unit>/HANDBACK.md`.

## Final run on the merged tip

**Result: E1, E2 and E3 pass on two emulators; E4 and the demo flow do NOT pass. Stopped by the loop rule (see "Stopped at").**

Tips: `build` 0b8fc69 for the full suite and the first library; 988eb6b after another session landed md-p58-sim; 6d591fd after profile; f71c45c (final) after e4sync. Logs are in `C:/my-driver-work/logs/`.

| Step | Tip | Result |
|---|---|---|
| `cargo test --workspace --offline --locked --no-fail-fast -- --include-ignored --skip ndk_inv` in the distro (`p55-final-suite.log`) | 0b8fc69 | 704 passed, 3 failed: `x_load::load_inv_001-003` panic "the load test needs MD_SLOW=1" (my `--include-ignored` switched on tests that need that variable; not a product fault). `p55-final-suite2.log`: `cargo test -p md-server --test it` without the flag: 108 passed, 0 failed, 53 ignored. `int_ffi_app_001` ok and `ops_scripts_inv_003` ok in the suite |
| md-owner and md-driver tests, clippy `-D warnings` on both (profile unit) | b16be15 on 988eb6b | md-owner 37 passed, md-driver 14 passed, clippy exit 0 |
| `ops\android\build-lib.ps1` | 0b8fc69, then 6d591fd | exit 0 both times (the first attempt was cut by the distro stopping) |
| Gradle `assembleDebug testDebugUnitTest` (`p55-final-gradle.log`, `p55-final2-gradle.log`) | 0b8fc69, 6d591fd | exit 0; 26 unit tests, 0 failures, 0 errors |
| Gradle `assembleDebug assembleDebugAndroidTest --no-daemon` | f71c45c | exit 0 |
| Emulators `ops\vm-test\emu.ps1 --no-build --keep` through kit-queue (`p55-emu-run.log`, `-run2`, `-run3`) | run 1 on 0b8fc69 server; run 2 on 6d591fd; run 3 on f71c45c | run 1: E1, E2, E3a, E3b pass; E3c FAIL (cause 5). Run 2: E1-E3 pass, **E4a FAIL `not_paired`** (fresh process, no sync; fixed by e4sync). Run 3: E1-E3 pass, E4 sync check passes, **E4a FAIL `duty_start` `write_failed`: "write 0 (duty_started): the write needs a position fix and none was given"** |

Server under test: the installed `/opt/md-server/md-server` (sha256 prefix 1d8d1bb0a1e1) predates this wave, so I built md-server and md-storage `--release` from the merged tip in the distro and installed that server (prefix 3c8913cd7759) for the three runs. **Restored afterwards:** the original binary is back (prefix 1d8d1bb0a1e1), md-server is `inactive` as I found it, md-storage is not running, PostgreSQL is untouched. md-server there was built from the tip at the time of run 1 (0b8fc69); the owner crate change (profile) and the Kotlin test change do not touch the server.

**Stopped at (loop rule).** The brief allows one fix round for a failure at a later step. Two new causes were found in turn (cause 5 and the fresh-process sync, each fixed by a unit and re-run); the third, below, is again a test input gap, so I stopped and record it:
6. **E4a `duty_start` needs a position fix the test does not give.** `crates/md-driver/src/commands/duty.rs:66-71` (`attached_fix`) passes through a `fix` argument with numeric `lat` and `lng`, else null; `duty.rs:167` writes `duty_started` with it; the host refuses a `duty_started` write without a position. The real app attaches the fix in `android/app/src/main/java/cc/mydriver/app/duty/DutyHooks.kt:38-39` (`put("fix", fix.toCommandJson())`); `E2eTest.e4a_driver_duty_and_checklist` calls `core.handle({"cmd":"duty_start"})` directly with no `fix`. The one-line fix is in `android/app/src/androidTest/java/cc/mydriver/app/E2eTest.kt` (e4a): add `"fix" to mapOf("lat" to ..., "lng" to ..., ...)` in the shape `GnssFix.toCommandJson()` produces. Nothing after `duty_start` (checklist, `e4b_owner_sees_day`, the demo flow) has run, so whether they pass is unknown: further causes may sit behind this one. Next step for whoever continues: one more unit on E2eTest.kt (e4a), rebuild `assembleDebugAndroidTest` (no library rebuild needed), rerun `ops\vm-test\emu.ps1 --no-build` (about 30 s of test time; the boot of two emulators dominates).

Not run: the full workspace suite on f71c45c (it ran on 0b8fc69; later landings changed md-owner, a Kotlin androidTest file and md-p58-sim by others, covered by the md-owner/md-driver tests, `check_all` and Gradle above); the demo flow; `MD_SLOW=1` load tests.

Real-app note from the e4sync helper (not changed): on a cold start the driver shell syncs in `MainActivity.onResume` (`MainActivity.kt:111`, `runtime.requestSync()`) and after each write (`:137`), on a worker thread (`ShellRuntime.kt:86-95`; also `Sync.kt:31`), but nothing makes `duty_start` wait for that first sync, so a tap before it finishes answers `not_paired`. A narrow race; unfixed.

## Memory (`dumpsys meminfo cc.mydriver.app`, TOTAL PSS), run 3 on f71c45c

Emulators: both AVDs `pixel_6`, image `system-images;android-35;google_apis;x86_64` (API 35), `hw.ramSize=2G`, 4 cores; `/proc/meminfo` MemTotal 2,531,956 kB on both. The app process dies when each `am instrument` run ends, so the figures are samples taken every 0.5-3 s from the instrumented process while its test ran (`p55-meminfo-emulator-5554.csv` owner, `-5556.csv` driver); sampling was dense only in bursts because `dumpsys` takes about 1-3 s, so a peak may be missed. Values are kB.

| Moment | md-owner (emulator-5554) | md-driver (emulator-5556) |
|---|---|---|
| Fresh start (role screen, e1) | 33,851 - 50,930 | 14,361 - 59,497 |
| After sign-up (e2, last sample before the test ended, 07:03:37) | 117,079 (peak of the run 124,658) | not applicable |
| After pairing (owner e3c ended 07:03:49: last sample 46,416; driver e3b join and profile: peak 131,069, last sample 126,815; driver e3d status check, fresh process: 55,021) | 46,416 (fresh process) | 126,815 at the end of join+profile; 55,021 in the fresh process after |
| After 10 minutes on duty | **not measured**: duty never started (E4a failed, cause 6) | **not measured** |

Because each test is a new process, the "after pairing" numbers for a fresh process (46-55 MB) are the start-up size with the paired state loaded, and the 117-131 MB peaks are the sign-up and the join/profile calls. A 10-minute duty figure needs E4a to pass first (and a way to keep the app process alive, for example `am start` of the launcher after the instrumented run).

## Open and flaky
- `load_inv_002`: measurement flake under shared CPU (cause 3).
- Cause of the 02:09:47 `systemctl stop md-server` by another session: not found, outside this repo.
- Disk: C: moved between about 9.5 GB and 117 GB free during the run with no cause I could find (other sessions' builds; the `mydriver-test` vhdx is 24 GB; `fstrim` freed 993 GiB inside the distro but did not shrink the vhdx).
- Keep-awake: `request_keep_awake` was denied by the app's classifier; no hold was taken. The distro was found stopped once (about 06:3x), which killed my first library build and the suite's EXIT line; both were rerun.
- The signup helper copied the gitignored `md_ffi.kt` and `jniLibs/` from the w3-shell copy to compile its Kotlin test; nothing of it is committed; the final run regenerated both with `build-lib.ps1`.
- Cleanup done: emulators and adb server stopped; md-server binary restored (1d8d1bb0a1e1) and the service left `inactive` as found; md-storage not running; `/home/builder/p55-final` and `C:/my-driver-work/target-md-x-int-w4-*` removed; the unit worktrees under `C:/my-driver-work/units/` and my untracked records on `work` are left. Other sessions' `target-p54*`, `target-md-p58-sim`, `target-android-lib` were not touched.

DONE 2026-12-10 07:05
