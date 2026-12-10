# Brief P58-run-8: cheap-phone shape against P56's bars

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: P58-run-8 cheap-phone shape against P56's bars`.

Deliverable: .harness/units/P58-run-8.md

token limit 6 M (expected about 3 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Run PLAN §7 on budget-shaped emulators for owner and driver, and judge every P56 bar an emulator can judge. Starts only when `.harness/units/P56-phone-requirements.md` ends with a `DONE` line (else `BLOCKED:` naming it) and run-7 is finished (they must not overlap).

## How
- Shape from P56's budget class (RAM, heap, screen); cores 2 (`-cores 2` if run-3 found it, else `hw.cpu.ncore=2`); API 35 image (the only one; if P56 names a lower level, record "not shown on that level", PLAN O3).
- Flows S1, S2, S4, S6, S7 on HH2 (owner + driver on budget AVDs, second driver simulated) with the rig; then the heavy household: budget owner + 3 `md-driver-sim` drivers backfilling 90 days (PLAN §7; if the backfill exceeds 60 minutes, stop at the days reached and say so).
- Measure exactly as PLAN §7 lists; every 30 s during each flow; copy readings.
- Do not run beside the simulation soak or any other emulator run.

## Output
Deliverable: bar × device table (P56 bar id, measured, PASS / FAIL / "phone only"), memory timelines, heavy-household sync time and data size, faults. `DONE <clock time>` last.
