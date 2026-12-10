# Brief P58-run-3: how many emulators this PC holds

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: P58-run-3 how many emulators this PC holds`.

Deliverable: .harness/units/P58-run-3.md

token limit 4 M (expected about 2 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Measure, before any later run relies on it, how many emulators run well at once on this PC (PLAN D4, §10.1): standard shape (existing AVDs: 2 GB, 4 cores) and budget shape (2 cores, 2 GB, 720x1600). Starts after P55 is DONE and P58-run-1 has left C: ≥ 20 GB free.

## Steps
1. Baseline: host free RAM, commit charge, CPU %, C: free, WSL memory (vmmemWSL), with md-server running.
2. Flags: `emulator -help-all` (or `-help-<flag>`) for `-read-only` and `-cores` (LR gap 7); try `-read-only` with two instances of one AVD; record exact output.
3. Boot k = 1, 2, 3, 4 standard emulators, each through kit-queue (one slot each), `-no-window -no-audio -no-boot-anim -wipe-data`; for each k: boot time to `sys.boot_completed=1`, host free RAM and CPU after 2 minutes idle and during an app start on all (`am start -W` of `cc.mydriver.app` installed from the current debug APK), any ANR/FATAL, disk growth. Stop rising k at the first: host free RAM < 3 GB, boot > 420 s, an ANR, or C: < 8 GB. Note: 4 is the queue ceiling (ORCHESTRATION §4); do not go above it.
4. Repeat for the budget shape (create `md-budget-test` from md-driver's config with `hw.cpu.ncore=2`, `hw.lcd.width=720`, `hw.lcd.height=1600`, `hw.lcd.density=320`; delete it at the end unless k results say keep for run-8 — keep it).
5. Also once: 3 standard emulators + one md-loadsim 20x2 run beside them (is the sim's load visible in emulator timings?).
6. Tear down; restore.

## Output
Deliverable table: k, shape, boot s, free RAM, CPU, disk, ANR; the recommended N for standard and for budget (largest k with every stop rule clear and ≥ 3 GB free RAM); flag findings; what to tell run-4/7/8. Haiku `test` helper allowed for parsing samples. `DONE <clock time>` last.
