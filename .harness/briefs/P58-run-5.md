# Brief P58-run-5: emulator scenario rig

Start line for the orchestrator: kind `build`, model **Sonnet**, effort **high**. Title: `build: P58-run-5 emulator scenario rig`.

Deliverable: .harness/units/P58-run-5.md (HANDBACK), plus the committed change on branch u/md-p58-emu

token limit 15 M (expected about 8 M, basis t7-0602)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Build the rig of PLAN §5 so that P58-run-7..9 run S1-S10 (PLAN §6.2) on emulators and the USB phone, repeatably. Starts after P55 DONE (it edits files P55 may have touched). Done returns: the rig landed, `look-multi.json` (run-4's steps) and S1 run once green on HH2.

## Scope (owns)
`ops/vm-test/emu-scenario.ps1`, `ops/vm-test/cdp.ps1`, `ops/vm-test/scenarios/emu/*.json` (+ route CSVs under `ops/vm-test/routes/`), `android/app/src/androidTest/java/cc/mydriver/app/E2eTest.kt` and `E2eSupport.kt` (new methods only where a native screen must be crossed), `android/app/build.gradle.kts` (the debug-only `-PmdBaseUrl` property, PLAN D9), `android/app/src/debug/res/xml/network_security_config.xml` (cleartext for 127.0.0.1 and 10.0.2.2, debug only), `data-test` attributes in `prototype/owner-ui` and `prototype/driver-ui` pages where text is ambiguous (no behaviour change; their JS tests must pass). Nothing else; the release build must be byte-for-byte unaffected in config (show `assembleRelease` config unchanged by diff).

## How
- Unit flow as P55 units (`.harness/briefs/P55-common.md` §Rules pattern): row `.harness/build-plan/md-p58-emu.json` (owns above; tests: S1 scenario run; basis t7-0602; limit_M 15), `kit-unit start md-p58-emu`, work only in `C:/my-driver-work/units/md-p58-emu`, Gradle `--no-daemon` through kit-queue, `kit-unit land md-p58-emu`.
- Read run-4's deliverable `.harness/units/P58-run-4.md` and its throwaway script for the selectors that worked.
- Step kinds, artifacts and measure step exactly as PLAN §5 and §7 list them; every wait a condition with a timeout; every emulator through kit-queue, one slot each; teardown in a `finally`.
- md-faultproxy comes from P58-run-2 (`md-faultproxy` bin); if run-2 has not landed, the `proxy` step reports NOT-RUN rather than blocking.

## Checks
1. `gradlew --no-daemon assembleDebug assembleDebugAndroidTest testDebugUnitTest` and the page JS tests pass.
2. `emu-scenario.ps1 ops/vm-test/scenarios/emu/S1-HH2.json` green; a deliberately wrong expected text in a copy of it shown failing.
3. `look-multi.json` runs to the end (verdicts not judged here).
Loop limit: three fix attempts on one check → `BLOCKED:` with the tail.

## Done criteria
HANDBACK at the Deliverable: files, commands, exit codes, landing commit, which PLAN §5 step kinds were verified on a device and which were not (with why), `DONE <clock time>` last. Skills: none (no Rust). Helpers: none.
