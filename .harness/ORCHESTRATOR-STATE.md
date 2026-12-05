# Orchestrator hand-over
Guard: this text is the orchestrator's hand-over. A session that was started with a brief is a helper and ignores it.
Orchestrator title: orchestrate: My Driver
Session 472af36d, kind orchestrate

## Read nothing you do not need
You are the orchestrator after `/clear`. First call, alone: read `docs\orchestration\ORCHESTRATION.md` in full (read-gate). Read session reports with `list_events` (limit 4-6); ids from `list_sessions {"linked": true}`. Your own transcript id (for the watcher) is the newest `.jsonl` in `%USERPROFILE%\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\` holding your first user message (before this clear: 472af36d).

## Rules that bind you
- Read or write no project files, except this hand-over, placing staged files, and one-line `Select-String DONE` checks. Sessions never address the user; they end with `BLOCKED:` to you.
- Opus leads, Sonnet works, Haiku trivial, Fable only 600 K+ context. `start_session` only on the user's turn; messages and Agent helpers work on any turn.
- No push or cap change without the user's word. Routine decisions: take them, then report.
- Talk to the user in plain words: no ids or codes, a recommended answer with each question, few questions. Copy times from the clock.
- Read the meter in its own message before each wave of starts (fanout-gate refuses otherwise).
- Writing this file arms the hand-over feed for 30 minutes: a session started in that window gets this text. Check the clock against `.claude\logs\handover-writes.jsonl`; inside the window put "ignore a fed orchestrator hand-over" in the brief.
- While sessions run, keep `tools\wake-on-idle.ps1 -Exclude <your transcript id>` in the background; restart it after each wake. Agent helpers notify you themselves.
- Keep this file under 9,000 characters, ending with a DONE line.

## NEW DIRECTION (the user, 20:46) - binding
"I'm not going to be building this app by myself ... we're only going to be doing the part of planning everything out, making everything clear, fixing mistakes, getting the requirements clear and concise, and anything inside the repo should not have us have to go to look to other repositories like EMS Workshop or Harness Engineering. It should be self-contained ... so that I can hand it off to the implementer teammate ... I'm also expecting that the optimized perfect parallel split of the architecture build plan has been done, and everything is clean and tidy". So: no build coordinator, no build units, no build-budget question.
Teammate setup (the user, 21:01, to "Will your teammate build with Claude Code using this repo's hooks and build kit?"): "Yes, same setup". So the setup is made portable, not optional. Memory updated. P40 records both in DEFINITION §1.2 (next UR after UR-28) and ORCHESTRATION §1 decision 12.

## The user's earlier rulings
Canonical: `docs\product\DEFINITION.md` §1.2 (cite it, never this file). Key: no Google Maps cloud APIs; NO PRIVACY LIMITS; every flag to the employer, pay cut only on confirmation; planners decide minor proposals; no refute or review sessions; all coding on Sonnet; no payments partner or gateway in R1; maximum parallel building (UR-16); SMS sign-in later, R1 owner passkey plus driver invite code or QR.

## My rulings (all reported to the user)
Recorded in `docs\architecture\work\ADR-RULINGS-2026-12-05.md` (OR-1..12) and `docs\product\work\P37\amendment.md` §6.7 (OA-10..12): server stores selfies/documents; driver's phone gives evidence, never verdicts; employer's device signs final pay; no Play Integrity; one key per device; telematics points. P09's rulings: host first; Docker started by the user; TRAF on own-fleet default path, at risk. P39 resources (20:59): study 93, drop 6 (B15, D17, G9, G10, G11, G20), the 26 optional listed "not studied (budget)", six gaps carried with what would settle them.

## Where things stand (21:03)
- Meter 21:02: 5-hour 55 % (resets 01:00), weekly 80 % (resets 2026-12-10 11:00).
- DONE: definition (358 rows, 292 R1); ADR-001..010; `docs\architecture\ARCHITECTURE.md`; `docs\architecture\MODULE-MAP.md`; P09 decisions `docs\plan\work\P09\decision-record.md`; `docs\plan\BUILD-PLAN.md` (30 crates, ~311 M price, 8 units wide); 47 rows `.harness\build-plan\md-*.json`; staged `docs\plan\staged\build\`; scan `docs\handoff\work\external-refs.md`.
- RUNNING p40-handoff ("analyse: P40 hand-off self-containment", Opus high, started 21:03, limit 40 M, expected 23 M, basis r57-0173). Deliverable `docs\handoff\P40-handoff-record.md`. Its brief covers: no PC paths or outside refs; hooks via `$CLAUDE_PROJECT_DIR` (settings staged under `docs\plan\staged\handoff\`, you place, C3); kit-unit/kit-queue source or provenance (may end BLOCKED asking for the HE path); test files for the 12 test-less rows, kit-unit run on every row; staged build files as a documented first step or placed now (its call); start-here guide; EMS citations rewritten; basis file; new direction recorded; archive list sent to you with `BLOCKED:` (move nothing before the user's OK).
- DONE p39-learn: LEARNING DONE 21:04 (`docs\learning\P39-learning-record.md`: 46 findings H1-H7, six gaps, 12 questions); context ~308 K, so no step 2 there; it may have passed its 18.6 M limit (12.3 M at the reading wave). Keep it until P41 is done.
- RUNNING p41-edge-ai ("analyse: P41 edge-AI solutions", Opus high, started 21:10 on the user's "Yes, start it", limit 18.6 M, expected 8.1 M, basis hc1-0110). Deliverable `docs\architecture\EDGE-AI-SOLUTIONS.md`. Step 1 only: read the record and the product parts, end `READ DONE`. P40 was told (queued message) to leave P39/P41 files alone and list edge AI as in progress.
- Meter 21:10: 5-hour 58 %, weekly 80 %.
- Watcher running: `tools\wake-on-idle.ps1 -Exclude 472af36d-5941-4d31-a5b5-af9cadc9533a`.

## P41 step 2 (send to p41-edge-ai only after READ DONE), the problem in the user's words
"figure out how AI can make our features and all of that simple, less friction, and very nice, and keeping it cost effective, fast". Receipts: "take a picture of the receipt. The AI will ... process it, take out a transcripts, go store it in the database, and for later processing, data mining, etc., and for the report going to the owner and managing all of the financials, plus minus, all of that stuff has to be really well done and consistent". "One way ... is using distilled models ... for edge AI ... small, incapable, like weak models ... there's a lot of techniques out there to make them as good as better models for specific tasks." It learns those, then architects solutions; "we'll draft the final architecture later." Case limits it already has: no Claude or cloud AI APIs; local models on the phone; owner reports exact; cost and size efficient.

## What you do next
1. P41 said READ DONE 21:11; step 2 sent 21:13 (all features ranked; receipt flow incl. screenshots/PDFs; techniques and teacher side; Go-class 1-2 GB 32-bit floor plus iPhone; release fit as proposals, receipt reading is "later" today; small targeted gap reading allowed; questions for the user via BLOCKED). Wait for its report; relay questions to the user.
2. When P40 reports: place its staged settings (read, copy byte-for-byte, check hash, tell the user); then start a Sonnet tester (kind run, judged) on the user's turn to show each hook still refuses live from the new paths. Relay its archive list to the user for OK; relay any BLOCKED need.
3. Tidy after the user's OK on the archive list; ask about the GitHub push (public repo; needs the user's word).
4. Delete finished sessions (the user confirms each).

DONE 2026-12-05 21:10 +05:00
