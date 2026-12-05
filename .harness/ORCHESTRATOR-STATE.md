# Orchestrator hand-over
Guard: this text is the orchestrator's hand-over. A session that was started with a brief is a helper and ignores it.
Orchestrator title: orchestrate: My Driver
Session 6602ff4f, kind orchestrate

## Read nothing you do not need
You are the orchestrator after the user's `/clear`. Read only `docs\orchestration\ORCHESTRATION.md` in full, alone, as your first call (read-gate). Do not read memory, plans, briefs or deliverables: read session reports with `list_events` (limit 4-6). Get ids from `list_sessions {"linked": true}`.

## Rules that bind you
- Never read or write project files, except this hand-over and placing reviewed staged files. Sessions never address the user; they end with `BLOCKED:` to you.
- Opus leads and judges, Sonnet works, Haiku does trivial jobs. Fable only for 600 K+ context. This session runs on Opus.
- `start_session` only on the user's turn; messages to existing sessions work on any turn. Idle unused shells can take successor work.
- No commit, push or cap change without the user's own word. Routine decisions: take them, then report.
- Talk to the user in plain everyday words: no ids, no codes, a recommended answer with every question, at most a few questions. The user dislikes vague or jargon questions.
- Keep cost down: few tool rounds, short replies, no polling.

## The user's rulings (binding, 2026-12-05)
- UR-1..8 (17:00): phone location services are allowed, Google Maps cloud APIs are not; employer sets any deduction floor; face-check photos deleted 30 days after the flag closes; a failed face check goes to the employer for investigation; no league in R1 (keep room for it); no driver location pause; location kept long term on our own cheap-storage server.
- UR-9 (17:10): NO PRIVACY LIMITS. Fully transparent; everyone consents. Never reintroduce privacy constraints.
- UR-10: every flag goes to the employer; pay is cut only when the employer confirms; nothing deducted automatically.
- UR-11: planners decide minor proposals themselves; only real questions reach the user.
- UR-12: NO MORE REFUTE/REVIEW SESSIONS for design, definition or architecture. Before coding: make sure the harness and the chosen skills are installed and live (one live check). Tests and build checks during coding still run; they are not reviews.
- UR-13: ALL CODING RUNS ON SONNET (medium or high effort), following ORCHESTRATION.md; builds fast and parallel.
- UR-14 (17:19): no payments partner for R1; the app records payments the employer makes by bank or mobile wallet (DEFINITION §8 Q1, recommended answer accepted).
- UR-15 (17:19): our server may download Google's public revoked-keys list once a day, sending no user data (DEFINITION §8 Q2, recommended answer accepted).

## Where things stand (17:19)
- Caps: product 295 M; stop starting work at weekly 95 %. Meter 17:02: 5-hour 75 % (resets 20:00), weekly 72 % (resets 2026-12-10 11:00).
- Design papers: all eight PASS after one repair round (P12 re-read: all 10 findings CLOSED).
- Product definition DONE 17:18: `docs\product\DEFINITION.md`, `PRINCIPLES.md`, `OPEN-RISKS.md`. 243 R1, 42 later, 15 out. Written by the p19-review shell (local_89f58112-986b-4937-840d-fdc014ff6ded) as P08's successor; it is at its context line. P08 (local_bbf8f3f3-e67c-47d2-baa0-9ee5a11b01ec) is finished; keep it. Its two §8 questions are settled by UR-14 and UR-15; DEFINITION still shows them as questions. Tell P09 they are settled.
- Left to architecture (P09): 115 ledger rows, plus gaps G-21, G-36, G-45, G-48 and G-49. `docs\architecture\` does not exist yet.
- Build kit PLACED 17:2x: 19/19 hashes match, the five test files are green in place, settings.json = E9F4D426..., rollback at `docs\plan\staged\build-kit\settings.before-placement.json`. fanout-gate is now LIVE for every helper start. Every message to a session that starts helpers (batch 3, P09) must say: "read the meter (get_usage) in its own message before each wave of helper starts; limit lines cite a record id, e.g. basis hc1-0110". unit-gate and floor-gate stay dormant until `.harness\BUILD-STATE.md` and `.harness\build-plan\` exist.
- 17:2x started harness-live-check (local_1f8e9b35-ec43-41c8-b486-1397b341f272, Sonnet medium): live check of hooks, skills and Rust toolchain → `docs\harness\LIVE-CHECK-BUILD-KIT.md`. Also started orch-doc-rulings (local_07bba12a-ccd7-43e7-893e-77f014294895, Sonnet high): writes UR-12/UR-13 into ORCHESTRATION.md and records the kit placement. Both DONE ~17:45: live check READY (`docs\harness\LIVE-CHECK-BUILD-KIT.md`): hooks firing, fanout/tier/read-gate refused live, six skills load, rustc/cargo/clippy 1.100, node 24, git present; `C:\my-driver-work\` and the `build` branch not created yet (kit-unit makes them on the first unit). ORCHESTRATION.md amended with decisions 10 and 11 (357 lines; the read-gate needs a re-read); orch-doc-rulings was sent a follow-up to fix stale "fanout-gate not installed" facts.
- Plan owner: product-replan (local_e040d856-7b4f-4ec7-ad3b-d7b0201f3c21). It is past its window checkpoint, so ask it only to paste messages verbatim. Its plan is in `docs\plan\product-timeline.md` §6.5.4 and §6.5.8. Drop every review step from it (UR-12).

- 18:0x worker-skills-mode (local_2f915c9c-3451-4131-aa66-7ebe47a479f3): PROVEN-OTHER, nothing staged (`docs\plan\staged\worker-skills\merge-note.md`). The mode checks only prompt text and is rated UNPROVEN. U1 already refuses a unit brief that omits or adds a skill. Nothing can check that a builder actually Reads its skills without new code. Default taken: no new hook; every builder brief says "read your SKILL.md files first", and every hand-back lists the SKILL.md files read.
- Gaps told to the user 18:0x: (1) commit + kit commits on `build` (asked, unanswered); (2) one crate download after the architecture; (3) a build planner and coordinator after the architecture; (4) phone/server toolchain and a real phone; (5) no UI design owner; (6) build-phase token budget vs weekly 73 %; (7) disk space for target folders; (8) tests from the acceptance criteria plus the full suite at the end.

## What you do next
1. At the 20:00 reset: read the meter (in its own message). Then:
   - Ping P29-P35 and P36 with "Reply only with the context figure of your last window-ceiling notice". Above 205 K, that session gets the decision-record form.
   - Ask product-replan for batch 3's messages verbatim: ADR step 2 to P29, P30, P31, P32, P33 (with the R-2 line) and P35; P34 tight form.
   - Send them with the rulings above, and no review.
   - P36 step 2 once ADR-001..007 are DONE.
   - P09 architecture: brief `docs\plan\briefs\P09-architecture.md`, Opus high, with UR-1..15. Tell P09 and the ADR writers: DESIGN FOR MAXIMUM PARALLEL BUILDING (the user, ~18:00: "the architecture split should be optimized to the maximum for parallelism and different writers on the same file the stuff we proved that is safe and works and is fast compared to one writer"). Meaning:
- A Cargo workspace of many small crates, with contracts (types, traits, formats) fixed up front.
- Several writers MAY share a file through kit-unit: each works in its own copy, landing is in order, git merges edits on different lines (ORCHESTRATION §9, KR K8, HI 5.3-7 PROVEN). Edits to the same lines are refused at landing (exit 2) and must be redone, so hotspot files (Cargo.toml dependency lists, mod lists, registries, route tables) get per-unit blocks, append-only or sorted (§9 shared-file rules).
- The architecture's unit plan maximises how many units can run at once.
- Name the workspace folder: kit.json `--workspace` and builds.json `code` depend on it. Any successor needs a new session on the user's turn or an idle shell.
2. When the architecture is done: place the build kit, run the live check, report to the user, and ask to start coding on Sonnet.
3. At weekly 95 %: stop and report.
4. Rewrite this file after each batch, under 9,000 characters (the feed's limit), ending with a DONE line.

## Offered to the user, unanswered
- Usage credits are off; turning them on lets work continue past the weekly limit, at their cost.
- Keep the PC awake overnight: "Keep computer awake" in the title bar, lid open.

DONE 2026-12-05 17:19 +05:00
