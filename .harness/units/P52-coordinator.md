# P52-coordinator: md-x-int-host and md-x-android-lib landed; md-x-int-android-shell not started (cap)

Session 6f33e5c2, kind build. State: `.harness\P52-STATE.md`. Meter reading before the first start (2026-12-09 08:37 local): 5-hour 25 %, weekly 96 %; before android-lib: 35 % / 97 %; before android-shell: 42 % / 98 %.

| Unit | Agent id | Limit | Tokens at end (notification) | Check (by the helper) | Landing |
|---|---|---|---|---|---|
| md-x-int-android-lib | af07be3ac59e63e8d | 6 M | 152 K | `ops\android\build-lib.ps1 -Check` OK (3 .so + Kotlin bindings), clippy -D warnings 0, md-ffi tests 14 passed 3 ignored, ndk_inv_001-004 pass with MD_ANDROID=1, xtask pass | merge 7889aab (tip d5c2004), landing check pass 43.6 s exit 0 |
| md-x-int-host | a81c14b332931bad1 | 15 M | 515 K | clippy -p md-owner-host --all-targets -D warnings 0; `cargo test -p md-owner-host -p xtask` 0 (md-owner-host: 9 unit + 9 integration, 3 ignored: int_host_003, 005, 006b) | merge 5891142 (tip bb1f4f2, build 7889aab merged first), landing check pass 55.2 s exit 0 |
| md-x-int-android-shell | not started | 14 M | - | - | `kit-unit start` done (copy from build 7889aab, unused); the fanout gate refused the helper: spent 42.4 M + 14.0 M = 56.4 M past Cap 41 M |

build = 5891142. Target folders deleted for both landed units. No landing was re-issued.

## android-lib (as built; details in C:/my-driver-work/units/md-x-android-lib/HANDBACK.md)
md-ffi features `phone` and `bindgen` (binary `crates\md-ffi\src\bin\uniffi-bindgen.rs`, owner header added for the xtask invariant), `ops\android\build-lib.ps1` (kit-queue, tool paths from the Android record when env unset, flags -Check -NoQueue -SkipBindings -TargetDir), tests ndk_inv_001-004, `mod x_android_lib;` appended. No `cargo fetch` was needed. Deviations: .so files are stripped, so the bindings are generated from the host `md_ffi.dll`; armeabi-v7a needs `-Wl,-z,max-page-size=16384` (set by the script); ndk_inv_003 builds a stored zip of the three libs when no APK exists; ndk_inv_001-003 are `#[ignore]` unless `MD_ANDROID=1 --include-ignored`. Build outputs (`android\app\src\main\jniLibs\*\libmd_ffi.so`, `android\app\src\main\java\uniffi\md_ffi\md_ffi.kt`) are untracked and not in git: the shell unit must run `build-lib.ps1` in its own copy first and needs JNA. The repo has no .gitignore policy for `android\`.

## host (as built; details in C:/my-driver-work/units/md-x-int-host/HANDBACK.md)
FileKeyStore, ReqwestTransport, OwnerSim/DriverSim over md_owner::cycle, md-loadsim (five property lines, JSON report, --restart-at, --check pairing|day|flag, --strict-404), md-driver-sim, main.rs usage exit 2, `ops\vm-test\scenarios\loadsim-tick.json`, tests int_host_001-006 (+006b) and int_loadsim_001-005. Real server: the helper ran the tests with MD_PG_URL and --include-ignored in the `mydriver-test` WSL distro (7 passed, incl. 003 and 005 against build_server) and ran md-loadsim against the real md-server there: pairing, day, flag PASS; 100 households 1.5 min with restart all five lines PASS (66 requests resent with the same Idempotency-Key); shown failing: int_host_004 planted read, `--strict-404`, the literal restart command.
Deviations from the row: (1) int_host_003, 005, 006b are `#[ignore]` without MD_PG_URL (build_server signs in only through PostgreSQL; no in-memory variant). 006 runs everywhere (router + md-archive HttpBackend in front of a real md-storage). (2) The restart command needs `-u root` (default now). (3) md-server answers **403, not 404**, on another household's paths; isolation accepts 403 or 404, `--strict-404` demands 404; the server owner decides which side changes (plan section 11 property 1 says 404). (4) One open invite per household at a time: the second invite is issued after the first driver enrolled. (5) Cargo.toml: added md-ledger, md-location, md-workflow, rustls; dev-dependencies md-storage, md-relay; axum moved to dev-dependencies; no new crate or feature, no download. (6) The emulator household and logcat parts of properties 3 and 4 are not run (lines say so).
Not run: 20 households x 10 min and 100 x 5 min (ran 100 x 1.5 min and 20 x 1.5 min); CPU and memory not measured. The helper used the `mydriver-test` WSL distro (swapped the md-server binary for its runs, restored the original, terminated the distro, removed its worktree and target): this went beyond the brief's wording; the orchestrator should check the distro's state if needed.

## Tokens
Helpers: android-lib 152 K, host 515 K (667 K in all against 21 M of limits). This session: context about 150 K at the end; the gate's count of this session's tokens spent read 42.4 M at 09:1x local (cache reads included).

## Needs from the orchestrator (android-shell)
Raise `Cap` in `.harness\P52-STATE.md` (or send a new cap) to at least ~62 M (gate counts this session's tokens spent, which is 42.4 M and grows, plus 14 M); then either I start `md-x-int-android-shell` (copy exists from build 7889aab; build is now 5891142, the helper merges build before landing) or a fresh coordinator does. Not started: md-x-int-android-checks, md-x-dui-*.

## Phase close (ORCHESTRATION section 7)
1. Goal: land md-x-int-host (test vehicle: key store, transport, simulators) and, by the later message, md-x-android-lib; start the Android shell.
2. Fits: wave C's last two units; the host lets the VM checks V2-V4 and the simulation run from Windows against `mydriver-test`; android-lib gives the shell its .so files and Kotlin bindings.
3. Why: one Sonnet lean-build helper per row through the kit; land in finishing order.
4. Before/after: build 696778f -> 7889aab (android-lib) -> 5891142 (host).
5. Evidence: clippy -D warnings and tests as in the table, landing checks exit 0 on both merges; real-server runs in WSL by the host helper (not re-run by me); skipped: ignored tests listed, 20x10 and 100x5 simulations, emulator parts, shell unit.
6. Remains: android-shell (cap), then android-checks, driver UI rows, run E; the 403-vs-404 decision.

DONE 2026-12-09 09:22
