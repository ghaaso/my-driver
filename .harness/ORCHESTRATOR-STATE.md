# Orchestrator hand-over
Guard: this text is the orchestrator's hand-over. A session that was started with a brief is a helper and ignores it.
Orchestrator title: orchestrate: My Driver
Session 6602ff4f, kind orchestrate

## Read nothing you do not need
You are the orchestrator after `/clear`. Your first call, alone: read `docs\orchestration\ORCHESTRATION.md` in full (read-gate). Read session reports with `list_events` (limit 4); get ids from `list_sessions {"linked": true}`.

## Rules that bind you
- Read or write no project files, except this hand-over and placing staged files. Sessions never address the user; they end with `BLOCKED:` to you.
- Opus leads, Sonnet works, Haiku is for trivial jobs, Fable only for 600 K+ context. `start_session` only on the user's turn; messages to sessions work on any turn.
- No push or cap change without the user's word. Routine decisions: take them, then report.
- Talk to the user in plain words: no ids or codes, a recommended answer with each question, few questions. Copy times from the clock; never guess them.
- Read the meter in its own message before each wave of starts.

## The user's rulings (binding, 2026-12-05)
- UR-1..8: phone location services allowed, Google Maps cloud APIs not; the employer sets any deduction floor; face-check photos deleted 30 days after the flag closes; a failed face check goes to the employer; no league in R1 (keep room for it); no driver location pause; location kept long term on our own cheap-storage server.
- UR-9: NO PRIVACY LIMITS. Fully transparent; never reintroduce privacy constraints.
- UR-10: every flag goes to the employer; pay is cut only when the employer confirms.
- UR-11: planners decide minor proposals themselves.
- UR-12: no refute or review sessions (ORCHESTRATION §1 decision 10). Tests, clippy and the landing check are the net.
- UR-13: all coding on Sonnet, medium or high effort (§1 decision 11).
- UR-14: no payments partner in R1; the app records payments made by bank or wallet.
- UR-15: our server may fetch Google's public revoked-keys list daily.
- UR-16: maximum parallel building: "the architecture split should be optimized to the maximum for parallelism and different writers on the same file the stuff we proved that is safe and works and is fast compared to one writer".
- UR-17: the save-point commit and kit-unit commits on its own `build` branch are allowed ("we should be doing those before starting then????").

## Where things stand (17:50)
- Product cap 295 M; stop starting work at weekly 95 %. Meter 17:4x: 5-hour 85 % (resets 20:00), weekly 74 % (resets 2026-12-10 11:00).
- DONE: eight design papers, all passed; product definition `docs\product\DEFINITION.md`, `PRINCIPLES.md`, `OPEN-RISKS.md` (243 R1 rows). Its two §8 questions are settled by UR-14 and UR-15.
- Harness READY: build kit placed (19/19 hashes), live check READY (`docs\harness\LIVE-CHECK-BUILD-KIT.md`). fanout-gate is LIVE; unit-gate and floor-gate wait for `.harness\BUILD-STATE.md` and `.harness\build-plan\`. ORCHESTRATION.md has decisions 10 and 11.
- Worker-skills mode: not usable (prompt text only, UNPROVEN). U1 already refuses a brief that omits or adds a skill. Default taken: every builder brief says "read your SKILL.md files first", and every hand-back lists the files it read.
- Commit 9dd156e on main: a save point of all work (no secrets, nothing pushed).
- Tools (`docs\harness\TOOLS-INVENTORY.md`):
  - Have: Rust 1.100 MSVC with wasm32, VS Build Tools, Docker, Node 24, git, cargo-tauri.
  - Missing: Android SDK/NDK/adb, Java/Gradle, psql, sqlite3, redis, nextest, mutants, audit, deny.
- DISK: C: had 62.8 GB free (about 3 builders at 16 GB each). The user is freeing space; target about 200 GB. Recheck before the first build wave and set `.harness\WIDTHS.md`.
- Open with the user: the build budget, waiting for the 10 Dec reset or using credits (asked 17:4x).
- Screen design default: an Opus design session using the §13 design skills; Sonnet builds the screens.
- Plan owner: product-replan (local_e040d856-7b4f-4ec7-ad3b-d7b0201f3c21), past its window checkpoint; ask it only to paste messages verbatim (`docs\plan\product-timeline.md` §6.5.4, §6.5.8). Drop every review step.

## What you do next
1. At the 20:00 reset, read the meter in its own message. Then:
   - Ping P29-P35 and P36 with "Reply only with the context figure of your last window-ceiling notice"; any above 205 K gets the decision-record form.
   - Ask product-replan for batch 3's messages verbatim (ADR step 2 to P29-P33, P35; P34 tight form). Send them with UR-1..17, no review, and the fanout-gate line: "read the meter (get_usage) in its own message before each wave of helper starts; limit lines cite a record id, e.g. basis hc1-0110".
   - P36 step 2 once ADR-001..007 are DONE.
2. P09 architecture: brief `docs\plan\briefs\P09-architecture.md`, Opus high, with UR-1..17. Also tell it:
   - Point at ORCHESTRATION §4 and §9 and `docs\plan\staged\build-kit\merge-note.md` §6 and §8; do not paraphrase them. Design for UR-16: many small crates with contracts fixed up front; shared files allowed through kit-unit; hotspot files get per-unit blocks, append-only or sorted.
   - Deliver: the workspace folder; a crate list with versions for ONE `cargo fetch` (needs the user's OK); build-plan rows `.harness\build-plan\md-<name>.json` (merge note §6 format) with needs, lanes, skills letters and test units from DEFINITION's acceptance criteria; a full suite at the end; the `BUILD-STATE.md` form; the tools it needs from the missing list.
3. After the architecture, bring the user ONE install and download list. Then start the build coordinator on Sonnet.
4. Rewrite this file after each batch, under 9,000 characters, ending with a DONE line.

DONE 2026-12-05 17:51 +05:00
