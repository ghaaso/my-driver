# P55-STATE: integration coordinator 4

Session 4377bab3, kind build
Cap 1000 M tokens (the user, 2026-12-09 about 21:40: the usage meter is the limit)

## Work in hand
Phone path fix wave. The merged tip is checked out in C:/my-driver-work/units/_landing (build 0b8fc69 at the first final run; 988eb6b after another session landed md-p58-sim). Units: signup, tests, vmsetup (landed), profile (found on the first emulator run, started 06:5x). Common brief `.harness\briefs\P55-common.md`; rows `.harness\build-plan\md-x-int-w4-*.json`. After the profile unit lands: rebuild the library, Gradle, rerun E1-E4 on two emulators once. Deliverable `.harness\units\P55-coordinator.md`, DONE line last.

## Causes found (coordinator, from code)
1. E2 400: android Attestation.kt `ServerNonce.fetch` sent POST /v1/auth/nonce with `headers: {}`; md-server routes.rs:1079-1090 `require_idempotency_key` answers 400 without Idempotency-Key. Fixed by signup.
2. int_ffi_app_001: a temporary `Tmp` dropped before `sign_up` (test fault). Fixed by signup.
3. E3c (new, first emulator run 06:46-06:5x): the owner never gets the driver's profile decision. md-owner replica.rs:318-320 makes the Profile decision only from a driver-authored `TermsAccepted`, which the driver writes at `contract_sign` (md-driver duty.rs:503-507), after the owner accepted; `send_profile` writes only the `profile_sent` DriverAction (duty.rs:111, :480). Unit md-x-int-w4-profile.

## Units
| Unit | Agent id | Limit | Items | Status |
|---|---|---|---|---|
| md-x-int-w4-signup | ad83100ab5fe5dbee | 8 M | nonce Idempotency-Key; int_ffi_app_001 | LANDED c903f63 (tip 6f63525) |
| md-x-int-w4-tests | aa7012b8beebf3f08 | 6 M | ops_scripts_inv_003; server_metrics_inv_006; load_inv_002 | LANDED 0b8fc69 (tip 51f49a1) |
| md-x-int-w4-vmsetup | a0e0830a55de7191c | 6 M | MD_PG_URL password; md-storage on 19000; ensure services | LANDED da77db8 (tip 4c0cb34) |
| md-x-int-w4-profile | a6429023e817c4f3d | 8 M | owner Profile decision from `profile_sent` | started (second try: if E3 still fails for a new cause, record with evidence and stop) |

## Final run so far (merged tip, logs in C:/my-driver-work/logs/p55-final-*)
- Full suite in the distro (`--include-ignored`, skipping ndk_inv): 704 passed, 3 failed: x_load load_inv_001-003 "needs MD_SLOW=1" (the include-ignored flag switched them on; not a product fault); md-server `it` rerun without the flag: 108 passed, 0 failed, 53 ignored. int_ffi_app_001 ok, ops_scripts_inv_003 ok in the suite.
- build-lib.ps1: exit 0 (first attempt was cut when the distro stopped at about 06:3x; rerun ok).
- Gradle `assembleDebug testDebugUnitTest`: exit 0, 26 unit tests, 0 failures; `assembleDebug assembleDebugAndroidTest` exit 0.
- Emulators (md-owner API 35, 2531956 kB MemTotal; md-driver the same): E1 PASS both; E2 PASS (owner signs up, passkey, codes, WebView, enrolled); E3a/E3b PASS; E3c FAIL (cause 3).
- Server swapped to the merged-tip release build (sha256 prefix 3c8913cd7759); the original is backed up as /root/md-server.p55-orig in the distro (prefix 1d8d1bb0a1e1); restore at the end.
- Meminfo: the app process dies when an instrumented test ends, so the figures come from a sampler during the tests (C:/my-driver-work/logs/p55-meminfo-samples.csv) plus a relaunch.

## Meter
Reading 2026-12-10 about 06:55 local: 5-hour 82 % (resets in 39 min), weekly all models 24 %, weekly Fable 20 %. Keep-awake: request denied by the app's classifier; no hold.

## Next step
Wait for the profile unit; `kit-unit land md-x-int-w4-profile`; rebuild lib (`ops\android\build-lib.ps1` in _landing), Gradle assembleDebug assembleDebugAndroidTest --no-daemon, rerun `run-emu.ps1` through kit-queue with a per-emulator sampler; then restore the server binary, stop services, remove scratch, write the deliverable.
