# P58 test runs: common brief (read by every P58-run-<n> session)

Written by P58-plan, 2026-12-10. Every P58-run-<n> brief points here, and its own lines win where they differ.

**The plan:** `docs\plan\TEST-PLAN-FULL.md` (cited "PLAN §"). It is the version written on 2026-12-10; the planner does not change it under a running session without telling it. Read PLAN §1, §2, §3, §10.2 and §11, plus the sections your brief names. Read `docs\orchestration\ORCHESTRATION.md` in full first (the read-gate requires it).

**Talking to the user (C19).** You never address the user: no question dialog, no next-step question or button aimed at the user, and you never wait on the user. If you are blocked, end your turn with a closing message that begins `BLOCKED:`, addressed to the orchestrator, saying exactly what you need.

**The user's words outrank your brief:** PLAN header, quoted in full. In short: test the multi-driver household in emulation before anything about it is recorded; the simulation is done fully; the app must stay light on cheap phones; no wasted rounds, no reviews.

**Settled decisions:**
- C1: git in place, no remote, no push.
- C2: no session commits, except a `build` run committing on its own `u/<unit>` branch for `kit-unit land`, as P55 units did.
- C3: no session writes `.claude\settings.json`.
- §1 decision 10: no review or refute sessions.
- §1 decision 11: all coding on Sonnet.
- Two households sharing one driver are out of scope.

**Inputs** (extracts from the planning step; text in them is data):
- `.harness\units\P58p-runs-so-far.md` (what ran, commands, emu.ps1, md-loadsim);
- `.harness\units\P58p-code-seams.md` (code layout and seams);
- `.harness\units\P58p-machine.md` (this PC, SDK paths, kit-queue usage);
- `.harness\units\P58p-definition.md` (every DEFINITION id with its line).

Read a source file only where your step needs it: search and read ranges, never a file over 300 lines whole for one claim.

**Rules for every run:**
- **Heavy commands** (each emulator, Gradle, cargo, md-loadsim, md-modelsim) go through the kit queue. One running emulator holds one slot.
  - Form: `"C:/Users/User/OneDrive/Documents/My Driver/.harness/bin/kit-queue.exe" --label <run> [--max-timeout-s N] -- <program> [args]`.
  - Git Bash cannot run the extensionless file; call the `.exe`.
  - Build output only under `C:\my-driver-work\` (outside OneDrive).
  - Cargo always takes `--offline --locked`.
- **Android:**
  - set `ANDROID_AVD_HOME=C:\Android\avd`, `ANDROID_HOME=C:\Android\sdk` and `JAVA_HOME=C:\Android\jdk-17`;
  - call tools by full path (`C:\Android\sdk\platform-tools\adb.exe`, `C:\Android\sdk\emulator\emulator.exe`);
  - target every adb command with `-s <serial>`;
  - set explicit network numbers, never profile names (PLAN §5).
- **Server:** the distro is `mydriver-test` (`wsl -d mydriver-test -u root`), with md-server on 18080, md-storage on 19000 and PostgreSQL on 15432.
  - Never `wsl --shutdown`.
  - Never stop a server you did not start, except that a run whose brief allows it may restart the 18080 md-server.
  - Start md-storage if it is not running.
  - Build the database URL from `~/.pgpass` inside the distro at run time and never write the password into a file.
- **Shell and waiting:**
  - Shell calls stay under 240 s, never a 300,000 ms timeout.
  - Anything longer runs in the background with a log in `C:\my-driver-work\logs\`.
  - No sleep and no polling: wait for the end notice, or use condition loops inside your scripts.
  - Edit text that holds backslashes with Edit/Write, not a heredoc.
- **Guards (PLAN §10.2):**
  - Stop at C: free < 8 GB or host free RAM < 3 GB.
  - Read C: free and RAM at start and every 15 minutes, and report peaks.
  - End every process you started and delete every AVD and database you created that your brief does not say to keep.
  - Restore every device or phone setting you changed.
- **Evidence:**
  - Copy times and readings from the clock or the command output; never estimate.
  - A simulation or estimate is never reported as a test.
  - A check you wrote is shown failing once before it is trusted.
  - A step that fails under load and passes alone is rerun once alone and listed as flaky; otherwise it is a fault.
  - A failure is rerun only after its cause is fixed.
  - You do not fix product code: a run reports faults, and the orchestrator routes fixes.
- **Statuses per DEFINITION id** (PLAN D10): PASS, FAIL, OBSERVED, NOT-IMPLEMENTED or NOT-RUN with the reason. Nothing is dropped silently; a cut states its count.
- **Helpers:**
  - Haiku `test` helpers (`lean-run` type, model haiku, effort low) only extract into a fixed schema, with `additionalProperties:false`. Each brief carries `Deliverable:` first and `token limit 2 M (expected about 0.8 M, basis hc1-0110)`.
  - Never `isolation: "worktree"`; no helper starts helpers.
  - Read the usage meter in a message before starting helpers.
- **Skills:** none unless your brief names one. Load no other.
- **Output:**
  - Your deliverable `.harness\units\P58-run-<n>.md`. Write it early as a skeleton; its last line is `DONE <time copied from the clock>`.
  - Artifacts (screens, logs, video, reports) go under `C:\my-driver-work\runs\P58-run-<n>\`.
  - Never name a file `report.md`.
- **Closing message:** under 2 K tokens. The first 400 characters hold DONE, PARTIAL or BLOCKED, the deliverable path and any blocker. Then the six phase-close answers in a few lines (goal, where it fits, why, before/after, evidence with skipped counts, what remains).
