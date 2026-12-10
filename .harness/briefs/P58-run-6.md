# Brief P58-run-6: the simulation, done fully

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: P58-run-6 the simulation, done fully`.

Deliverable: .harness/units/P58-run-6.md

token limit 6 M (expected about 3 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Run PLAN §4.5 steps 6.0-6.5 on the engine P58-run-2 landed (starts when run-2's HANDBACK has a DONE line and its landing commit is on `build`). Seeds are fixed in the plan; a rerun of a step is the same run.

## How
- Build md-owner-host from the `build` tip in `C:/my-driver-work/p58-run-6/` through kit-queue.
- 6.1 in the distro with MD_PG_URL (database of its own, dropped at the end); 6.2-6.4 against a second md-server instance you start on 18180 with database `md_sim` (copy the 18080 instance's environment except the listen address and database; never restart 18080); `--restart-cmd` restarts only your instance; the PostgreSQL restart in 6.2 only if no other run uses PostgreSQL at that moment (check with the orchestrator's start message; else skip and say so).
- Run 6.2-6.4 only while no emulator run is active (the start message says so); 6.1 and 6.5 may run beside one.
- Every failure: keep the shrunk sequence and seed, append it to the regressions list in your deliverable (not to the repo file: you do not commit), and do not rerun until its cause is fixed by someone else.
- 6.5: one Haiku `test` helper builds `C:/my-driver-work/runs/P58-run-6/trace.csv` (id, tests found by grep of the id in `crates/**/tests` and `crates/**/src`, simulation property, emulator scenario from PLAN §12, status) for every id in `.harness/units/P58p-definition.md`; ids with nothing are listed "uncovered".

## Output
Deliverable: per step the command, seed, sizes, duration, resources (peak RAM of md-server, PostgreSQL, md-modelsim; C: free), SP1-SP10 results with evidence, NOT-IMPLEMENTED list, ramp breaking point (or "not reached at 800 households"), failures with shrunk sequences, trace summary counts (PASS / FAIL / OBSERVED / NOT-IMPLEMENTED / uncovered). `DONE <clock time>` last.
