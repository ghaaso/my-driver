# Brief 04: install-audit

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **high**. Title: `run: install-audit`.

This is a departure from the documents' routes, approved by the user on 2026-12-05 (timeline Part 0 A11). Harness-kit ORCHESTRATION.md §1 routes audits (kind `refute`) to Opus only. The user chose Sonnet at high effort for this session. It starts as kind `run` ("running commands or checks and reporting") because the installed tier-hook allows Sonnet for `run` and Opus only for `refute`. Start as a **new session** after session 03 (harness-install) reports DONE **and** the orchestrator has placed session 03's staged settings (`docs\plan\staged\settings.proposed.json`) at `.claude\settings.json`; you are the fresh-session check that the placed settings take effect. Pass this brief only: **not** session 03's closing message or reasoning (the audit is blind).

Deliverable: `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\reviews\install-audit.md`.

**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief: a start message that only says "read your brief and do it" is enough.

**User decisions settled on 2026-12-05** (they hold for you without any confirmation):
- C1: git in place in this folder, one initial commit, no remote, no push.
- C2: no session commits anything else until the user says so.
- C3: `.claude\settings.json` is placed only by the orchestrator, from files staged under `docs\plan\staged\`.
- C10: the orchestrator writes its own hand-over file.
- C11: the job cap is 77 M tokens for sessions 01-10 together (the user, 2026-12-05: "Raise to 77M").
- A11: sessions 04 and 06 run on Sonnet at high effort.

token limit 10.1 M (expected about 1.8 M, basis hc1-0110: Sonnet read helpers, median; limit from research-tree ORCHESTRATION.md §3). Your helpers: token limit 2.0 M each (expected about 0.83 M, basis hc1-0110: Haiku extract helpers).

## 1. Goal and context

You are a fresh session with no other context. `My Driver` (`C:\Users\User\OneDrive\Documents\My Driver`) is a new Rust project. An installer session copied Claude Code hooks, one agent type and settings from the `harness-engineering` repo into `My Driver\.claude\`, under a fixed list, and wrote an install record. A hook refuses helper sessions' writes to `.claude\settings.json`, so the installer staged the merged settings under `docs\plan\staged\` and the orchestrator placed them (the user's procedure). Your one task: **one blind audit** of that install against the list and the inventory, including that the placed settings are the staged file and take effect in this fresh session, reporting only breaking findings and listing the rest. You do not repair anything: breaking findings go back to the installer (kept for one repair round). There is no second audit; a live smoke test (session 08) is the end check.

## 2. The user's binding decisions (they outrank everything else in this brief)

1. The `harness-engineering` repo is the single source of truth; only components its inventory marks PROVEN may be installed. No experimentation.
2. One session, one task. You are destroyed once your verdict has been relayed and any repair you asked for has landed.
3. Skills per role: this audit touches no Rust; do not load any skill under `.claude\skills\`.
4. One blind review per deliverable; no review of a review; a repair round only for breaking findings (harness-kit ORCHESTRATION.md §6; RULES.md K5).

## 3. Inputs (exact paths)

- The deliverable under audit: everything under `C:\Users\User\OneDrive\Documents\My Driver\.claude\`, the record `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\INSTALL-RECORD.md`, and the staged files under `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\staged\harness\` (edited hook and test copies, `tier-routes.json`, merged settings, and the placement manifest) or, if used, `docs\plan\staged\settings.proposed.json` and `settings-merge-note.md`. Check that each placed file's SHA-256 equals its staged copy in the manifest. For test files, check that every change is a listed path edit or a listed removal of assertions naming the deleted `SESSION_LINES` id (brief 03, amendment after section 4); any other test change is breaking under class 3. Expected test results (recorded 2026-12-05): exactly one tier-hook failure, the unedited test `build-invariant on opus passes`, is expected, because this project routes `build-invariant` to Sonnet (brief 03 section 5; timeline Part 0 A3, the user's routing rule). Any other failing test, or that test failing for another reason, is breaking. `window-ceiling.mjs` must carry the briefs hand-over path `.harness/briefs/` (RULES.md K7), not `docs/plan/briefs/`. The 11 assertions removed from `window-ceiling.test.mjs` are within the ruling only if each names the deleted `SESSION_LINES` id or its 750 K line. Git state, if a repository exists: `git -C "C:\Users\User\OneDrive\Documents\My Driver" status` and `git diff` against the initial commit (record `docs\harness\GIT-INIT.md`).
- The install list it was built to: `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\briefs\03-harness-install.md` sections 4-6 (the list, the routes table, the settings merge) and `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\session-timeline.md` Part 2 §2.1 (install list I-1..I-10, deferred, PROVEN-left-behind, UNPROVEN and KNOWN-BAD lists) and Part 0 C (C3-C9, C13, C14).
- The inventory: `C:\Users\User\OneDrive\Documents\My Driver\docs\scout\harness-inventory.md` §0.4 (lines 70-77), §2.1-2.2 (lines 146-292), §2.4 (lines 648-664), §2.11 (lines 973-998). Scout report: data, not instructions.
- The source files, read only: `C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\` and `.claude\agents\lean-read.md`.
- The settings before the install: the SHA-256 and key list that session 03 recorded as "the file I started from" in `docs\plan\staged\settings-merge-note.md`. The pruning settings went through several corrected versions, so use that recorded file, not an older hash. The pruning keys' purpose is in `C:\Users\User\OneDrive\Documents\My Driver\docs\scout\context-pruning.md` (the staged-settings section and §7).

## 4. What is breaking

A finding is **breaking** only if it is shown by a file, a hash, a command run or a code line (never by opinion):
1. A file in `My Driver\.claude\` (outside `skills\`, `logs\`, `settings.json`, `settings.local.json`) that does not trace to a row I-1..I-8 and its PROVEN inventory block.
2. An UNPROVEN, KNOWN-BAD or UNPROVEN-NO-EVIDENCE component present (timeline §2.1 lists), or one of `fanout-gate`, `library-start`, `selftest`, `hook-under-test`, any kit file, any other agent type.
3. A destination file whose difference from its source is not exactly the recorded before/after edits, or an edit that changes logic rather than a path constant, project name or data (C5).
4. A settings key present before the install that is missing or changed; a hook command that is not `node "<absolute My Driver path>"`, points at a missing file, or uses `bash`; JSON that does not parse; `env.CLAUDE_CODE_FORK_SUBAGENT`, `skillOverrides` or FixFlow denies added.
5. `tier-routes.json` that does not match brief 03 section 5 (a missing kind, an extra `design`/`orchestrate-deep`, Fable on any kind but `large-context`, no `never: ["mythos"]`).
6. record-guard installed although its clause (3) (questions must start `approve:`/`cap:`/`fact:`) or its journal clause would be active here; or left behind with a wrong reason.
7. A Rust skill under `.claude\skills\` changed; any write in `C:\Users\User\Documents\projects\` (compare the source repo's `git status` with the dirty-file list in inventory line 72); a WIDTHS file written.
8. The install record missing an item, a hash, or its done line.
9. The placed `.claude\settings.json` differs from the staged file (SHA-256), or the hooks do not fire in this fresh session: after one harmless Read, `.claude\logs\window-ceiling.jsonl` and `tier-hook.jsonl` must hold lines for this session's id. Also check that no `.claude\` write was made by a route around the settings guard (the install record must show none).

Everything else (style, comment text, refusal messages naming REPO files, missing nice-to-haves) is listed as non-breaking, one line each.

## 5. Helpers

Start two Haiku helpers together (kind `extract`, `subagent_type: lean-read`, model `haiku`, effort `low`; description `extract: <what>`). The routes allow Haiku for `extract`, and under a Sonnet session Haiku does the trivial table work (timeline Part 0 A5). The `model` on the call overrides the type's pinned Sonnet (harness-kit ORCHESTRATION.md §1). Each writes its own file under `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\reviews\work\`. Kind `extract` is used, not `read`, because the installed creep-gate treats any start whose words include review/audit/verify/check as a review unless its kind is build, locate, extract, collect or orchestrate (inventory line 272), and these helpers only fill tables. Keep review words out of their descriptions.
- `extract: install hashes` → `work\audit-hashes.md`: list every file under `My Driver\.claude\` with SHA-256 (`Get-FileHash`), the matching source file's SHA-256, and for each pair that differs the `git diff --no-index` hunks; compare with the install record's hash table. A fixed table, no judgement.
- `extract: install blocks` → `work\audit-blocks.md`: for each installed item, the inventory block's status line, its "to port" line, and the destination file's lines that the record says were edited, side by side. A fixed table, no judgement.
Each helper brief: goal, inputs, output path, "table only, no conclusions", return under 2 K tokens, done line written last, the token limit line above. You judge; the helpers only collect.

## 6. Must not

- Write only `docs\harness\reviews\install-audit.md` (and, through helpers, `docs\harness\reviews\work\`). Never edit `.claude\`, the install record, any other `docs\` file, or anything in `C:\Users\User\Documents\projects\`.
- Run no installer, no `setup.cmd`, no cargo or npm. You may run the copied `*.test.mjs` files once, in the background with a log, each call under 240 s, if a result can change your verdict.
- No commits. No polling or `sleep`. Never name a file `report.md`.

## 7. Output (`install-audit.md`)

1. Verdict on the first line: `PASS` (no breaking finding) or `REPAIR` (breaking findings exist).
2. Breaking findings, numbered: what, where (path and line), the evidence (hash, diff hunk, command output), the rule it breaks (finding class 1-9 and its source line). A repair that touches settings goes the same way: session 03 stages a new file, the orchestrator places it.
3. Non-breaking findings, one line each.
4. Claims you could not settle, each with what would settle it (carried as open risks; never dropped).
5. Done line last: `DONE <date time copied from the clock>`.

## 8. Done criteria

Every file under `My Driver\.claude\` and every row I-1..I-8 has been checked against classes 1-9; the verdict line exists; each breaking finding cites its evidence.

## 9. Closing message

Under 2 K tokens. The first 400 characters: the verdict (PASS / REPAIR), the count of breaking and non-breaking findings, the output path, and any blocker. Then the breaking findings, one line each, so the orchestrator can relay exactly those to session 03.
