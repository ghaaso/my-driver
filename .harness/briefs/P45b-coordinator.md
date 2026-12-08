# Brief P45b-coordinator: integration build coordinator (wave 1)

Start line for the orchestrator: kind `build`, model **Sonnet**, effort **high**. Title: `build: integration coordinator`.

Deliverable: .harness\units\P45b-coordinator.md

token limit 6 M (expected about 3 M, basis r57-0173)

**Talking to the user (C19).** You never address the user: no question dialog, no next-step question or button aimed at the user, you never wait on the user. If blocked, end your turn with a closing message that begins `BLOCKED:`, addressed to the orchestrator, saying exactly what you need.

**User decisions settled** (they hold without confirmation):
- The user's words of 2026-12-08, in order (they outrank this brief): (1) "i think the ui and the backend is done if not all pushed to github push it, backend was done by teammate. We have to plug and wire it up, test it with virtual machines etc no wasteful testing or reviews, then host this on my own pc instead of renting services, will do through cloudflare tunning snice we dont have a static ip" (2) "my teammate wont be doing shit we'll have to handle everything thats left work accordingly i approve" (3) "start the builders as soon as the plan is done, also the devoops testing and running vms to simulate and run multiple users to catch if the app misbehaves"
- D1 (taken by the orchestrator under words 2 and 3): `cargo fetch --locked` on this PC (Windows), the project's own `Cargo.lock`.
- D2: the owner host with a software key is built as the default path, marked "for testing".
- ORCHESTRATION §1 decisions 10 and 11: no review sessions; all coding on Sonnet. C3: never write `.claude\settings.json`.
- Commits: the orchestrator's start message authorises the one setup commit S0 below on branch `build` and the merges `kit-unit land` makes; nothing else is committed and nothing is pushed.

## 1. Goal

Run wave 1 of `docs\plan\INTEGRATION-PLAN.md` section 0 "First wave" (read section 0 in full, then §3.1 and §4; section 0's K6', K8 and K9 replace §3.1's K6; read ORCHESTRATION.md in full first, a hook requires it): set up, start the three builders as lean-build helpers, land them in order, record each result. Done returns: each unit landed (or why not), the landing log lines, and whether the Windows build route held (W1) or the WSL fallback is needed.

## 2. Steps

S0, before any start, in the main checkout:
1. `cargo metadata --offline --locked --format-version 1 > NUL` in the repo exits 0 (D1 has run). If not: `BLOCKED: D1 fetch missing` with the error tail.
2. Write `.gitattributes` at the repo top with exactly two lines: `# Rust and shell sources are LF in every checkout (INTEGRATION-PLAN First wave, W2)` and `* text=auto eol=lf`.
3. In `.harness\kit.json` set `"copies_dir": "C:/my-driver-work/units"` (nothing else changed).
4. Commit on `build` only these paths: `.gitattributes`, `.harness\kit.json`, `.harness\build-plan\md-x-int-*.json`, `docs\plan\INTEGRATION-PLAN.md`. Message `integration: wave 1 setup (gitattributes, copies_dir, rows, plan)` with the attribution line your session prompt gives.
5. Write your state file `.harness\INTCOORD-STATE.md`: `Session <first 8 characters>, kind build`, `Cap 15 M tokens` (your 6 M plus wave 1's 9 M), units table, meter, next step.

S1, starts: read the usage meter in a message of its own; in the next message, for each unit in "First wave": `.harness\bin\kit-unit.exe start <unit>`, then `git -C C:/my-driver-work/units/<unit> ls-files --eol crates/md-ffi/tests/it/surface.snap` must show `w/lf` (else stop: `BLOCKED: copies are not LF`). Start each builder as `subagent_type: lean-build`, description `build: <unit>`, model `sonnet`, effort as the section says. Its prompt: `Deliverable: C:/my-driver-work/units/<unit>/` first line; the limit line of the section; a `Skills:` line with the row's letters and the SKILL.md paths; the row file path; the plan sections it reads; its one check command; "cargo only through `.harness\bin\kit-queue.exe --label <unit> --timeout-s 1500 -- cargo ...` with `CARGO_TARGET_DIR=C:/my-driver-work/target-<unit>`, in the background with a log when it may pass 240 s"; "write `C:/my-driver-work/units/<unit>/HANDBACK.md` with the check's last lines and exit code, then a DONE line last"; "commit your work on your unit branch in your copy (kit-unit lands the branch)"; "never address the user". Record each agent id in your state file in the same message as its start.

S2, landing, one at a time: `md-x-int-wingate` first, then `md-x-int-skel` (its landing runs the whole workspace on Windows; it needs wingate landed), `md-x-int-ui-bridge` whenever green. Land with `.harness\bin\kit-unit.exe land <unit>`. After the ui-bridge landing, rerun `node prototype/owner-ui/test/bridge.test.mjs` in `C:/my-driver-work/units/_landing` (the landing check runs nothing for a non-Rust diff) and record the exit. After a unit lands, delete its target folder (disk: 76 GB free at 22:33, one target is several GB).

S3, the W1 decision: if wingate reports a Windows failure that is not a unix-only API, `sh`, `psql` or `pg_dump`, do not land it; end with `BLOCKED: W1 fallback needed` and its list of failing tests (file:line, first lines). The orchestrator then starts the WSL route of "First wave" W1.

## 3. Output

`.harness\units\P45b-coordinator.md`: per unit the agent id, limit, tokens at end (from its notification), check exit, landing line (exit, merge, tip), and anything not done; `DONE <clock>` last. Later waves come by message from the orchestrator with the plan's later sections; do not start a unit not in "First wave" without that message.

## 4. Must not touch

`.claude\settings.json`, `docs\ops\HOME-HOSTING.md`, the plan and the rows (report defects in them; P45b owns them), any crate file (builders own them). No review helper. No `isolation: "worktree"`. Shell calls under 240 s; longer runs in the background with a log; no polling, no `sleep`.

## 5. Skills

Load none (you write no Rust); each builder loads only the skills its row names, by SKILL.md path. Load no other skill.

## 6. Closing message

Under 2 K tokens. First 400 characters: DONE / PARTIAL / BLOCKED, the output path, blockers. Then the six phase-close answers (ORCHESTRATION §7).
