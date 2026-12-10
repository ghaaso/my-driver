# Brief P58-run-7: emulator suite S1-S10

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: P58-run-7 emulator suite S1-S10`.

Deliverable: .harness/units/P58-run-7.md

token limit 10 M (expected about 5 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Run PLAN §6.2 S1-S10 with the rig of P58-run-5 (starts when run-5 has landed): every scenario on HH2, S1/S2/S4/S6 also on HH1 and HH3 (HH3 with a simulated third driver if run-3's N < 4). Standard AVD shape.

## How
- `ops/vm-test/emu-scenario.ps1` from the `build` tip, in `C:/my-driver-work/p58-run-7/`; debug APK built through kit-queue with `-PmdBaseUrl=http://10.0.2.2:18090` for S6 (md-faultproxy running on 18090), default otherwise.
- This run may restart the 18080 md-server for S6 (the orchestrator confirms in the start message that no other run uses it).
- Pass rule and flaky rule: PLAN §6.2 last paragraph. Per scenario: PASS/FAIL/OBSERVED per step and per DEFINITION id it lists.
- One S2 run with emulator `-tcpdump` to list every network host the app contacts (PLAN §12 row A7).
- Up to three Haiku `test` helpers for logcat FATAL/ANR extraction and step-log to id tables.

## Output
Deliverable: scenario × household table, per-id statuses, faults with evidence (screenshot, logcat line, server line), the host list, multi-driver M-checks seen again (PLAN §9), `index.html` path per scenario. `DONE <clock time>` last.
