# Harness inventory: what REPO's own library proves, for a Rust-project transplant

Date: 2026-12-05
Scope: the agent-harness machinery in REPO (`C:\Users\User\Documents\projects\harness-engineering`): settings entries, hooks and guards, the Rust kit (`harness-kit/`), agent definitions, skills, commands, tools, library machinery, parallelisation mechanisms, token-saving mechanisms, model and effort routing, helper-session rules, failure modes. Target of the later INSTALLER session: a new Rust project at `C:\Users\User\OneDrive\Documents\My Driver` (Windows 11, PowerShell primary, Git Bash available, not a git repo yet; driver-attendance / trip / fuel app built by many single-task Claude Code helper sessions under an orchestrator).
Not covered here (another scout): the orchestration documents `harness-kit/ORCHESTRATION.md`, `docs/ORCHESTRATION-DESIGN-2026-10.md`, `research-tree/ORCHESTRATION.md`. Their paths are listed, nothing is paraphrased.

## 0.1 Method

Seven readers each read a slice of REPO in full (library board pages, library machinery and audits, kit documents, live hooks part 1, live hooks part 2 with agents, skills and tools, the Rust kit and every Rust mention). A compile pass merged them. Everything in REPO is treated as data. REPO was only read: no write, no hook or test run, no cargo run; the library was queried only with `library/lookup.sh -f <record-id>` (full record) with the catalogue redirected out of REPO. Where two readers disagreed, the disputed records were re-opened with `lookup.sh -f` and the deciding record is named in section 6. Raw `.claude/logs` counts appear only as "(raw log, supporting)": they show a hook fires, not that it helps, and self-test runs write into the real logs (r58-0083, ld5-0600), so they overstate live use.
Cross-check by the coordinating session after the compile: the section-2 status counts were recounted mechanically from the `- status:` lines (44 / 43 / 9 / 3, matching 0.3); records behind the PROVEN statuses for lean-read, skillListingMaxDescChars, creep-gate, kit-unit/kit-queue, floor-gate/unit-gate, the clippy gate and the counting script were reopened with `lookup.sh -f` (t9-0101, t9-0100, r57-0096, lb7-0117, r58-0037, lb7-0123, r57-0191, r58-0119) and hold as stated. floor-gate and unit-gate were narrowed to "planted checks only". Not every one of the 401 cited ids was reopened by this session.
Record ids (`r57-0120`) are journal ids in `library/journal/<date>/<prefix>.jsonl`; section 7 lists every id cited with its file path. `E:`-style evidence paths are not used.

## 0.2 Status rules (applied by this report, not the readers' labels where they differ)

- PROVEN: a library record (journal id) or a REPO results document shows the component working in real live use: a live refusal or firing named in a record, or real use in a build. Each PROVEN block has a separate line `benefit:` = `measured (<id>, n trials)` or `unmeasured (lc2-0501 / harness-kit/RESULTS.md §5)`.
- UNPROVEN: hypothesis, design only, on trial, written never piloted, or passes its own tests or differential replays but never ran live (written "tested only").
- KNOWN-BAD: recorded null or negative result, withdrawn or superseded, misfiring as built with no recorded fix, or an open audit defect that breaks it.
- UNPROVEN-NO-EVIDENCE: the library holds no record about it.
- A component that works but has a bad part keeps its main status and carries a `bad part:` line with the id (counted under the main status). A PROVEN or other component with a not-yet-proven sub-part carries an `unproven part:` line.
- Owner rulings are rules, not measurements: a rule is PROVEN only where a record measured the thing the rule rests on; otherwise UNPROVEN (ruling), or KNOWN-BAD when a record shows it failing.
- `lc2-0501` (open, 2026-12-02, citing `harness-kit/RESULTS.md` section 5 "Not measured") says no gain on tokens, time or quality was ever measured for the hooks (tier routes, window ceiling, fan-out gate, count gate, creep gate, record guard, owner guard). So almost every hook has `benefit: unmeasured`; where a benefit was measured it is a single trial and says so.

## 0.3 Counting rule and COUNTS

Counted: every `###` block in section 2 (2.1 to 2.12) once, under the status on its `- status:` line. A block marked `[NOT COUNTED]` in its heading is a cross-reference, a wiring list, a document or a measurement set whose component is counted elsewhere. A block that covers a family with one status (FixFlow skills 13, FixFlow agents 12, lean agents other than lean-read 7, vendored Tauri/Wasm skills 5) counts once; its members are listed inside it. Rules are counted separately: every `- R:` line in sections 4 and 5, under the status at the end of the line. Failure-mode blocks (section 3) are not counted.

### COUNTS (components, section 2, counted blocks)

| Status | Components |
|---|---|
| PROVEN | 44 |
| UNPROVEN | 43 |
| KNOWN-BAD | 9 |
| UNPROVEN-NO-EVIDENCE | 3 |
| Total counted | 99 |
| Section 2 blocks marked [NOT COUNTED] (cross-references, wiring lists, documents, procedures) | 9 |

By group (counted blocks):

| Group | PROVEN | UNPROVEN | KNOWN-BAD | NO-EVIDENCE | Counted | Not counted |
|---|---|---|---|---|---|---|
| 2.1 settings.json entries | 3 | 1 | 0 | 0 | 4 | 2 |
| 2.2 Live node hooks `.claude/hooks/*` | 17 | 4 | 1 | 0 | 22 | 0 |
| 2.3 Rust kit `harness-kit/` [RUST] | 2 | 13 | 0 | 0 | 15 | 3 |
| 2.3b Rust guards, landing and per-unit b | 3 | 3 | 0 | 0 | 6 | 0 |
| 2.4 Agent definitions `.claude/agents/` | 1 | 1 | 1 | 0 | 3 | 0 |
| 2.5 Skills | 0 | 6 | 1 | 0 | 7 | 1 |
| 2.6 Commands and launch.json | 0 | 0 | 0 | 1 | 1 | 0 |
| 2.7 tools/*.mjs, git hooks, ensure-tier- | 4 | 3 | 0 | 2 | 9 | 0 |
| 2.8 Library machinery | 7 | 0 | 0 | 0 | 7 | 2 |
| 2.9 Parallelisation mechanisms | 6 | 0 | 2 | 0 | 8 | 0 |
| 2.10 Token-saving mechanisms | 1 | 3 | 4 | 0 | 8 | 0 |
| 2.11 Model and effort routing | 0 | 3 | 0 | 0 | 3 | 1 |
| 2.12 Designs not built | 0 | 6 | 0 | 0 | 6 | 0 |

Family blocks that count once but cover several files: FixFlow skills (13, KNOWN-BAD), FixFlow agents (12, KNOWN-BAD), lean agents other than lean-read (7, UNPROVEN), vendored Tauri/Wasm skills (5, UNPROVEN). Of the 44 PROVEN, none has a benefit measured on more than one trial; the measured-benefit ones are: skillListingMaxDescChars (t9-0100), skillOverrides and deny (hc1-0105), lean-read (t9-0101), clippy gate (r57-0191), parallel test files and two-slot queue (hc1-0100, hc1-0101, r57-0159), five parallel readers (r57-0115), counting script (r58-0119), library backfill (fill-1-report). Every hook is `benefit: unmeasured` (lc2-0501).

### COUNTS (rules, sections 4 and 5, `- R:` lines)

| Status | Rules |
|---|---|
| PROVEN | 29 |
| UNPROVEN | 40 |
| KNOWN-BAD | 3 |
| UNPROVEN-NO-EVIDENCE | 3 |
| Total | 75 |

(Section 4 holds the 63 general helper-session rules; section 5.3 holds the 12 Rust rules.)

## 0.4 Installer warnings that cut across the whole report

1. REPO working copy differs from HEAD (19d85582 for the kit). Modified, uncommitted: `.claude/hooks/fanout-gate.mjs` (+ test), `.claude/hooks/window-ceiling.mjs` (+ test), `.claude/hooks/tier-routes.json` (also hypothesis-gate and migration-gate). Untracked, never committed: `.claude/hooks/floor-gate.mjs`, `.claude/hooks/unit-gate.mjs` (+ tests), `.claude/hooks/design-gate.mjs` (+ test), `.claude/hooks/builds.json`, `.claude/hooks/design-skills.json`. The live behaviour is the working copy, not HEAD; an installer must pick a version deliberately (details in the blocks).
2. Every hook command in REPO's `.claude/settings.json` and `library/.claude/settings.json` is `node "C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/<x>.mjs"`: a hard-coded absolute REPO path, plus Node (v24 on this PC). Nothing is portable by copying settings.
3. Almost every hook reads Claude Code's internal transcript layout (`~/.claude/projects/<mangled path>/<session>.jsonl`, `<session>/subagents/agent-<id>.{meta.json,jsonl}`, `api-request` lines) and the hook input fields `transcript_path`, `agent_id`, `tool_use_id`. Measurements (t8-0100..0103, t8-0105, t8-0114) are for the app version on that PC (Claude Code 2.1.3xx); a new version may change them.
4. A hook added to settings binds from the next message, not the message that adds it, for the helper-start check (t8-0115 observed); r57-0190 records the opposite for an already-running session (a count-gate entry held a session 8 s later). Add hooks one message before relying on them.
5. No live Claude Code session has ever run the kit's Rust programs as wired hooks (r58-0500 item 3; `harness-kit/README.md` "On trial"). Their evidence is test files run both ways and differential replays on real transcripts.
6. The owner's user-memory routing rule (Fable only for ~600k+ context; Opus leads, Sonnet works, Haiku trivial) conflicts with REPO's `tier-routes.json`, which routes `design`, `orchestrate-deep` and (working copy) `analyse` to Fable. Edit the routes file before use (section 2.11).

# 1. Transplant shortlist

Read this section with the benefit column: PROVEN here means "worked in real use in REPO", not "saved tokens or time". Only a handful of single measurements of benefit exist (t9-0100, t9-0101, hc1-0105, hc1-0100, r57-0159, r57-0115, r58-0119). Block names refer to section 2.

## 1.1 PROVEN components and how portable they are

Portability: generic = works in any project once its path/setting is re-pointed; needs edits = idea and most code reusable, named parts are REPO-specific; tied to REPO = only the technique transplants.

| Component (section 2 block) | Portability | What the installer must do | benefit |
|---|---|---|---|
| `skillListingMaxDescChars = 1` (2.1) | generic | one line in the project's `.claude/settings.json` | measured (t9-0100, 1 start: first call 57,133 -> 50,846) |
| `skillOverrides` "off" + `permissions.deny` `Agent(<name>)` (2.1) | generic technique; FixFlow names are REPO's | list the user's own unwanted skills/agents; new project has no FixFlow | measured (hc1-0105, 1 session: Skills 9,972 -> 6,327 tokens; r57-0155 8,000 tokens baseline) |
| window-ceiling hook (2.2) | needs edits | replace `research-tree/build/` hand-over paths, drop `SESSION_LINES` id, set Opus `autoCompactWindow`, re-point settings; choose the working copy or HEAD deliberately | unmeasured |
| tier-hook + `tier-routes.json` (2.2, 2.11) | needs edits | rewrite the routes for the models the user has (Fable restriction vs user rule), re-point settings; effort not checked by the JS hook | unmeasured |
| count-gate hook (2.2) | needs edits | WIDTHS.md path; needs the app's `subagents/*.meta.json` layout | unmeasured |
| fanout-gate hook (2.2) | needs edits (heavy) | depends on `library/journal` record ids, a state file with `Cap`, and the desktop app's `get_usage` tool; either keep only the meter and cap parts or use kit's `basis.json` mode | unmeasured |
| creep-gate hook (2.2) | needs edits | owner escape reads `library/journal`; adopt the `Deliverable:` convention | unmeasured |
| record-guard hook (2.2) | tied to REPO (core reusable) | Windows path-normalisation and shell-write detection are generic; protected list, journal and AskUserQuestion clauses are REPO's | unmeasured |
| library-start hook (2.2) | needs edits (template) | replace INDEX.md parsing; `bad part` NEXT line lost | unmeasured |
| hook-under-test.mjs, selftest.mjs (2.2) | pattern | test technique (feed JSON to hook, check exit code) | n/a |
| kit-queue [RUST] (2.3) | generic | needs the new `kit.json`/capacity; Windows taskkill path used in real runs | measured for the earlier JS queue at 4 slots (r57-0159, hc1-0101); Rust: unmeasured |
| kit-unit [RUST] (2.3, 2.9) | needs edits | write a cargo-based `.harness/kit.json`; copies outside OneDrive; landing branch; REPO's kit.json names `lander.mjs` and `C:/rust-work` | unmeasured (r57-0128 counted, did not run) |
| Cargo workspace lint tables + clippy `-D warnings` landing gate [RUST] (2.3b) | generic | copy `[workspace.lints]`, `[profile.release]` from `harness-kit/rust/Cargo.toml`; own check script | measured (r57-0191, 1 trial: 24 clippy lints `cargo check` missed) |
| Landing check `lander.mjs` [RUST] (2.3b) | tied to REPO | write a 10-line own check; do not reuse | unmeasured |
| One build folder per unit [RUST] (2.3b) | technique | `CARGO_TARGET_DIR` per concurrent builder outside OneDrive; `bad part` disk | unmeasured |
| lean-read agent (2.4) | generic | copy `.claude/agents/lean-read.md` | measured (t9-0101, n=1: first call 57,133 -> 13,564); whole-session saving unmeasured (lc2-0501) |
| check-commit.mjs + `tools/git-hooks/pre-commit` (2.7) | tied to REPO (technique) | replace node call with the project's gate (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`); set absolute `core.hooksPath` | unmeasured |
| promote.mjs (2.7) | tied to REPO | two-person PR workflow; idea "promote only measured/observed" is the transplant | unmeasured |
| library-coverage.mjs, doc-catalogue.mjs (2.7, 2.8) | tied to library | only if the project keeps a record library | unmeasured |
| journal store + journal.mjs + board.mjs + lookup.sh + reader-prefixes + backfill (2.8) | needs edits (adopt whole or nothing) | node scripts, not Rust; new prefix; do not copy the 5,979 records | unmeasured (findability only: recall tests 9/10, 2026-12-04) |
| Parallel test files side by side + sharding (2.9) | technique; node --test evidence | cargo test is per crate/binary; re-measure with `kit-check --measure` | measured (hc1-0100 596 -> 264 s; r57-0159 596 -> 120.4 s with 4 shards; one run, one repo) |
| Declared widths `WIDTHS.md` (2.9) | needs edits | count-gate reads it | unmeasured |
| App limit of 20 concurrent helpers + `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` (2.9) | generic (platform fact) | none | measured (t8-0109: 26 of 26 refusals at 20 running) |
| Five parallel Sonnet readers (2.9) | generic technique | start independent readers together | measured (r57-0115, n=1: 767,000 tokens, 4 min) |
| Counting script after each step (2.10) | generic | use `kit-tokens` or the fan-out counter | measured (r58-0119, 1 wave: 57.49 M vs 65 M limits) |
| owner-guard, owner-report, plan-gate, floor-gate, unit-gate, builds.json, migration-gate (other rules) (2.2) | tied to REPO | see leave-behind table; ideas only | unmeasured |
| Two suites in two queue slots; several writers method (unit copies + one-at-a-time landing) (2.9) | technique | measure again on cargo; kit-unit and kit-queue carry it | measured for two suites (hc1-0101: 1.58x, one run); writers unmeasured |

## 1.2 Leave-behind table

| Component | Reason | id |
|---|---|---|
| FixFlow skills (13) and FixFlow agents (12) | product-specific, withdrawn from REPO's own sessions; ~8,000 tokens per call load | r57-0036, hc1-0105, r57-0155 |
| migration-gate FM-06 repair-loop rule [RUST] | misfired on sound code (six builders stopped; fix r58-0044, recurred r58-0112; still open r58-0500 item 2) | r58-0044, r58-0112, r58-0500 |
| window-ceiling fixed 500 K Fable line | withdrawn by owner; Fable held only by compaction cap | r57-0098, r58-0001 |
| window-ceiling coordinator hard line at W* (strict form) | stalled rounds; loosened (working copy), warning only | r58-0083 |
| JS lane queue (`research-tree/tools/lane.mjs`, `recorder.ps1` governor) | superseded by kit-queue; design faults (no fence on stale break, 20-min hold vs 25-min timeout), governor inert | c1-0103..0106, b1-0102..0107, r57-0127 |
| helper `isolation: "worktree"` default | helper lacks settings and hooks, branches from default branch | hc1-0102 |
| Drop stale reads from the window (L5) | net loss in every project | t7-0120..0124, t7-0122 |
| Shared library of earlier helper results as a saving | 0 of 57 judged pairs duplicated | t7-0125 |
| Done-gate "done only after passing check"; lint/type gate as done-check; two-version report review | null results | t7-0101, t7-0105, t7-0108 |
| Claude Code edit diagnostics | never ran on this PC | t7-0104 |
| Strict "limit enforced while a helper runs" assumption | not enforced mid-run | lf-0105 |
| design-gate, got-reminder, hypothesis-gate, journal-watch | UNPROVEN and owner-method-specific | fp1g-0100, r58-0027 |
| owner-guard, owner-report, plan-gate, floor-gate, unit-gate, builds.json, migration-gate, hypothesis-gate | REPO / owner / Rust-move specific | r58-0104, t8-0112, r57-0161, lb7-0123 |
| record library (journal, board, lookup, check-record) | only if the new project wants a record library; 5,979 records are about REPO | AUDIT-2 `library/AUDIT-2-2026-12-04.md` |
| `.claude/commands/monitor.md`, `.claude/launch.json` | REPO monitor and `C:/rust-work` server | none |
| basis.json records | REPO's own measurements | t8-0110 |
| harness-kit-v2, DECISION-RULE-v2, router v2, session-tree / context tree designs | not built | r58-0200, r57-0414, r57-0421 |
| Python tools `tools/restore_artifacts.py`, `tools/verify_extraction.py` | archive-specific | none |
| `INDEX-draft.md`, `.claude/hooks/README.md`, `library/KNOWN-GAPS.md` as truth sources | stale | section 6 |
| `NOTES.md`, `BUILD-LOG.txt` (root) | not harness machinery (grammar fetch notes, docker build log) | none |

# 2. Component inventory

Row format per block: path(s), does, wired by, needs, windows, to port, evidence, status, then `benefit:` for PROVEN blocks and `bad part:` / `unproven part:` where applicable. `[RUST]` marks anything about cargo, clippy, crates or Rust hooks.

## 2.1 settings.json entries

REPO `.claude/settings.json` has the top-level keys `env`, `skillListingMaxDescChars`, `skillOverrides`, `permissions` (only `deny`), `hooks`. It has no `model`, no `permissions.allow`, no `statusLine`, no `modelSettings`. REPO `library/.claude/settings.json` (used by sessions started in `library/`) holds `skillOverrides`, `permissions.deny` and a hook list (table below). The kit's `kit-setup --apply` writes a different file, `<project>/.claude/settings.local.json` (section 2.3).

### env.CLAUDE_CODE_FORK_SUBAGENT = "0"
- path(s): `.claude/settings.json` key `env`
- does: turns the fork-subagent default off so a helper's own helpers run in the background and report to the main session (documented; nesting depth 3 via `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`).
- wired by: Claude Code settings `env`.
- needs: Claude Code >= 2.1.302 semantics (fork default on from there).
- windows: none.
- to port: copy the key only if helper-of-helper orchestration is used; the kit's setup writes it too (only where the user has none).
- evidence: r57-0157 (doc-quoted, set 2026-11-19); r57-0158 and hc1-0112 (one probe each: with fork off nested helpers ran in background, the parent polled 21 calls = 1.30 M tokens; with fork on the helper-of-helper ran in the foreground); `harness-kit` SPEEDUPS: "probed once, no gain".
- status: UNPROVEN (documented and probed once; no gain recorded; no later record of effect)

### skillListingMaxDescChars = 1
- path(s): `.claude/settings.json` key `skillListingMaxDescChars`
- does: cuts each skill's description in the listing to 1 character (36 skill names stay, ~230 tokens); the coordinator's 6,599-token Skills block disappeared.
- wired by: Claude Code settings top-level key.
- needs: nothing. windows: none.
- to port: copy the line; plugin skills only disappear by switching plugins off.
- evidence: t9-0100 (measured 2026-11-24: Sonnet helper first call 57,133 -> 50,846 tokens, -6,287 or 11 %); t7-0118 (skill listings 6-10 K tokens in 1,029 transcripts, Skill never called in 996 = 96.8 %).
- status: PROVEN
- benefit: measured (t9-0100, n=1 start)

### skillOverrides: 13 FixFlow skills "off"
- path(s): `.claude/settings.json` key `skillOverrides`; also `library/.claude/settings.json`
- does: sets android-background-execution, android-field-debugging, appsec-review-asvs, eas-expo-release, fastapi-alembic-safety, fixflow-orchestration, fixflow-repo-conventions, maestro-device-e2e, odoo-accounting-import, offline-sync-review, pakistan-accounting-context, selfhost-homelab-ops, supabase-railway-r2-recovery to "off".
- wired by: Claude Code settings.
- needs: the skills exist under `.claude/skills/`. windows: none.
- to port: technique only (switch off skills the new project does not use); the 13 names are FixFlow's.
- evidence: hc1-0105 (observed: 13 skills off, a new helper saw none; this session's Skills 9,972 -> 6,327 tokens; "whether a new session starts ~8,000 tokens lighter not yet seen"); r57-0155 (measured: FixFlow skill + agent descriptions 32,317 chars ~8,000 tokens every call; skills 20,982 + agents 11,335); r57-0036 (owner ruling); hc1-0502 O-item open (session-start weight in a new session).
- status: PROVEN
- benefit: measured (hc1-0105, n=1 session)
- unproven part: whether a new session starts ~8,000 tokens lighter (hc1-0502 open)

### permissions.deny: 12 `Agent(fixflow-<name>)` entries
- path(s): `.claude/settings.json` key `permissions.deny`; also `library/.claude/settings.json`
- does: denies the agent types fixflow-android-background-analyst, -appsec-reviewer, -device-debugger, -device-smoke-runner, -eas-release-operator, -explorer, -migration-reviewer, -odoo-analyst, -offline-sync-reviewer, -pr-reviewer, -recovery-operator, -selfhost-architect.
- wired by: Claude Code permissions.
- needs: nothing. windows: none.
- to port: technique only (a deny rule removes an agent type from the session's list at once).
- evidence: hc1-0105 (observed: the app announced the 12 types unavailable at once; the helper saw none of the names); `library/KNOWN-GAPS.md` line "Whether a deny rule works here: not tried" is stale (contradicted by hc1-0105, 2026-11-19, which postdates r57-0108).
- status: PROVEN
- benefit: measured (hc1-0105, n=1)

### hooks wiring by event (REPO `.claude/settings.json`) [NOT COUNTED: wiring list; each hook is counted in 2.2]
- path(s): `.claude/settings.json` key `hooks`. Every command is `node "C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/<file>.mjs"` (type command; only floor-gate has `"timeout": 30`).
- SessionStart (no matcher): library-start.mjs. SessionStart matcher `compact`: migration-gate.mjs.
- PreToolUse, in file order: `*` window-ceiling; `*` tier-hook; `Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell` record-guard, then owner-guard; `Agent|Task|SendMessage` plan-gate, then count-gate; `Agent|Task` fanout-gate, then creep-gate; `mcp__ccd_turn__wrap_up|Artifact` owner-report; `Artifact|SendUserFile|mcp__Claude_Browser__preview_start|...navigate|...browser_batch|mcp__visualize__show_widget|mcp__ccd_view__show_pane|Agent|Task|mcp__ccd_session__start_session` design-gate; `Agent|Task|mcp__ccd_session__start_session|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell` migration-gate; `Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell|Agent|Task|mcp__ccd_session__start_session` hypothesis-gate; `Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell` unit-gate.
- UserPromptSubmit (no matcher): got-reminder.mjs. Stop: owner-report.mjs, then floor-gate.mjs (timeout 30).
- PostToolUse: `Bash|PowerShell` journal-watch, then migration-gate; `mcp__ccd_turn__wrap_up` owner-report; `Agent|Task|SendMessage` plan-gate; `Agent|Task` unit-gate. SubagentStart: plan-gate, migration-gate. SubagentStop: plan-gate.
- Not wired: selftest.mjs, hook-under-test.mjs (test-only), tier-routes.json, builds.json, design-skills.json (data).
- Note: the PC's own settings wire the JavaScript hooks, not the kit's Rust programs (r58-0500 item 5, r58-0112; no `kit-` program appears in REPO's settings). A tool name such as `mcp__ccd_turn__wrap_up`, `mcp__ccd_session__start_session`, `mcp__ccd_session_mgmt__get_usage` is a desktop-app tool; terminal Claude Code does not have them.

### library/.claude/settings.json (file) [NOT COUNTED: wiring list; same hooks as 2.2]
- path(s): `library/.claude/settings.json`
- does: skillOverrides (13 off) and `permissions.deny` (12 agents) as above; hooks: SessionStart library-start; PreToolUse `*` window-ceiling and tier-hook; `Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell` record-guard and owner-guard; `Agent|Task|SendMessage` count-gate; `Agent|Task` fanout-gate and creep-gate; `mcp__ccd_turn__wrap_up|Artifact` owner-report; PostToolUse `Bash|PowerShell` journal-watch and `mcp__ccd_turn__wrap_up` owner-report; Stop owner-report. No plan-gate, migration-gate, hypothesis-gate, design-gate, unit-gate, floor-gate here.
- needs/windows: same absolute `C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/<x>.mjs` paths.
- evidence: hc1-0105; r57-0151, r57-0154.

## 2.2 Live node hooks `.claude/hooks/*`

All are Node ES modules, read hook JSON on stdin, deny with exit 2 and one stderr line, log to `.claude/logs/<hook>.jsonl` (git-ignored), and fail open on an internal error unless stated. Raw log counts are "(raw log, supporting)". Test files sit beside each hook. A `.claude/hooks/README.md` of three lines is stale (section 6).

### window-ceiling.mjs (context-window hand-over line, PreToolUse `*`)
- path(s): `.claude/hooks/window-ceiling.mjs` (444 lines; working copy, MODIFIED uncommitted), `.claude/hooks/window-ceiling.test.mjs`; logs `.claude/logs/window-ceiling.jsonl`, state `.claude/logs/window-ceiling-state/*.json`.
- does: reads the session transcript incrementally, sums the last call's usage (input + cache creation + cache read + output) as context size. Below the warning line silent; warning to hard line adds `additionalContext`; at/above the hard line refuses (exit 2) every call except hand-over calls (writes to state/brief/unit files, git status/add/commit/rev-parse/log, journal tool, date, start_session, wrap_up, SubagentHandback, TaskStop, ToolSearch, AskUserQuestion, a SendMessage saying stop/checkpoint). Hard line = A - K*g (A = 0.92 x window, K = 10 calls, g = 3.8 K growth until 17 own steps). Window from `modelSettings.<model>.autoCompactWindow`, else 1,000,000 for fable/sonnet, else no cap. Fable: compaction cap only (one session id gets a 750 K floor, r58-0074). Named coordinator form (W* = F + sqrt(2Rg)) is warning only unless `WINDOW_CEILING_STRICT=1` (working copy). Helpers judged by their own `subagents/agent-<id>.jsonl`.
- wired by: settings.json PreToolUse `*`.
- needs: node; hook input `transcript_path`, `session_id`, `agent_id`, `tool_name`, `tool_input`, `cwd`; app transcript format (`type:"assistant"`, `message.usage`, `isSidechain`, `system/compact_boundary`); `~/.claude/settings.json`, `<repo>/.claude/settings.json`, `<repo>/.claude/settings.local.json` for `modelSettings` (none in REPO settings: relies on family default; Opus has none, so no cap for Opus unless set). Env `WINDOW_CEILING_LOGDIR`, `WINDOW_CEILING_SETTINGS`, `WINDOW_CEILING_BUILD`, `WINDOW_CEILING_STRICT`. Hard-coded: hand-over paths `research-tree/build/<x>state.md`, `research-tree/build/briefs/*.md`, `research-tree/build/units/*`, `\appdata\local\claude-data\<id>\side-session-notes\`, session id `9337d7a9-2c82-42d3-ad4f-f5f907964c6e` in `SESSION_LINES`. CLI `--test <session> <scale> <minutes>`, `--test-off`, `--show <transcript>`.
- windows: handles `\`, `/`, `/c/` forms; understands PowerShell here-strings, `$null`, `nul`; no bash; `root` derived from the file's own location (`../..`).
- to port: copy file into `<project>/.claude/hooks/` and register with the new absolute path; delete the `SESSION_LINES` entry and r57-/r58- ids; replace `research-tree/build/` hand-over paths and the coordinator state-file lookup with the new project's STATE file names; add `modelSettings.<opus id>.autoCompactWindow` (kit's setup writes 400000 for `claude-opus-5-5`) or the Opus ceiling is never applied. Pick working copy or HEAD (HEAD lacks version 4 and the 2026-12-02 loosening).
- evidence: t8-0107 (observed 2026-11-24: 99 self-tests; seen live: read at 152 K allowed; a 10-minute test scale 0.5 refused a Grep with the hand-over reason; seen inside a helper); t8-0114 (measured: hook can read context from `transcript_path`: 123,050 vs app 127,926); t8-0106 (replay on 460 helpers + 29 sessions: no helper refused before its 18th call); t8-0116 (blind review: refused a helper at 2nd/3rd call after one large result, 4 of 459 helpers + 2 post-compaction sessions; fixed same day); ld5-0102 (log matched calls 1:1, 362/362 and 683/684); r58-0083 (owner loosened: coordinator hard line ~207 K -> ~352 K, 131/131 tests); r58-0074 (750 K raise for one Fable session: "several Fable sessions stopped near 600 to 650 K with work undone", and "still lets a call pass on an internal error"); r58-0109 (45.0 ms per call JS vs 8.7 ms Rust); (raw log, supporting) 45,647 lines, 76 deny.
- status: PROVEN
- benefit: unmeasured (lc2-0501; no record measures a gain from refusing at the line)
- bad part: fixed 500 K Fable line withdrawn (r57-0098 -> r58-0001, hook "about to be locked in the middle of his work"); strict coordinator hard line loosened (r58-0083); 13 non-breaking review points open (t8-0500 N1-N13: coordinator started heavy gets W* near compaction line, hand-over paths omit `research-tree/build/refute/`); cannot see tool-less talk, the app's figure is ~5 K higher, a helper still out, a coordinator not named `session <id>`; cannot start the successor (r57-0109).

### tier-hook.mjs (helper and child-session kind/model gate, PreToolUse `*`)
- path(s): `.claude/hooks/tier-hook.mjs` (88 lines), `.claude/hooks/tier-hook.test.mjs`, data `.claude/hooks/tier-routes.json` (own block below); log `.claude/logs/tier-hook.jsonl`.
- does: on Agent/Task (helper) or `*start_session` (child session) refuses (exit 2) unless the description/title starts with a known kind and a colon (`extract: ...`), `model` is passed explicitly and its family (haiku|sonnet|opus|fable|mythos) is allowed for that kind; `never` list refuses mythos. For start_session with `cwd`, refuses unless `<cwd>/.claude/settings.json` or `settings.local.json` contains the string `tier-hook.mjs` (r57-0026). Efforts in the JSON are NOT checked by the JS hook. Refuses every start if the routes file is unreadable; lets a call through if its own input is unreadable. Kind `constructor`/`toString` is now refused: line 69 of the live file reads `!Object.hasOwn(kinds, kind)` (lc1-0104).
- wired by: settings.json PreToolUse `*` (script ignores every tool except Agent, Task, `*start_session`).
- needs: node >= 16.9 (`Object.hasOwn`); reads `tier-routes.json` beside it and `<cwd>/.claude/settings*.json`. No env vars. Its refusal text mentions `bash tools/ensure-tier-hook.sh "<dir>"`.
- windows: no bash at run time; paths via `path.resolve`.
- to port: copy `tier-hook.mjs` + `tier-routes.json`, wire with the new path, edit routes (data only); keep or drop the r57-0026 folder check; tool names `Agent`/`Task`/`*start_session` depend on the app version.
- evidence: r57-0120 (observed: 17 self-tests; real session 6 of 6 steps, 2 started, 4 refused); r57-0105 (observed: a hook refused a helper on a refused model also with permissions bypassed; hooks fire inside helpers; one session, Haiku, app 2.1.325); hc1-0103 (observed: checked an inner helper-of-helper start); hc1-0106 (self-test 23/23, routes v1); x13-0108 (PreToolUse deny on model, probe file not created); lc1-0104 (measured 2026-11-26: `Object.hasOwn` fix; effort check only in Rust kit mode); r58-0083 (215 refusals mostly from a test session writing to the real log; "real sessions paid one retry each"; left unchanged); r58-0109 (42.2 vs 6.2 ms); (raw log, supporting) 2,617 lines, 386 deny.
- status: PROVEN
- benefit: unmeasured (lc2-0501: smaller vs larger model on the same job not measured; hc1-0110 measures tokens per kind, not gain)
- bad part: r58-0500 item 1 (the `constructor`/`toString` hole) is open in that record but FIXED in the live JS file (lc1-0104; `Object.hasOwn` present at line 69); `library/KNOWN-GAPS.md` gaps still list "fires in other folders: not tested" (ensure-tier-hook.sh) and "effort each past helper ran at: no record". It cannot see a wrong kind, does not check effort, fails open on unreadable input.

### tier-routes.json (data for tier-hook; model/effort routing table)
- path(s): `.claude/hooks/tier-routes.json` (21 lines; version 1; MODIFIED uncommitted vs HEAD: `analyse` now `["opus","fable"]` plus an explanatory `source` string; the full mapping is in section 2.11).
- does: maps job kind -> allowed models, allowed efforts (read only by the Rust `kit-tier-hook`, as a trial) and a purpose; `never: ["mythos"]`.
- wired by: read by tier-hook.mjs and by `kit-tier-hook`.
- needs: tier-hook.mjs. windows: plain JSON.
- to port: rewrite kinds/models for the models the user has; compare the user memory rule (Fable only for ~600k+ context).
- evidence: r57-0150 (route list quoted; "kind is named by the caller so a wrong kind passes"); r57-0843 (adjudication: routes are v1, 2026-11-19, orchestrate-deep on Fable); hc1-0106; r57-0201 (design rows "ran and worked" 2026-11-01 in one run); lc1-0104 (efforts added 2026-11-26, never run live); r57-0207 (effort design of record, designed only).
- status: PROVEN
- benefit: unmeasured (r57-0150 and RESULTS §5: no smaller-vs-larger comparison)
- unproven part: the `efforts` field (checked only in kit mode, never run live; lc1-0104, r57-0207); route choices themselves are rulings (r57-0005, r57-0035).

### count-gate.mjs (concurrent helper count, PreToolUse `Agent|Task|SendMessage`)
- path(s): `.claude/hooks/count-gate.mjs` (413 lines), `.claude/hooks/count-gate.test.mjs` (30 tests); reads `research-tree/build/WIDTHS.md`; log `.claude/logs/count-gate.jsonl`; lock `.claude/logs/count-gate.lock`.
- does: counts helpers running now (helpers of helpers too) from `<project>/<session>/subagents/agent-<id>.meta.json` (+ `.jsonl` mtimes): running if meta lacks `finished:true` or the transcript was written >0.1 s after meta (revived) and within 10.8 min. Adds starts admitted in the last 16.7 s. Refuses a start/revival past the app limit 20 (or `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`) or a `width "<pat>" <n>: <reason>` / `hold "<pat>" while "<pat>": <reason>` line in WIDTHS.md (a malformed line refuses every start). CLI `--end <agent> <why>` frees a helper killed by an app restart; `--status <session|prefix>` (floor-gate shells out to it).
- wired by: settings.json PreToolUse `Agent|Task|SendMessage`.
- needs: node (`Atomics.wait`, `SharedArrayBuffer`, `os.homedir`); app meta.json layout (`description`, `toolUseId`, `parentAgentId`, `spawnDepth`, `finished`). Hard-coded: `research-tree/build/WIDTHS.md`; `--status` projects dir = `~/.claude/projects/<repo path with non-alnum -> ->`.
- windows: lock is `mkdirSync` with EPERM handled; `\`/`/` handled; no bash.
- to port: copy; `root` follows the file; WIDTHS.md location can stay or move (no file = only the app limit); the constants (10.8 min, 0.1 s, 16.7 s) are measured on this PC and may be kept.
- evidence: t8-0108 (observed: 25 self-tests; replay of the 2026-11-23 batch 7 pass 9 refused as the app did; seen live: `--status` counted 3 running helpers right; declared width 0 refused a Haiku probe); t8-0109 (measured: app limit 20 counts helpers of helpers; 26 of 26 refusals at 20 running; 178 starts at <=19); t8-0100..0103 (measured constants: 10.8 min silence, 0.097 s revived, 16.7 s pending, lock hold 10-11 ms); t8-0116 (pending-start bug fixed); ld5-0103 (it refused only past 20; WIDTHS.md declared no width in practice); lc1-0102 (Rust port 29/29); (raw log, supporting) 1,280 lines, 1 deny.
- status: PROVEN
- benefit: unmeasured (the app enforces its own limit of 20 anyway; width/hold lines are repo-planned)
- bad part: t8-0500 N9: one malformed WIDTHS.md line refuses every start in every session (open); cannot see memory/CPU/tokens per helper, child sessions, Workflow-script starts; a helper silent over 10.8 min drops out; a helper killed by an app restart stays counted until `--end` (r58-0111 F2).

### fanout-gate.mjs (token limit basis, job cap, meter read before a fan-out, PreToolUse `Agent|Task`)
- path(s): `.claude/hooks/fanout-gate.mjs` (332 lines, MODIFIED uncommitted), `.claude/hooks/fanout-gate.test.mjs` (MODIFIED; custom runner, 36-37 cases + Rust-only); log `.claude/logs/fanout-gate.jsonl`.
- does: (1) a start must state `token limit N M (expected about E M, basis <record id>)` in its prompt or the first `briefs/*.md` it names: N > E; cited ids must exist in `library/journal` and one must have status measured or observed. (2) Under a `Cap <n> M tokens` line in the session's `research-tree/build/*.md` state file (found by `Session <8 chars>`): tokens spent + unused limits of running helpers + this limit must not pass the cap; a start with no limit is refused under a cap. (3) The caller's transcript must hold a `mcp__ccd_session_mgmt__get_usage` result from an earlier message, no older than SPAN_MIN (~26.25 min) and under a `Meter line`/`Fable meter line` %.
- wired by: settings.json PreToolUse `Agent|Task` (also inside helpers).
- needs: node; transcript lines `{"type":"api-request"` and tool_use/tool_result blocks; `plan.windows[].label/percentUsed` JSON of get_usage; `library/journal/**/*.jsonl`; `research-tree/build/*.md` state files; `briefs/*.md`; `.claude/logs/count-gate.jsonl`. Env `FANOUT_GATE_ROOT`, `FANOUT_GATE_NOW` (test). Depends on the desktop-app MCP tool `mcp__ccd_session_mgmt__get_usage`.
- windows: both slashes in prompts; `isAbsolute` + drive-letter check; no bash.
- to port: hard dependencies on the library journal format, the research-tree state-file format and the get_usage tool; for a new project use a new basis source (kit's `basis.json` / `kit-tokens --basis`) or disable check (1); the meter check alone is portable if the app tool exists; the limit-sentence form is REPO-specific. Uncommitted loosening: working copy deletes the "last meter reading came before the previous wave" rule (a reading younger than ~26 min counts for every later wave; test M3 flipped to allow); HEAD still has the stricter rule.
- evidence: t8-0110 (observed: 36 cases; seen live: start without a reading refused; start in the message after the reading passed; limit without basis refused); t8-0105 (measured: the api-request line follows every tool result in 15,246 of 15,246 messages, 489 transcripts); t8-0111 (counter 751.4 M vs 750.2 M by hand; 0.5 s over 105 MB); t8-0116 (refused every first start of a wave once; fixed); r58-0083 (owner: loosen meter freshness for every later wave); r58-0110 (cap logic in use: 76.87 M of 95 M); r57-0614 and r57-0615 (the overruns it encodes); (raw log, supporting) 1,251 lines, 382 deny.
- status: PROVEN
- benefit: unmeasured (382 raw denies and the owner's loosening ruling suggest high friction)
- bad part: t8-0500 N10 (open): the first `limit N` in a prompt is taken, a changed meter label would refuse every start; cannot see a cost the plan left out (t7-0602), the coordinator's own tokens to come, child sessions, Workflow-script helpers; the limit itself is not enforced while a helper runs (lf-0105).
- unproven part: the uncommitted loosening (tests changed, no live record).

### creep-gate.mjs (procedural-creep review limits, PreToolUse `Agent|Task`)
- path(s): `.claude/hooks/creep-gate.mjs` (291 lines), `.claude/hooks/creep-gate.test.mjs` (custom runner, 42 cases with Rust); log `.claude/logs/creep-gate.jsonl`.
- does: a "review" start (kind refute, or words review/critique/audit/verify/check/adversarial/lens/refute unless the kind is build/locate/extract/collect/orchestrate) is refused when: nothing was written since the last review finished; another review runs; it reviews a review output; it is the third review of one piece; a "fold/fix findings" repair round whose prompt does not say "breaking"; its target is not a stated `Deliverable: <path>` before that deliverable changed. Escape: prompt line `owner: r57-NNNN` naming a journal record with status owner. Every passing start gets a one-line `additionalContext`. `--replay <session>` CLI.
- wired by: settings.json PreToolUse `Agent|Task`.
- needs: node (regex lookbehind); transcript + `subagents/*.meta.json/.jsonl`; `library/journal` (owner escape); mtimes of the deliverable. Env `CREEP_GATE_ROOT`.
- windows: normalises `\` to `/`; no bash.
- to port: copy; owner escape needs `library/journal` and `r57-` ids; "CLAUDE.md rule 8" text is REPO's; the `Deliverable:` convention must be adopted; review words are a heuristic.
- evidence: r57-0096 (owner ruling 2026-11-25: the creep gate "refused the review start twice" for level 1 of the Rust move, then the auto-mode classifier refused a reworded third start; the one blind review dropped; evidence `research-tree/build/RUST-L1-STATE.md`); r57-0190 (measured: 29 cases; a replay over monitor round 3, 34.8 M tokens, 5 helper starts, refused none; a hook entry added to settings held a running session 8 s later); r58-0083 (left unchanged); lc1-0101 (Rust port 42/42); (raw log, supporting) 1,181 lines, 28 deny.
- status: PROVEN
- benefit: unmeasured (the owner's own figures: reviews 22 M + repairs 51 M of 265 M, r58-0080; no before/after)
- bad part: none recorded as a defect; r57-0096 shows it can block a review the owner then wanted skipped (false-block cost not measured). Conflict note: the replay (r57-0190) refused none but the live refusals (r57-0096) are recorded; see section 6.

### record-guard.mjs (PreToolUse; archived evidence, journal append-only, owner-question prefix)
- path(s): `.claude/hooks/record-guard.mjs` (66 KB); tests in `.claude/hooks/selftest.mjs` (245 cases); data `migration/source-manifest.json`, `migration/clinic-manifest.json`.
- does: (1) refuses edit/overwrite/rename/delete of archived evidence (`recovered/`, manifest-listed files, committed files under `docs/program/evidence/`); (2) refuses any write under `library/journal/` except via `node tools/journal.mjs` (Write/Edit, redirections, tee, sed -i, mv/cp/rm, PowerShell `*-Content`, Out-File, inline code, git forms that drop uncommitted journal lines); (3) refuses AskUserQuestion questions not starting `approve:`, `cap:` or `fact:`. Normalises Windows path forms (8.3, `\\?\`, `/c/`, junctions, NTFS streams, admin shares), follows cd / git -C / sh -c / heredocs, covers worktrees.
- wired by: settings.json PreToolUse `Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell`.
- needs: node; REPO layout (`library/journal/`, `tools/journal.mjs`, the two manifests); git CLI (`execFileSync`); `.claude/logs/`.
- windows: written for Windows 11 (8.3 names, `\\?\`, Git Bash `/c/`); absolute REPO path in settings.
- to port: REPO-specific (journal append-only + manifests + owner-question rule). The path-normalisation and shell-write-detection core is generic as a "protect these paths" guard; replace the protected list, drop journal and question clauses, re-point settings.
- evidence: r57-0151 (observed 2026-11-19: SessionStart + record guard + commit check wired and enforced); r57-0154 (observed live: refused a live Edit of an archived file in `recovered/`, file unchanged); t8-0113 (v3: guard 245 tests; `echo x >> library/journal/...` refused live); r57-0160 and r57-0164 (v2: selftest 124/124 then 202/202; 700 real commands allowed at ~42 ms; six breaking review findings fixed); hc1-0107 (measured gap in v1: allowed Edit of archived evidence for worktree paths, `\\?\`, `/c/`, 8.3 names, trailing dot, NTFS stream, MultiEdit, every shell write); (raw log, supporting) 427 lines, 390 deny (selftest noise included).
- status: PROVEN
- benefit: unmeasured (lc2-0501)
- bad part: open non-breaking items (r57-0518: merges, `git commit -n`, `-c core.hooksPath` pass unchecked; manifests unprotect 1,063 of 4,042 evidence files, r57-0160); t8-0500 N5 (refuses a loop variable used as a path and any command naming the word "journal"); `hc1-0107` v1 holes fixed by v2/v3; cannot see computed-path scripts, merges, cherry-picks, rebases, `--no-verify`, two clones issuing the same id (t8-0113); a question typed as plain text is not caught (README selftest blind spots).

### owner-guard.mjs (two-person ownership guard, PreToolUse)
- path(s): `.claude/hooks/owner-guard.mjs` (66 KB; copies record-guard's detection), `.claude/hooks/owner-guard.test.mjs` (17 tests); data `OWNERS.json` (REPO root).
- does: refuses writes (file tools, shell write forms, whole-tree resets while the other person's paths are dirty) to the other person's path patterns; git push/branch/update-ref touching her branches or tags; direct push to `main`; `gh pr merge|close|edit|reopen|ready` on a PR not authored by this PC's login.
- wired by: settings.json PreToolUse `Write|Edit|MultiEdit|NotebookEdit|AskUserQuestion|Bash|PowerShell`.
- needs: node; `OWNERS.json` (fails open if unreadable); `gh` CLI; git. windows: record-guard's Windows hardening; absolute REPO path.
- to port: project-specific (a teammate on one repo); do not port unless several people share the repo.
- evidence: r58-0104 (measured: wired in both settings files, 17 tests under the live hook, "seen refusing a real call twice": the top session's own check command, because a script it ran held a literal write into the teammate's folder; the builder then changed the test file, not the hook); lc6-0105 (Rust port 18 tests, 0 of 18 oracle runs differ); (raw log, supporting) 3 of 3 deny.
- status: PROVEN
- benefit: unmeasured (lc2-0501)
- bad part: the live refusal was of the owner's own check command (a misfire-class event, r58-0104); false-refusal rate unmeasured.

### owner-report.mjs (owner-facing wording check; PreToolUse wrap_up|Artifact, PostToolUse wrap_up, Stop)
- path(s): `.claude/hooks/owner-report.mjs` (17 KB), `.claude/hooks/owner-report.test.mjs` (23 tests).
- does: refuses (exit 2, one line) a text meant for the owner that shows record ids, unit names (read from `research-tree/build/`), repo file paths, money, or "in no paper": the `wrap_up` closing box, a published Artifact, and the Stop event's last message (refuses once; `stop_hook_active` lets the second stop through so it cannot loop).
- wired by: PreToolUse `mcp__ccd_turn__wrap_up|Artifact`; PostToolUse `mcp__ccd_turn__wrap_up`; Stop (first entry).
- needs: node; REPO `library/journal/` file names and `research-tree/build/{units,briefs,replays}` to build the label list; desktop-app tool `mcp__ccd_turn__wrap_up`.
- windows: no shell; absolute REPO path.
- to port: project-specific (owner's reporting preferences, REPO vocabulary); only the Stop-hook "refuse once, check `stop_hook_active`" pattern is generic.
- evidence: t8-0112 (observed: 23 self-tests; replay over 12 transcripts would refuse 18 of 71 boxes and 112 of 463 text blocks, "every hit read a real label"; seen live: a recap naming a record id was refused); r58-0083 (left unloosened); lc6-0105 (Rust port oracle 23 of 23); (raw log, supporting) 5,603 lines, 699 deny.
- status: PROVEN
- benefit: unmeasured (lc2-0501)
- bad part: t8-0500 N11 (open): the Stop check asks once in child sessions; short unit names such as `L2` can match plain text; ld5-0601: it scans data files and would refuse pages holding record ids.

### plan-gate.mjs (admission control for a planned multi-unit build)
- path(s): `.claude/hooks/plan-gate.mjs` (26 KB), `.claude/hooks/plan-gate.test.mjs` (37 tests); data `research-tree/build/plan.json`, `research-tree/build/STATE.md`; lock `.claude/logs/plan-gate.lock`; CLI `--end <agent id> <why>`; log `.claude/logs/plan-gate.jsonl` (also the source of the t8-0109 replay).
- does: on Agent for a description `"<kind>: <unit id> ..."` naming a planned unit, refuses when kind/model differs from the plan row, a dependency or earlier batch is not done, a helper for the same unit and role runs, or the batch is at its width; a SendMessage reviving an ended helper is checked like a start. PostToolUse/SubagentStart/SubagentStop only log. Active only while `plan.json` exists.
- wired by: PreToolUse and PostToolUse `Agent|Task|SendMessage`; SubagentStart; SubagentStop.
- needs: node; `plan.json` + `STATE.md`; mkdir lock; Claude Code SubagentStart/SubagentStop events. windows: no shell dependency (`Atomics.wait`).
- to port: plan.json is REPO-specific; the helper lifecycle log is the reusable part; inert without a plan.
- evidence: r57-0161 (observed 2026-11-19: 27 tests; live a planned start refused; SubagentStop fired for a background helper with the id the Agent call returned); r57-0164 (v2 37/37; "not seen live: SendMessage and SubagentStart inputs"); t8-0102 (72 admitted starts, allow-to-return median 0.32 s); t8-0109 (the app's concurrent-subagent limit replayed from its log); lc6-0105 (Rust port 37 passed); (raw log, supporting) 5,050 lines: 72 allow, 3 deny, 999 start, 2,319 end.
- status: PROVEN
- benefit: unmeasured
- bad part: ld6-0129 (reasoned, unfixed per the library): the lock goes stale after a >5 s pause so two waiters can both take it.

### design-gate.mjs + design-skills.json (skill-load gate before showing pictures; UNTRACKED)
- path(s): `.claude/hooks/design-gate.mjs`, `.claude/hooks/design-gate.test.mjs` (58 tests), `.claude/hooks/design-skills.json` (all untracked).
- does: refuses showing a picture/page/preview to the owner by a "design task" (first prompt starts `design:`, names UI/UX/wireframe words, or the state file has a `Design case:` line) until the case's skills are loaded in the transcript: picture = ux-designer, ui-ux-pro-max (only a read of `data/ux-guidelines.csv` or `charts.csv`), web-design-guidelines, impeccable (only the owner's typed `/impeccable`); build = ux-audit then design-review. Also refuses design starts not naming table `fp1-0003` and a Design case line, and any start whose prompt begins `/impeccable`. `--replay <session id>`.
- wired by: PreToolUse (matcher in 2.1: Artifact, SendUserFile, Browser preview/navigate/batch, show_widget, show_pane, Agent, Task, start_session).
- needs: node; transcripts under `~/.claude/projects/...`; `C:/Users/User/.claude/skills/<name>/SKILL.md`; `research-tree/build/*.md`; the five home-folder skills installed.
- windows: hard-codes `C:/Users/User/.claude/skills`.
- to port: owner/project-specific; the generic technique "require a skill load, verified from the transcript, before an action" is reusable. Untracked: no committed version exists.
- evidence: fp1g-0100 (observed 2026-12-01: tests 58/58, selftest 245/245, "a replay of the design session 81fb06d2 would have refused all three pictures shown"; no live refusal named); fp1-0003, fp1-0002, fp1-0004 (the skills table and owner rulings); fp1-0600 (mistake: "no hook checked that design work loaded them"; designer read ~1/10 of chapters); (raw log, supporting) 603 lines, 14 deny.
- status: UNPROVEN (tested only: 58/58 tests + one replay; fp1g-0100 names no live refusal; resolves reader conflict (a), section 6)

### migration-gate.mjs (Rust-move enforcement, other than the FM-06 rule) [RUST]
- path(s): `.claude/hooks/migration-gate.mjs` (49 KB, MODIFIED uncommitted), `.claude/hooks/migration-gate.test.mjs`; state `.claude/logs/migration-gate/`; also called by `tools/git-hooks/pre-commit` as `--gate`.
- does: gates the owner's Rust migration of the session tool (round9 workspace): (1) migration starts must name SRS.md, FAILURE-MODES.md and the skills of their PLAN.md step; (2) floor files need an `owner: r57-NNNN` record; migration callers cannot change `.claude/hooks/`, settings or git-hooks without one; (3) commit gate: with `rust/Cargo.toml` present, staged round9 files need `checks/run.mjs --level L` to pass, on protected branches only (bilal/rust-move, bilal/build, main; r58-0037); blocks `--no-verify`, `-n`, `core.hooksPath` override; (4) no Fable on migration starts, kind-per-step routing; (5) FM-05 (`git stash`, `reset --hard`, `checkout --`, `clean`, `restore .`, `cargo clean`), FM-07 (editing .rs after LNK / os error 5 or 32 until `C:/rust-work/preflight.json` is newer and passed), FM-02/FM-03 (adding `#[allow(`, `#[expect(`, `#[ignore`, `.skip(`, `todo!`, `unimplemented!`, "TODO"/"workaround" in .rs unless in `checks/allow-list.txt`), FM-27 (logs the error count of every cargo run). SessionStart(compact) re-gives the floors.
- wired by: SessionStart `compact`; PreToolUse `Agent|Task|mcp__ccd_session__start_session|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell`; PostToolUse `Bash|PowerShell`; SubagentStart; pre-commit `--gate`.
- needs: node; `docs/program/monitor/round9/{rust,migration}`, `C:/rust-work`, `C:/rust-work/preflight.json`, `checks/run.mjs`, `checks/allow-list.txt`; cargo.
- windows: Windows-targeted (LNK, os error 5/32, hard-coded `C:/rust-work`); absolute REPO path.
- to port: [RUST] the transplantable ideas are the destructive-git refusal (FM-05), banned-pattern adds in .rs (FM-02/03), environment-error-then-edit (FM-07) and the cargo error-count log (FM-27); all data (SRS, FAILURE-MODES, PLAN rows, round9 paths, owner-record regex) is REPO-specific.
- evidence: lb7-0103 (built 2026-11-24 by helper RHOOK); lb7-0104 (measured: 83 tests, selftest 245; live: a building helper's own `git stash list` refused under FM-05; PreToolUse context reaches helper transcripts); lb7-0122 (113 tests after the first-page patch); r58-0037 (hook refused every commit until a whole level passed, blocking the kit's own-copy machinery; owner-approved scoping); r58-0040, r58-0041, r58-0054 (owner rulings widening owner-record match, etc.); r58-0083 (left unchanged); (raw log, supporting) 4,754 lines, 275 deny.
- status: PROVEN
- benefit: unmeasured (RUST-REVIEW-2026-12-01: "no hand-back relayed shows a hook catching a fault the tests would have missed")
- bad part: the FM-06 loop rule is its own KNOWN-BAD block below; L1/L2/L3 gate results record FM-05/06/07/27 "did not run (no log of the migration hook)" at every level run (section 6); owner-record match was r57-only until r58-0040; harmless text refused (RUST-REVIEW item 2: `.skip(`, a `$` redirect, "step X.Y", basis format refused all 20 starts once).

### migration-gate FM-06 repair-loop rule [RUST]
- path(s): `.claude/hooks/migration-gate.mjs` (rule FM-06); test `.claude/hooks/migration-gate.test.mjs`.
- does: refuses a migration helper's further cargo run (check/build/clippy/test) when its last runs did not show fewer error lines; "two clean cargo runs then one with errors" read as a loop. Applies to every helper's cargo calls on migration starts.
- wired by: same entries as migration-gate (2.1).
- needs/windows: as migration-gate.
- to port: extract only the idea (count cargo runs with errors, stop after two with no fewer, keep `cargo test` and `clippy` counts apart); do not port as built.
- evidence: r57-0191 (measured: stopped Sonnet at 5.44 M tokens on counts 0,0,24; the 24 were clippy lints `cargo check` cannot see; a fresh Opus reached parity at 8.37 M); r58-0044 (owner-approved fix after it counted clean runs and mixed test with clippy and stopped four sound builders; added the missing `reset --hard` case to the test); r58-0110 (stopped the fanout-gate builder at 0,0,7); r58-0112 (two of five Rust-only round builders stopped again, counts 0,3,3; finished by a fresh helper); r58-0500 item 2 (left open for owner); r58-0056 (three checks not about the tool no longer count); L1/L2/L3 results (FM-06 "did not run").
- status: KNOWN-BAD (misfired on sound code repeatedly; fixed once (r58-0044), recurred (r58-0112), unrepaired in the kit per r58-0500)

### hypothesis-gate.mjs (research-method gate; MODIFIED uncommitted)
- path(s): `.claude/hooks/hypothesis-gate.mjs` (27 KB), `.claude/hooks/hypothesis-gate.test.mjs` (25 tests); `tools/check-hypothesis.mjs`, `tools/check-got.mjs`; data `docs/program/learning/MECHANISMS-{NEURAL,DATA}.md`, `docs/program/hypotheses/`, `.claude/hooks/builds.json`.
- does: (1) before writing a `docs/program/hypotheses/*-HYPOTHESIS-*.md` the session must have fully read both learning files after its last compaction; (2) form check (labels Depends on / Alternatives / Ruled out / Choice / Why / Rests on / Refuted if); (3) no step under research-run roots `data2`/`model2` or a rented machine (ssh/scp/rsync/runpodctl) without a valid `<file>.pass.json`; (4) a hypothesis must carry `Search: <folder>` whose "What was actually done" equals `check-got --ledger`. Writes no log.
- wired by: PreToolUse `Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell|Agent|Task|mcp__ccd_session__start_session`.
- needs: node; REPO docs paths; transcripts; node crypto; builds.json. windows: Windows transcript paths; no shell.
- to port: project-specific (owner's research method for a model/data build); not applicable to a Rust app. Generic idea only: "read the file fully before writing it", checked from the transcript.
- evidence: r58-0017 (owner ruling ordering hypotheses and the hook); r58-0021, r58-0027 (form widened, graph-of-thoughts rule); lb3-0120; r58-0071; lc6-0105 (Rust port: 26 tests, oracle 197 of 243 match, 0 differing for it). No live-refusal record found; the hook writes no log.
- status: UNPROVEN (tests and Rust oracle only)

### floor-gate.mjs (Stop hook; UNTRACKED) [RUST]
- path(s): `.claude/hooks/floor-gate.mjs` (360 lines, untracked), `.claude/hooks/floor-gate.test.mjs` (33 tests), data `.claude/hooks/builds.json`; reads `research-tree/build/rust-plan/`, `RUST-TOP-STATE.md`, `rust-handback/`, `.harness/landings.jsonl`, `.claude/logs/unit-gate.jsonl`; writes `.claude/logs/floor-gate/log.jsonl`, `.claude/logs/builds-last-good.json`.
- does: Stop hook: if the session is the Rust top (first `Session <8>` line of RUST-TOP-STATE.md) or the last session of a `builds.json` entry, and a plan row is ready (unit json, `needs` met, no helper started, no `Hold <unit>: <reason with digit>`) and a slot is free (count-gate `--status` under 20; lane under its WIDTHS width), it blocks the stop (`{"decision":"block","reason":..}`) at most 8 times in a row, then lets through. An unusable builds.json blocks held sessions naming the fault. Fails open on internal error.
- wired by: settings.json Stop (second entry, `timeout: 30`).
- needs: node (`spawnSync(process.execPath, [count-gate.mjs, '--status', ...])`); count-gate.mjs, builds.json, unit-gate log, the rows/state/handback layout, `.harness/landings.jsonl` written by `kit-unit`. Hard-coded: `research-tree/build/rust-plan`, `RUST-TOP-STATE.md`, `WORD='Rust'`, `MAX_BLOCKS=8`.
- windows: spawns node via `process.execPath`; lower-cased path compare.
- to port: tied to this repo's "Rust move"/model-build unit scheme; port only if the new project reproduces the unit-plan scheme. Reusable concept: a Stop hook that refuses to end a turn while ready work exists (rule U5, `research-tree/build/RUST-RUN.md` section 4).
- evidence: lb7-0122 (measured: 27 tests; unit-gate 20); lb7-0123 (observed: planted checks on the real hooks: the floor gate blocked the first-page coordinator's Stop while fp-F0, fp-F1a, fp-L were ready; the Rust top's own Stop passed); lb7-0503 (open: the Rust top's unit gate reads fp- rows; its floor gate never demands one); lb8-0108 (hard-coded one state file and prefix); r58-0038, r58-0053 (owner enforcement orders); (raw log, supporting) 28 block events.
- status: PROVEN (live firing seen only in planted checks on the real hooks, lb7-0123; no record of a real fault caught)
- benefit: unmeasured
- bad part: none as a defect; hard-coded to one build's state file and prefix (lb8-0108), builds.json must be valid or held sessions block.

### unit-gate.mjs (builder and copy rules of the unit plan; UNTRACKED) [RUST]
- path(s): `.claude/hooks/unit-gate.mjs` (777 lines, untracked), `.claude/hooks/unit-gate.test.mjs` (32 tests); log `.claude/logs/unit-gate.jsonl`, lock `.claude/logs/unit-gate.lock`, `.claude/logs/builds-last-good.json`.
- does: U1 (a builder's kind/model must match its plan row; needs landed; one helper per unit; Phase B prompt must carry `Deliverable:` naming its copy, the row's skill files and a `limit` line with the row's limit_M); U2 (a non-unit start naming the Rust workspace or a unit copy); U3 (a unit builder writes only in its copy, build folder, ready file, hand-back); U4 (no git commit/merge/reset/rebase on the landing branch, nor moving it); U6 (no revival of finished helpers); plus a skills-table check per build entry. PostToolUse logs the start -> unit map. Acts only for sessions named in RUST-TOP-STATE.md or in a build state file while its rows folder exists.
- wired by: PreToolUse `Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell`; PostToolUse `Agent|Task`.
- needs: node (`execFileSync('git', ...)`, `Atomics.wait`); `research-tree/build/rust-plan/*.json`, `RUST-TOP-STATE.md`, builds.json, `.harness/kit.json`, `.harness/landings.jsonl`. Hard-coded: `C:/rust-work/units`, `docs/program/monitor/round9/rust`, `research-tree/build/briefs/`, skill regexes for rust-best-practices, tauri-*, wasm-note. Needs git on PATH.
- windows: lower-cased `/`-normalised paths; accepts `C:/`, `C:\`, `/c/`; U4 parses bash AND PowerShell (cd, pushd, set-location); runs git per Bash call mentioning "git" (10 s timeout).
- to port: bound to the Rust move's units/copies/landing run; rewrite or drop. Generic ideas: U4 (protect a landing branch) and U6 (no revival).
- evidence: lb7-0122, lb7-0123 (observed: refused an fp-F3 start on Opus when its row says Sonnet), lb7-0120 (the gate patch was first blocked by the migration gate), fp1-0014 (owner approval), r58-0071, lb3-0120, lb8-0108, lc6-0105; (raw log, supporting) 772 lines, 121 deny.
- status: PROVEN (live firing seen only in planted checks on the real hooks, lb7-0123; no record of a real fault caught)
- benefit: unmeasured (RUST-REVIEW: no hand-back shows a hook catching a fault the tests would have missed)
- bad part: lb7-0503 gap (the Rust top's unit gate reads fp- rows); tied to one build.

### builds.json (data for unit-gate, floor-gate, hypothesis-gate; UNTRACKED)
- path(s): `.claude/hooks/builds.json` (untracked).
- does: list of builds the gates hold: `first-page` (state `research-tree/build/FIRST-PAGE-BUILD-STATE.md`, prefix `fp-`, rows `research-tree/build/rust-plan`, word `Rust`, handback `research-tree/build/rust-handback`, code `docs/program/monitor/round9/rust` and `{copies}`; owner fp1-0013) and `model` (state `MODEL-BUILD-STATE.md`, prefix `mb-`, rows `research-tree/build/model-plan`, project `C:/model-build/repo`, skills table `research-tree/build/worker-skills/worker-skills.json`; owner r58-0071). Required fields name, state, prefix, rows, word, handback, code, string `project`.
- needs: hard-coded `C:/model-build/repo`. windows: absolute drive paths.
- to port: dead weight for a new project; an unreadable or missing list makes both gates refuse every start of a held session ("no last usable list: every session counts as held"), so do NOT wire unit-gate or floor-gate without a valid list.
- evidence: lb3-0120, lb3-0520 (open: Rust ports of these hooks not changed), r58-0071, fp1-0013, fp1-0014; used by the live firings of lb7-0123.
- status: PROVEN
- benefit: unmeasured (data file)

### library-start.mjs (SessionStart context injection)
- path(s): `.claude/hooks/library-start.mjs` (44 lines, installed version 0); log `.claude/logs/library-start.jsonl`; staged version 1 at `research-tree/build/library-fix/B-hook/` (install lines in `research-tree/build/library-fix/B.md`), never installed (the app refused edits under `.claude/`).
- does: at every SessionStart (start/resume/clear/compact) prints `additionalContext` cut to 9,000 chars: pointer to read `library/INDEX.md`, how to run `bash library/lookup.sh`, a list of enforced hooks, the "Before you do this, look this up" table from INDEX.md, and the line marked `N. NEXT`. After compaction the head says the summary is not the record.
- wired by: settings.json SessionStart (no matcher; also covers compact).
- needs: node; `library/INDEX.md` with `## Before you do this` and a `\d+. NEXT` line; text mentions `bash library/lookup.sh` (Git Bash). Windows: none beyond `path.resolve`.
- to port: only worth keeping as a template for "inject a project orientation block at start and after compaction"; replace INDEX.md parsing and text.
- evidence: r57-0154 (observed live 2026-11-19: SessionStart text reached a session at start, 8,107 chars, and after compaction, 8,160); r57-0151 (23 tests); ld5-0600 (mistake: the log has no session field and selftest runs pollute it); (raw log, supporting) 515 lines, last 8,945 chars. Conflict (c): AUDIT-2 M05 (`library/AUDIT-2-2026-12-04.md`) says the installed v0 prints 9,089 chars, ends "| Carry ... (cut ...)" and has no NEXT line, never tells a session to write records; section 6.
- status: PROVEN
- benefit: unmeasured (no measurement that recall improved; the recall tests measure `lookup.sh`, not this hook)
- bad part: AUDIT-2 M05: installed v0 cuts the NEXT task and never says "write records"; v1 (staged) would announce a task answered ten days ago and its untracked-file warning cannot fire (`git ls-files --others`); hc1-0502 O8 (a compaction keeping NEXT) never observed.

### got-reminder.mjs (UserPromptSubmit reminder for "graph of thoughts")
- path(s): `.claude/hooks/got-reminder.mjs` (33 lines), `.claude/hooks/got-reminder.test.mjs` (2 tests); related `tools/check-got.mjs`, `research-tree/build/briefs/GOT-GATE.md`, `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`.
- does: if the owner's prompt matches `(graph|tree|forest) of thought(s)` or `graph thinking`, adds a 12-line reminder (run the method in the open, GRAPH-PLAN.md, thoughts.jsonl, `node tools/check-got.mjs <folder>`). Otherwise nothing; refuses nothing; writes no log.
- wired by: settings.json UserPromptSubmit. needs: node; stdin `prompt`. windows: none.
- to port: only if the user wants that method rule; remove REPO references.
- evidence: r58-0027 (owner ruling: "a rule, enforced"); no journal record names `got-reminder`; no log to show it firing.
- status: UNPROVEN (tests only; no record of a live firing)

### journal-watch.mjs (PostToolUse journal integrity report)
- path(s): `.claude/hooks/journal-watch.mjs` (94 lines), `.claude/hooks/journal-watch.test.mjs` (12 cases); depends on `tools/journal-rules.mjs`, `tools/journal.mjs`, `library/journal/**`, the journal seal under the git common dir; log `.claude/logs/journal-watch.jsonl` does not exist (never logged).
- does: after each Bash/PowerShell call, stats every file under `library/journal` in the session's checkout and the main checkout against the sizes/times the journal tool last wrote; where they differ asks git/rules whether the file is in a state the tool wrote; reports (exit 2, stderr) a file changed or removed outside `node tools/journal.mjs`, once.
- wired by: PostToolUse `Bash|PowerShell`. needs: node (top-level await), git. windows: none.
- to port: only with the append-only journal; otherwise drop.
- evidence: t8-0113 (observed 2026-11-24: 12 tests; "Not seen live: the watch's after-report"); ld5-0103 ("acts" value corrected from reports to reminds); t8-0104 (tool run 256-281 ms).
- status: UNPROVEN (tests only; the report path never seen firing)

### hook-under-test.mjs (test-support module)
- path(s): `.claude/hooks/hook-under-test.mjs` (37 lines).
- does: runs `node <hook>.mjs` normally; with env `KIT_HOOK_BIN_DIR` set runs the Rust port `<dir>/kit-<hook>[.exe] --clone=<clone>` instead, so one test file checks both JS and Rust.
- wired by: used by `.claude/hooks/*.test.mjs` and `harness-kit/hooks/kit-start.test.mjs`; not in settings.
- needs: node `child_process.spawnSync`, env `KIT_HOOK_BIN_DIR`, a built `harness-kit/rust` workspace. windows: appends `.exe` on win32.
- to port: useful only to check Rust re-implementations of hooks against JS oracles.
- evidence: lc2-0104 (porting rule: a hook is done when its own test file passes against it with and without); lc1-0103 (program test counts per hook: window-ceiling 135, creep 42, count 30, fanout 49, start 10, tokens 8); r58-0112; lc4-0104 (L3 payload parity 154/215 at l3-gate-2, later fixed to 215/215 at l3-gate-3, lc5-0303).
- status: PROVEN
- benefit: unmeasured (test tool)

### selftest.mjs (hooks self-test)
- path(s): `.claude/hooks/selftest.mjs` (330 lines).
- does: `node .claude/hooks/selftest.mjs [--guard <file>]` feeds made-up inputs to record-guard (journal append-only, archived evidence, AskUserQuestion prefixes, worktrees, path forms, Bash/PowerShell write patterns, git stash/force-switch, UNC/volume paths), tier-hook folder check, library-start text, and checks that every `node "<path>"` named in the settings files exists (A13). Builds a throwaway git repo and worktrees under `os.tmpdir()`.
- needs: node, git, `cmd.exe /c` (8.3 names), `mountvol`, `junction` symlinks, `os.hostname()`; REPO files `library/journal/2026-11-19/r57*.jsonl`, `migration/source-manifest.json`, `CLAUDE.md`, `library/INDEX.md`; writes hook log lines in `.claude/logs`.
- windows: written for Windows (junctions, 8.3 names, `\\?\`); some cases skipped if the volume lacks short names.
- to port: the structure (feed JSON to a hook, check the exit code) is the generic pattern; all cases are REPO-specific.
- evidence: lb7-0104 (measured: 245 passed 0 failed on 2026-11-24); lb7-0122 (245 after the gate patch); hc1-0106 (23/23 earlier); ld5-0600 (mistake: selftest runs pollute logs).
- status: PROVEN
- benefit: unmeasured (test tool)

## 2.3 Rust kit `harness-kit/` [RUST]

Facts: workspace `harness-kit/rust/` (`Cargo.toml` resolver 3, edition 2024, `rust-version = "1.100"`, members `crates/*`; deps only `serde_json 1` and `regex 1` plus path dep `kit-core`; `Cargo.lock` 15 crates from crates.io; `rust-toolchain.toml` channel `1.100.0`, profile minimal, components clippy + rustfmt; `DESIGN.md`). 12 crates: kit-core (library), kit-queue (library + binary) and ten binaries. Built executables dated 2026-11-30 19:15 sit in `harness-kit/rust/target/release/` (kit-check, kit-count-gate, kit-creep-gate, kit-fanout-gate, kit-queue, kit-setup, kit-start, kit-tier-hook, kit-tokens, kit-unit, kit-window-ceiling). Kit is Rust-only at run time by owner ruling r58-0019: "There is no JavaScript hook behind the programs: without Rust nothing is wired". Only the hook programs and commands use no node at run time; node is needed only for `check-clone.mjs`, `basis.build.mjs` and the `*.test.mjs` files. Evidence common to every crate below: "no live Claude Code session has run on the kit's wired programs, and nothing of the kit has run on macOS" (r58-0500 item 3, r58-0112); each port is judged by the JS hook's own test file run both ways (r58-0108, r58-0112, lc1-0100..0104) and by the one blind review's differential on real transcripts (r58-0111: fan-out 250/250, creep 150/150, window ceiling 612/612 same exit and text). Speed per call, Node vs Rust, median of 20 runs on Windows 11, Ryzen 9 7900X, one run, sample inputs (r58-0109): kit-start 41.8 -> 7.9 ms, window-ceiling 45.0 -> 8.7, tier 42.2 -> 6.2, count-gate 47.3 -> 14.5, fanout 44.2 -> 10.3, creep 45.8 -> 16.5 (2.8-6.8x); no session total measured. Hard-coded values common to the kit: the clone path (`--clone=<clone>`) baked into every settings command by `kit-setup --apply`, the model id `claude-opus-5-5` with `autoCompactWindow` 400000, `C:/Program Files/Git/bin/bash.exe` in `check-clone.mjs`. `harness-kit/rust/` sources hard-code no `C:/rust-work` path (grep: none); the REPO's own `.harness/kit.json` does.

### kit-core (library crate) [RUST]
- path(s): `harness-kit/rust/crates/kit-core/` (context, input, js (25 KB, reproduces JavaScript behaviour: UTF-16 length, trim, number printing, toFixed, Date.parse, sort order), lib, log, outcome, paths, tokens, transcript; 44 `#[test]`).
- does: shared code for every hook: arguments and kit mode, hook JSON input, Outcome (Pass 0, Say 0, Refuse 2, Context, Fail 1), jsonl log writer, transcript lines, token counting (once per message id, last usage wins), Node-compatible path functions.
- wired by: library only. needs: cargo, serde_json, regex. windows: strips `\\?\`; lower-case path compare off Linux.
- to port: copy whole; for a pure-Rust project keep context, input, outcome, log, transcript, tokens and drop most of `js.rs`.
- evidence: `harness-kit/rust/DESIGN.md` ("do not edit it"; list "JavaScript behaviours easy to get wrong"); lc2-0104, lc2-0105; r58-0110 (built in a 10.80 M-token helper job). No record tests kit-core alone; the 44 tests are counted, not run by this report.
- status: UNPROVEN (tested only, through every ported hook's test file)

### kit-start (SessionStart hook) [RUST]
- path(s): `harness-kit/rust/crates/kit-start/src/main.rs`; test `harness-kit/hooks/kit-start.test.mjs` (10 cases, Rust only; the JS twin was removed as a duplicate).
- does: injects the clone path, `harness-kit/RULES.md` (22 rules, 5,992 chars; cut at 9,000), the state files in `<project>/.harness/` (not WIDTHS.md), and after compaction a line "the summary is not the record". Refuses nothing; exit 0 even on unreadable input. Log `<project>/.claude/logs/kit-start.jsonl`.
- wired by: settings.local.json SessionStart (no matcher), command `"<clone>/harness-kit/rust/target/release/kit-start" --harness-kit "--clone=<clone>" "--project=<project>"`; sources startup, resume, clear, compact.
- needs: RULES.md in the clone. windows: `.exe`; forward-slashed paths.
- to port: replace RULES.md content with the new project's rules, keep the 9,000 cut.
- evidence: r58-0108 (10/10 both ways); lc1-0103 (10 passed); r58-0109 (speed); README "Speed" 42.5 vs 6.7 ms.
- status: UNPROVEN (tested only, not live)

### kit-tier-hook (PreToolUse `*`) [RUST]
- path(s): `harness-kit/rust/crates/kit-tier-hook/src/main.rs` (12 `#[test]`); reads `<clone>/.claude/hooks/tier-routes.json`.
- does: ports tier-hook.mjs; also refuses a child session in a folder without the kit wired; in kit mode (on trial) refuses a helper start with no `effort` or one not in the kind's `efforts`. Refuses kind `constructor`.
- wired by: PreToolUse `*`. needs: tier-routes.json in the clone (kit mode reads the clone's, not the project's).
- to port: edit the routes file for the user's models (Fable); effort lists are r57-0207 design.
- evidence: lc1-0104 (tier-hook.test.mjs 30 passed 1 skipped against the program; 20 passed 11 skipped JS; effort check never run live); lc2-0105 (the `constructor` departure); r58-0109; r58-0112.
- status: UNPROVEN (tested only; effort check on trial, never run live)

### kit-window-ceiling (PreToolUse `*`) [RUST]
- path(s): `harness-kit/rust/crates/kit-window-ceiling/` (handover.rs, jsx.rs, limits.rs, main.rs, reading.rs; 19 `#[test]`).
- does: ports window-ceiling.mjs. Coordinator (`kind orchestrate` in a state file `<project>/.harness/<NAME>-STATE.md`, line `Session 1a2b3c4d, kind orchestrate`): hand-over line W* (measured 247-273 K, r57-0171). Others: checkpoint line ~330 K on Opus (compaction at 368 K, window assumed 400 K). Fable: no fixed line, compaction cap. Modes `--test`, `--test-off`, `--show <transcript>`.
- wired by: PreToolUse `*`. needs: `modelSettings.<id>.autoCompactWindow` (setup adds 400000 for `claude-opus-5-5` only where the user has none); transcripts under `~/.claude/projects`.
- windows: compares paths case-insensitively. to port: if Opus compacts earlier than 330 K the line is never reached; model id is hard-coded.
- evidence: lc1-0100 (134/134 both ways, `--show` identical on 39 outputs); r58-0111 (612/612 calls; found F1: no Opus line on a machine without the owner's model settings, fixed with a 400 K fallback); r58-0112 (135 cases).
- status: UNPROVEN (tested only; differential replay on real transcripts)

### kit-count-gate (PreToolUse `Agent|Task|SendMessage`) [RUST]
- path(s): `harness-kit/rust/crates/kit-count-gate/` (count.rs, main.rs, text.rs, widths.rs; 19 `#[test]`).
- does: ports count-gate.mjs: refuses a 21st running helper and any start past a width/hold in `<project>/.harness/WIDTHS.md` or an unparseable WIDTHS line; `--status <session>`; `--end <helper id> "<why>"` frees a helper killed by an app restart.
- needs: `~/.claude/projects/<project>/<session>/subagents` (or `$CLAUDE_CONFIG_DIR`); WIDTHS.md. windows: transcript dir name = project path with non-alnum -> `-`.
- to port: none beyond `--project`; the limit 20 is the app's.
- evidence: lc1-0102 (29/29 both ways; `--status` same output on the real clone; `--end` never run on a real session); r58-0111 F2; r58-0112 (30 cases).
- status: UNPROVEN (tested only; `--end` never run live)

### kit-fanout-gate (PreToolUse `Agent|Task`) [RUST]
- path(s): `harness-kit/rust/crates/kit-fanout-gate/` (cap, fsx, jsadd, jsv, limit, lines, main, meter, patterns, state; 21 `#[test]`); data `harness-kit/basis.json`, `<project>/.harness/basis.json`.
- does: ports fanout-gate.mjs: limit line with a basis id from `basis.json`/project basis; `Cap` and optional `Meter line %` in the state file; get_usage reading rule (earlier message, under 26 min).
- needs: the desktop app's `mcp__ccd_session_mgmt__get_usage`; else `--no-usage-tool` at `--apply` (meter rule off, each log line says so; K4 by hand). windows: n/a.
- to port: terminal Claude Code has no get_usage, so pass `--no-usage-tool`; basis ids are REPO measurements; create own ones with `kit-tokens --basis`.
- evidence: r58-0108 (48/48); r58-0111 (250/250 differential); r58-0112 (49 cases); check-clone feeds `token limit 2 M (expected about 1 M, basis r58-0104)` pass and `1 M` refuse.
- status: UNPROVEN (tested only)

### kit-creep-gate (PreToolUse `Agent|Task`) [RUST]
- path(s): `harness-kit/rust/crates/kit-creep-gate/` (decide, main, rules, session; 14 `#[test]`).
- does: ports creep-gate.mjs (same refusals). needs: transcripts; `CREEP_GATE_ROOT` or `--project`; a journal of owner records for `owner:` ids (a project has none unless it supplies one).
- to port: rules are tuned to this repo's review vocabulary; read `rules.rs` first; no escape in a user's repo.
- evidence: lc1-0101 (42/42 both ways; differential on 41 real transcripts, 462 comparisons, 0 differ; 33 odd inputs 0 differ); r58-0111 (150/150).
- status: UNPROVEN (tested only)

### kit-tokens (command) [RUST]
- path(s): `harness-kit/rust/crates/kit-tokens/src/` (main.rs, ojson.rs; 9 `#[test]`); test `harness-kit/tokens.test.mjs` (8 cases).
- does: per-helper token cost (input + cache creation + cache read + output, once per message id) from `~/.claude/projects/<munged>/<session>/subagents/agent-*.jsonl` + `.meta.json`; `--project <repo> [session]`; `--basis "<what it did>" <helper id>` appends `own-NNNN` (status measured) to `<project>/.harness/basis.json`, which fanout-gate accepts.
- needs: `$CLAUDE_CONFIG_DIR` or `~/.claude`; `date +%Y-%m-%d` on PATH (Git Bash). windows: munging Windows-aware.
- to port: runs from the new project's folder; no change.
- evidence: lc1-0103 (8 passed); r58-0116 (JS tokens.mjs equals tokens-self.mjs on three real helpers); t8-0111 (the fan-out counter used the same rule: 751.4 M vs 750.2 M by hand); r58-0102, r58-0110 (counts made with the JS predecessor).
- status: UNPROVEN (tested only; Rust version not shown used on a real build)

### kit-queue (heavy-command queue; library + binary) [RUST]
- path(s): `harness-kit/rust/crates/kit-queue/src/` (json, kit, lib, main, queue, sys; 12 `#[test]`); used internally by kit-check and kit-unit and by `research-tree/build/tools/lander.mjs`.
- does: `kit-queue [--dir DIR] [--label N] [--heap MB] [--timeout-s N] [--max-timeout-s N] [--wait-s N] -- <program> [args]`, `--capacity [N]`: slots in `<dir>/capacity.txt`; runs the command tree at below-normal priority; caps Node heap via NODE_OPTIONS; a timeout (exit 124) ends the whole tree (`taskkill /T` on Windows; process group off Windows: written, not run); jsonl log. Exits: command's own, 124, 75 no slot within --wait-s, 127, 64. Capacity never above processor count; `queue_slots` default 4.
- wired by: command line (`kit-queue --dir <project>/.harness/lane -- <command>`). needs: processor count; `.harness/lane*` folders. windows: yes (taskkill).
- to port: set capacity for the new machine (`kit-check --measure`); use as is.
- evidence: `.harness/lane-cargo/log.jsonl` (raw log, supporting): 889 queued cargo runs (384 test, 340 clippy, 110 build, 43 check, 7 fmt, 3 tauri; 701 exit 0, 184 exit 101; max wait 135,527 ms) and `.harness/lane/log.jsonl` (lander checks); lb7-0119 (measured: 390 gated cargo runs, median 3.1 s, max 187 s; at most 2 gated cargo builders at once against 7 planned); the log does not name which binary ran (the Rust kit-queue of 2026-11-30 or the JS predecessor); node-test measurement for 4 slots: r57-0159, hc1-0101 (1.06-1.15x each at 4 at once, c_eff 3.67/4), r57-0127 (780 commands via the JS lane).
- status: PROVEN
- benefit: measured for node tests at 4 slots (r57-0159, hc1-0101, one machine, one run); Rust cargo runs: unmeasured; above 4 not measured (RESULTS §5)
- bad part: the older JS lane had design faults (see 2.9); whether kit-queue fixed them: no record.

### kit-check (command) [RUST]
- path(s): `harness-kit/rust/crates/kit-check/src/main.rs` (0 `#[test]`; tested by `harness-kit/parallel/parallel.test.mjs`, 6 of 6).
- does: runs the project's test files N at once through the queue with `check_one` of `<project>/.harness/kit.json` (default N = `queue_slots`); `--at N`; `--measure` runs the set at 1, 2, 4, 8 at once and writes `<project>/.harness/check-measure.json`; honors `shards`; a file that collects no tests exits 5 (fail). Exits 0 pass, 1 fail/no result, 64 usage, 70 internal.
- needs: `kit.json` (test_files globs, check_one, shards), git, kit-queue. windows: yes.
- to port: kit.json shipped for pytest and node `--test` only; for Rust `test_files` globs and `{file}` fit poorly (cargo test is per crate or binary): write a cargo-based config; no cargo example exists (NO-EVIDENCE it works).
- evidence: `.harness/notice-unit.txt`: "kit-unit and kit-check themselves have run only in their tests (toy repositories with node --test, on Windows)"; no `.harness/check-measure.json` exists; r58-0112 ("6 of 6"); technique measured: 596 s -> 264 s -> 120.4 s (r57-0103, hc1-0100, r57-0159, section 2.9).
- status: UNPROVEN (tested only on toy repositories; pytest defaults never ran)

### kit-unit (unit copies and one-at-a-time landing) [RUST]
- path(s): `harness-kit/rust/crates/kit-unit/src/main.rs` (43,891 B; 0 `#[test]`; tested by parallel.test.mjs); JS original `research-tree/tools/land.mjs`.
- does: `start <name>` makes branch `<unit_prefix><name>` from the landing-branch tip plus a git worktree at `<copies_dir>/<name>`; `land <name> [test files]` runs one landing at a time (`.harness/land.lock`), `git merge --no-ff` in `<copies_dir>/_landing`, check through the queue (`check_all` or each named file with `check_one`), pass keeps the merge, fail resets the landing branch (undone); `list`, `report`. Exit 0 landed, 1 check failed and merge undone, 2 conflict aborted, 4 recheck failed, 5 no result and undone, 6 nothing to merge, 64 usage / another landing running. Writes `.harness/landings.jsonl`. Nothing is pushed. No verb removes landed copies (manual `git worktree remove` + `git branch -d u/<name>`).
- wired by: command line; `research-tree/build/tools/lander.mjs` spawns `kit-unit land <unit> [tests] --project <ROOT>`.
- needs: git worktrees, `.harness/kit.json`, kit-queue, a landing branch (`build`, made from HEAD, not checked out elsewhere), prefix `u/`; copies outside OneDrive and Documents (`C:/rust-work/units`).
- windows: yes; REPO's kit.json holds absolute Windows paths.
- to port: write a new `.harness/kit.json` (`check_all` e.g. `cargo clippy -- -D warnings && cargo test`), `copies_dir` outside the project and the cloud-synced folder; do not copy REPO's kit.json (names `lander.mjs` and `C:/rust-work`).
- evidence: r58-0037 (owner approved scoping the migration hook so builders land through kit-unit start/land; 7 builders at once counted r57-0128); lb7-0117 (89 of 112 plan rows have a first passing landing; median 16.9 min; up to 21 units overlapped); raw log `.harness/landings.jsonl` 196 lines (pass 156, fail 58, none 6, not-run 8; one exit-2 conflict on `protected.sha256`; ran_s 0.3 to 376 s) (raw log, supporting); `research-tree/build/RUST-DAY-INVESTIGATION-2026-12-01.md`: "86 passed, 22 failed their check and were undone, 7 conflicts (6 on the one shared targets.json)" for the day to 14:00; SPEEDUPS: the JS method landed 25 times, 3 undone by failing tests, 2 stopped by conflict (r57-0128 build). `.harness/notice-unit.txt` still says it ran only in tests (predates the Rust move). Binary identity: `lander.mjs` source spawns `kit-unit`; `kit-unit.exe` dated 2026-11-30.
- status: PROVEN
- benefit: unmeasured (r57-0128 counted collision grain, did not run; `research-tree/build/RUST-REVIEW-2026-12-01.md` "Where it stands": 45 pieces landed in ~1.8-2.5 h, but "coordination and rules cost about as much as the building")
- bad part: no verb removes landed copies (lc1-0501 open); lc1-0501: set-up must copy `kit.example.json` to `.harness/kit.json`.

### kit-setup + `setup.sh` / `setup.cmd` [RUST]
- path(s): `harness-kit/rust/crates/kit-setup/src/` (build, json, main, own, tests (22 `#[test]`), wiring); `harness-kit/setup.sh`; `harness-kit/setup.cmd`.
- does: dry run by default; `--apply [--fetch] [--project <folder>] [--no-usage-tool]`, `--status`, `--remove`. Wrappers run `cargo run --release --locked [--offline] --manifest-path harness-kit/rust/Cargo.toml -p kit-setup -- <args>` with `CARGO_TARGET_DIR=harness-kit/rust/target`; offline unless `--fetch` (`RUSTUP_AUTO_INSTALL=0` offline); exit 101 offline means rerun with `--fetch`; no cargo gives "cargo was not found" exit 1 and changes nothing. `--apply` builds every crate (`--locked --offline`), wires six programs into `<project>/.claude/settings.local.json` (each carries marker `--harness-kit`), writes `env.CLAUDE_CODE_FORK_SUBAGENT = "0"`, `modelSettings {"claude-opus-5-5": {"autoCompactWindow": 400000}}`, and (clone only) `skillListingMaxDescChars = 1` and FixFlow skills (13) / agents (12) off via `env.HARNESS_KIT_OFF` + skillOverrides/deny only where the file has no value; makes `<project>/.harness/` with `kit.json` (copy of `harness-kit/parallel/kit.example.json`), `WIDTHS.md`, `briefs/`. Never writes `.claude/settings.json` or `.gitignore`, sets no git option, prints the .gitignore lines to add (`.claude/settings.local.json`, `.claude/logs/`, `.harness/lane/`, `.harness/lane-measure/`). `--remove` removes exactly what `--apply` recorded; `.harness/` stays.
- wired by: command line. needs: rustup, cargo, git, the pinned toolchain 1.100.0 (fetched with `--fetch`), 15 crates in the cargo cache else it stops with the list (first build needs `--fetch`; ~24 s on 12 cores afterwards).
- windows: `setup.cmd` is the Windows entry (call from PowerShell as `& "...\harness-kit\setup.cmd" ...`); check-clone runs it through cmd.exe; paths containing `"`, `$`, backquote, backslash or a line break are refused ("move folder to a plain path"; spaces are not listed as forbidden); the new-project path `C:\Users\User\OneDrive\Documents\My Driver` contains spaces.
- to port: run `setup.cmd --apply --fetch --project "<new folder>" --no-usage-tool` from the clone; the clone must stay where it is (absolute path baked into each command) or copy the compiled exes elsewhere and re-wire. Procedure and hard-coded values: block "Kit install procedure" below.
- evidence: r58-0112 (22 cargo tests = 58 ported + 7 new; applied, applied again, applied for a second project and removed); r58-0111 (applied/again/other project/removed with the person's own entries byte-identical); check-clone passed every line after the round (~3 min, Node 24); not run: macOS, Linux, a live session on the wired programs, `--fetch` against crates.io ("run only with a stand-in for cargo").
- status: UNPROVEN (tested only; no record shows it applied to a live working project)

### basis.json and basis.build.mjs
- path(s): `harness-kit/basis.json` (readers disagree on size: 18 records per library r58-0108, 21 per the file as read by the kit reader; ids include hc1-0104, hc1-0110, r57-0115, r57-0139, r57-0170, r57-0171, r57-0173, r57-0184, r57-0210, r57-0604, r57-0614, r58-0102, r58-0104, t7-0111, t7-0602, t7-0608, t8-0107, t9-0102), `harness-kit/basis.build.mjs`.
- does: measured/observed token-cost records (id, status, date, claim cut to 300 chars) accepted as `basis <id>` by kit-fanout-gate; `node harness-kit/basis.build.mjs [--check]` rebuilds from `library/journal`; runs only where `library/` exists, else exit 1.
- to port: REPO's own measurements; only generic ones (fixed load 56-60 K, hc1-0104) plausibly transfer; role costs for another workload do not. Make own records with `kit-tokens --basis`.
- evidence: itself; library/README "Not done yet": five readers match ids with exactly four digits (fanout-gate.mjs, migration-gate.mjs, owner-report.mjs, `harness-kit/basis.build.mjs`, `docs/program/monitor/build/snapshot.mjs`) and 3 evidence paths point at removed files (`harness-kit/setup.mjs`, `harness-kit/tokens.mjs`).
- status: UNPROVEN (data file; generated; no live basis-driven refusal recorded for the Rust gate)

### kit.json examples (`harness-kit/parallel/kit.example.json`, `kit.node.example.json`)
- path(s): `harness-kit/parallel/kit.example.json` (pytest), `harness-kit/parallel/kit.node.example.json` (node --test); copied by setup to `<project>/.harness/kit.json`.
- does: fields `test_files` (globs), `check_one` (argv with `{file}`, `{args}`), `check_one_timeout_s` (600 / 300), `check_all` + `check_all_timeout_s` (1800 / 900; timeout = landing no-result, undone, exit 5), `landing_branch` ("build"), `unit_prefix` ("u/"), `copies_dir` ("../{project}-units", outside the project, never inside `.claude`), `queue_slots` (4; never above processor count), `shards` ({}; shards must cover all tests; node form `--test-name-pattern=` / `--test-skip-pattern=`). Keys starting `//` are notes; the header still names `unit.mjs`/`check.mjs`.
- caveat in the file: "These defaults are for pytest and were NOT run: Python is not on the PC the kit was built on (2026-11-25)".
- to port: author a cargo-based config (`check_one`/`check_all` e.g. `cargo test`); REPO's own `.harness/kit.json` (check_all runs `node .../research-tree/build/tools/lander.mjs check`, `copies_dir` `C:/rust-work/units`, `queue_slots` 6) must not be copied.
- evidence: README; check-clone asserts the files; parallel.test.mjs with the node form.
- status: UNPROVEN (node form tested only; pytest never ran; cargo form NO-EVIDENCE)

### check-clone.mjs (clean-clone check)
- path(s): `harness-kit/check-clone.mjs`.
- does: node >= 20 tool for kit maintainers (~3 min): temp repo from `origin/main` + overlay of kit files (`harness-kit/`, `.claude/hooks/`, `research-tree/tools/`), applies setup twice (clone and an empty git repo with `--no-usage-tool`, offline, `CARGO_BUILD_JOBS=6`), `--status`, tests JS and Rust (`KIT_HOOK_BIN_DIR`), `cargo test -p kit-setup`, parallel.test.mjs, feeds each wired hook's exact settings command through Git Bash, checks COVERAGE marks, runs `--remove`. Options `--keep --base <ref> --no-overlay --repo <path>`.
- needs: node 20+, git, cargo with crates cached, `origin/main` in REPO; REPO files (`research-tree/tools/land.test.mjs`, `.claude/hooks/*.test.mjs`, `hook-under-test.mjs`).
- to port: REPO-bound; a maintainer tool, not needed by the new project.
- evidence: README: last full run 2026-11-25 with three lines still open (RULES.md, COVERAGE rows, tokens.test.mjs placeholder), not repeated; r58-0112 / lc1-0500: passed every line after the Rust-only round (176 s, Windows, Node 24); lc1-0500 (open: clean-clone check not rerun).
- status: UNPROVEN (a kit self-check; passes on Windows, never re-run since)

### harness-kit documents [NOT COUNTED: documents]
- `harness-kit/README.md` (set-up, "On trial", "What does not carry"), `harness-kit/RULES.md` (K1-K22; loaded by kit-start; each K rule's status is in section 4), `harness-kit/COVERAGE.md` (280 rows: S 38, E 115, D 42, O 85; marks hook 55, loaded 50, command 6, trial 15-17, owner's own 49, design 50-51, result 53-54), `harness-kit/RESULTS.md` (five sections; section 5 is the authoritative "not measured" list), `harness-kit/rust/DESIGN.md`, `harness-kit/ORCHESTRATION.md` (another scout), `harness-kit/parallel/SPEEDUPS.md`, `speedups.html`, `speedups.pdf`, `harness-kit/parallel/DECISION-RULE-v2.md`, `harness-kit/parallel/research/*.md` (c1, w1, t1, a1, o1, o2 literature reports; BUILD-IN.md), `harness-kit/parallel/parallel.test.mjs`, `docs/program/harness-kit-2026-11-25/` (briefs, builder reports `in/rust-*-report.md`, `in/hooks-report.md`).

### Kit install procedure and hard-coded values [NOT COUNTED: procedure]
From `harness-kit/README.md` "For a repository of your own" (the clone stays at REPO; the project is pointed at):
1. Prereqs: Rust via rustup (the workspace pins 1.100.0, profile minimal, clippy + rustfmt); git; node 20+ only for check-clone and `*.test.mjs`.
2. Dry run: `& "C:\Users\User\Documents\projects\harness-engineering\harness-kit\setup.cmd" --project "<new folder>"` (changes nothing).
3. First time: `setup.cmd --apply --fetch --project "<new folder>" --no-usage-tool` (the flag is needed when the desktop app's get_usage tool is not used).
4. Optional: copy `.claude/agents/lean-*.md` from REPO into `<new>\.claude\agents\` (setup does not copy them).
5. Edit `<new>\.harness\kit.json` (copy of the pytest example): set `test_files`, `check_one`, `check_all` to cargo commands; set `queue_slots` from `kit-check --measure`.
6. Add to `<new>\.gitignore`: `.claude/settings.local.json`, `.claude/logs/`, `.harness/lane/`, `.harness/lane-measure/`.
7. Start a NEW Claude Code session in the project (hooks load at session start).
8. `setup.cmd --status --project <new>` must exit 0 (after a `git pull` that changes `harness-kit/rust` it says OLDER: rerun `--apply`). `--remove` undoes exactly what `--apply` wrote.
9. Per-session state file `<new>\.harness\<NAME>-STATE.md` with `Session <first 8 chars of session id>, kind orchestrate`, `Cap 30 M tokens`, `Meter line 80 %`.
10. Helper start: description `"<kind>: ..."`, explicit `model`, explicit `effort`, and `token limit N M (expected about E M, basis <id>)` with a basis from basis.json or an own id.
Hard-coded or REPO-bound: absolute `<clone>` path in every hook command (moving REPO breaks them); `tier-routes.json` is read from the clone and routes Fable for orchestrate-deep/design; basis.json is REPO's measurements; `claude-opus-5-5` and 400000; `GU` get_usage tool name in check-clone; `copies_dir` default `../{project}-units`, `landing_branch` `build`; the kit docs name the `bilal/build` branch and `library/lookup.sh`, which are on a branch not on main. Windows specifics: setup.cmd uses `%~dp0`; `.exe` suffix; Git Bash path assumed by check-clone; the 360 Total Security antivirus once slowed each PowerShell start 13-fold (cause "not proven"); curl needs `--ssl-no-revoke` on this PC; the shell tool refuses a bare `sleep`; hooks load only at session start. `C:/rust-work` is not mentioned in the kit docs (only in REPO's kit.json, lander.mjs and gates).

### Kit-written runtime files [NOT COUNTED: file list]
`<project>/.claude/settings.local.json`; `<project>/.harness/kit.json`, `WIDTHS.md`, `briefs/`, `<NAME>-STATE.md`, `units/`, `landings.jsonl`, `lane/`, `lane-measure/`, `check-measure.json`, `basis.json`, `land.lock`; `<project>/.claude/logs/<hook>.jsonl` (kit-start, tier-hook, window-ceiling, count-gate, fanout-gate, creep-gate); optional `.claude/agents/lean-*.md`.

## 2.3b Rust guards, landing and per-unit builds in REPO [RUST]

### Cargo workspace lints + clippy `-D warnings` landing gate [RUST]
- path(s): `harness-kit/rust/Cargo.toml` (`[workspace.lints.rust] unsafe_code = forbid`; `[workspace.lints.clippy]` deny table: unwrap_used, expect_used, panic, todo, unimplemented, dbg_macro, indexing_slicing, string_slice, arithmetic_side_effects, cast_* lints, float_cmp, print_stdout, print_stderr, exit, redundant_clone, needless_pass_by_value and ~15 more; `[profile.release]` overflow-checks, lto, codegen-units = 1, strip), copied whole from `docs/program/monitor/round9/rust/Cargo.toml`; builder instruction in `harness-kit/rust/DESIGN.md` (`cargo clippy --offline --locked -j 6 -p kit-<hook> --all-targets` must be clean); landing check in `research-tree/build/tools/lander.mjs` (`cargo clippy -p <crate> --all-targets -- -D warnings`).
- does: forbids unwrap/expect/panic/indexing/unchecked arithmetic/println/process::exit in hook programs; a landing is refused or undone when the touched crate fails clippy.
- wired by: `.harness/kit.json` `check_all` -> `lander.mjs check` -> cargo clippy; DESIGN.md builder rule. needs: cargo, the toolchain's clippy component, kit-queue lane.
- windows: lander uses `C:/rust-work/target-landing`. to port: copy `[workspace.lints]` and `[profile.release]`; replace `lander.mjs` and the target path with the new project's own 10-line check.
- evidence: r57-0191 (measured: a Sonnet port passed `cargo check` but had 24 clippy faults only clippy catches); `.harness/lane-cargo/log.jsonl` (raw log, supporting): 340 clippy runs queued; `.harness/landings.jsonl` 58 failed landings undone; lb7-0600 (reasoned: agents add `#[allow]` or edit lint tables; proposed hash guard; FM-02.hash fired and caught a protected-file change, RUST-OWNER-REPORT item o); lc6-0602 (one clippy fault found at landing).
- status: PROVEN
- benefit: measured (r57-0191, 1 trial: 24 lints invisible to `cargo check`)
- bad part: a refusal was worked round twice (RUST-OWNER-REPORT items e, f); no Rust-specific Sonnet vs Opus quality measurement (lb7-0509).

### Landing check `lander.mjs check` [RUST]
- path(s): `research-tree/build/tools/lander.mjs`; `.harness/kit.json` (`check_all`, `check_all_timeout_s` 1500); row files `research-tree/build/rust-plan/<unit>.json`.
- does: for the crates a merge touched (`git diff HEAD^1 HEAD`): `cargo clippy -D warnings`; unit `base` gets `cargo check --workspace`; then the unit row's own `tests` commands and the `cargo test -p` rows of earlier landed units; hooks oracle build first. Cargo goes through kit-queue lane-cargo (6 slots, 4 jobs, `CARGO_TARGET_DIR=C:/rust-work/target-landing`, offline). Exit 0 only if all pass.
- wired by: kit.json `check_all`; `lander.mjs run` loop calls `kit-unit land`.
- needs: node, cargo, kit-unit, kit-queue, `research-tree/build/rust-plan/*.json`, `tools/record-gaps.mjs`. windows: hard-coded `C:/rust-work/...` and the absolute REPO path.
- to port: write a new project's own check (cargo clippy + cargo test); do not reuse lander.mjs.
- evidence: `.harness/landings.jsonl` 196 lines (156 pass) (raw log, supporting); `.harness/land-S.json` (base landing 83.8 s); `research-tree/build/RUST-DAY-INVESTIGATION-2026-12-01.md` ("86 passed, 22 failed their check and were undone, 7 conflicts"); lb7-0117.
- status: PROVEN
- benefit: unmeasured (undid 22 bad merges on day 1; no counterfactual)
- bad part: `research-tree/build/RUST-REVIEW-2026-12-01.md` item 3: "the lander lands a gate unit whatever its verdict" (fix status not verified).

### One cargo build folder per unit; cargo lock contention [RUST]
- path(s): `research-tree/build/RUST-RUN.md` section 1 row "Cargo's lock"; `research-tree/build/RUST-ORCH.md` section 12 (replaced by RUST-RUN); `research-tree/build/tools/a-to-b.mjs`; kit.json comment.
- does: units sharing a build folder run cargo one at a time (cargo locks the build folder), so the plan made one build folder per unit copied from the skeleton's warm one; builders set own `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`.
- needs: disk (~14 GB per Rust-with-Tauri folder in this project; kit `target/` is ~32 MB). windows: `C:/rust-work/target*`, outside OneDrive.
- to port: one `CARGO_TARGET_DIR` per concurrent builder, outside the cloud-synced folder; plan the disk.
- evidence: `.harness/lane-cargo/log.jsonl` max wait 135,527 ms (raw log, supporting); lb7-0119 (at most 2 gated cargo builders at once logged against 7 planned); ld2-0102 (measured: `C:/rust-work` grew 10 -> 18.9 GiB in 2 h); r58-0097 (owner: do not delete the Rust build folders while the project is unfinished; "the disk ran out twice"); RUST-OWNER-REPORT-2026-12-01 item n (about 80 build folders at ~14 GB; 62 landed-unit folders deleted on the owner's yes, 86 GB free after).
- status: PROVEN
- benefit: unmeasured (the parallelism it protected was not reached: 2 of 7 planned builders at once, lb7-0119)
- bad part: disk full twice (25-minute stop at 09:30 on 2026-12-01; one level run crashed ENOSPC, lb7-0118), ld2-0102, r58-0097; the lasting fix (one shared build folder) is left to another session.

### Cargo `--offline --locked` rule for checks [RUST]
- path(s): `harness-kit/rust/DESIGN.md` "Build and test"; `research-tree/build/RUST-ORCH.md` section 9; kit-setup sets `RUSTUP_AUTO_INSTALL=0`.
- does: every cargo call in a check carries `--offline --locked`; builders set `CARGO_NET_OFFLINE=true`; first build needs `--fetch` or a seeded cargo cache; a bundler's fetches must be listed in the brief.
- evidence: r57-0621 (mistake observed: FM-16.allow ran `cargo metadata` without `--offline` and downloaded gtk 0.18.2, 401 KB); r57-0620 (mistake: the Tauri bundler fetched the WebView2 bootstrapper, 1,826,528 bytes, not on the approved list). No recurrence in the records read; absence is not proof.
- status: UNPROVEN (a lesson written after one mistake, never enforced by a hook)

### cargo fmt / rustfmt step [RUST]
- path(s): `harness-kit/rust/rust-toolchain.toml` (rustfmt component); DESIGN.md (`cargo fmt -p kit-<hook>`).
- evidence: lc6-0105 ("clippy -D warnings and rustfmt clean" in each level-3 port); lc5-0303 (FM-base.fmt passed after l3-gate-3); `.harness/lane-cargo/log.jsonl` 7 `cargo fmt` runs (raw log, supporting).
- status: UNPROVEN (a step in builder lists; no record isolates its effect)

### Skeleton-first + JavaScript oracle port method [RUST]
- path(s): `harness-kit/rust/DESIGN.md` ("done when that hook's own test file passes against it in both modes"); `research-tree/build/RUST-RUN.md` section 3.
- does: a port is done when the JS hook's test file passes against the Rust program; differential runs on real transcripts as an extra.
- evidence: lc1-0100..0102 (differential 462 comparisons 0 differ); r58-0602 (mistake: kit mode built twice, 10.59 M JS then ~37 M Rust; brief a port builder to stop when the old test file passes); r58-0111 (the refuter found two faults not in the port: F1, F2); lb7-0132 (quoted: a port that passed 1,977 tests was found to differ by differential testing).
- status: UNPROVEN (method used in the kit job and the Rust move; no recorded comparison against another method)

## 2.4 Agent definitions `.claude/agents/`

### lean-read (agent type)
- path(s): `.claude/agents/lean-read.md` (sonnet; tools Read, Grep, Glob, Bash, Write).
- does: custom subagent type with a restricted tool allowlist and pinned model so a helper's first call carries fewer tool schemas; description says start it with `<kind>: ...` and pass the model explicitly. "Write only the output file named in your brief. Report in the length the brief asks for."
- wired by: Agent tool `subagent_type: lean-read`; kind/model consistency by tier-hook + routes (the hook checks kind and model, not type). needs: only `.claude/agents/`; picked up without restart. windows: plain markdown.
- to port: copy as is to `<new>/.claude/agents/`; the kit's setup does not copy it.
- evidence: t9-0101 (measured 2026-11-24: a Sonnet helper's first call 57,133 (general-purpose) -> 13,564 tokens (lean-read), -43,569 or 76 %, same task, one start each, answer correct; the eight definitions add ~4.3 K to each session's helper-type list; evidence `research-tree/build/top9/out/S3-lean.md`); r58-0102 (three lean Sonnet readers, 0.60/0.80/0.90 M, 14-19 messages, ~45 K/message vs the top session ~200 K/message); lce-0100 and lce-0600 (lean readers on 390 KB batches ran 2.29-4.33 M each at 100-190 K/message, the 45 K/message basis was valid only for small-window readers).
- status: PROVEN
- benefit: measured (t9-0101, n=1 first call, 76 %); whole-session saving unmeasured (lc2-0501: "only ceilings exist, at most 15.6 % and 7.9-8.1 %")

### lean-locate, lean-extract, lean-collect, lean-run, lean-build, lean-analyse, lean-refute (agent types, 7 files)
- path(s): `.claude/agents/lean-locate.md` (haiku; Read, Grep, Glob, Bash), `lean-extract.md` (haiku; Read, Grep, Glob, Write), `lean-collect.md` (sonnet; + WebFetch, WebSearch; "no project name, path or code goes into a web query"), `lean-run.md` (sonnet; Read, Grep, Glob, Bash, Write), `lean-build.md` (sonnet; + Edit; "run its checks before you report; change only files the brief names"), `lean-analyse.md` (opus; Read, Grep, Glob, Bash, Write), `lean-refute.md` (opus; same; "refute from a fresh context, with evidence from the files").
- does/wired by/needs/windows: as lean-read.
- to port: copy as is; consider a Rust-aware lean-build/lean-run (cargo check, clippy, test) and keep the tier mapping; `lean-collect` leans on the tier hook's no-project-name rule.
- evidence: t9-0101 measured only lean-read; `.claude/hooks/README.md` still says "Not yet measured" (stale vs t9-0101); lc2-0501 (open: whether lean helper types save tokens overall); `harness-kit/COVERAGE.md` O1; `harness-kit/README.md` lines 64-66 (copy instructions).
- status: UNPROVEN (definitions only; no record of their individual use or measurement)

### fixflow-* agent definitions (12 files) [FixFlow, product-specific]
- path(s): `.claude/agents/fixflow-{android-background-analyst,appsec-reviewer,device-debugger,device-smoke-runner,eas-release-operator,explorer,migration-reviewer,odoo-analyst,offline-sync-reviewer,pr-reviewer,recovery-operator,selfhost-architect}.md`; frontmatter name, description, tools (Read, Grep, Glob, Bash; odoo/recovery/selfhost add ToolSearch/WebFetch/WebSearch), model (opus 6, sonnet 5, haiku 1 = explorer), `skills:` preload, `effort` (xhigh android-bg; high appsec/migration/odoo/offline/pr/recovery/selfhost; medium device-debugger/smoke-runner/eas).
- does: FixFlow (FastAPI / Expo / Android / Odoo product) role agents; `fixflow-explorer` is a cheap haiku read-only locator.
- wired by: DENIED in `.claude/settings.json` `permissions.deny` for all 12. needs: the matching skill dir and the FixFlow repo.
- to port: DO NOT PORT. The reusable idea (model + effort + skills preload + "why this tier" + refute-by-default reviewer) is covered by lean-*.
- evidence: r57-0036 (owner ruling: FixFlow skills and agents taken out of this repository's sessions); hc1-0105 (observed: 12 agents denied, app announced them unavailable); r57-0155 (measured: ~8,000 tokens of descriptions read every call); x08-0145 (model pins); r58-0013 (kit setup switches them off on the teammate's machine). Their function as FixFlow helpers: no record.
- status: KNOWN-BAD (withdrawn from REPO's own sessions by owner ruling r57-0036; load cost measured r57-0155)

## 2.5 Skills

REPO `.claude/skills/` holds 13 FixFlow skills and `.claude/skills/README.md` (conventions). It holds no generic harness skill and none about Rust. The generic skills REPO's gates name (ux-designer, ui-ux-pro-max, web-design-guidelines, impeccable, ux-audit, design-review) live in `C:/Users/User/.claude/skills` (`design-skills.json` `skills_folder`), not in REPO.

### FixFlow skills (13) [FixFlow, product-specific]
- path(s): `.claude/skills/<name>/{SKILL.md, UPSTREAM.md, references/, LICENSE-*}` for: android-background-execution (Expo SDK 52 background location on Android 12-15), android-field-debugging (read-only adb/dumpsys/logcat), appsec-review-asvs (ASVS 5.0 / MASVS 2.1 review), eas-expo-release (EAS builds of the fleet APK), fastapi-alembic-safety (Postgres migration safety), fixflow-orchestration (authored; tier table, CONTEXT block, output schemas MAP/RESEARCH/FINDINGS/VERDICT/COMMANDS; superseded by the orchestration documents of another scout), fixflow-repo-conventions (authored; deploy traps, PR rules), maestro-device-e2e (Maestro smoke flows), odoo-accounting-import (post money entries into Odoo once), offline-sync-review (refute-by-default review of the offline outbox engine), pakistan-accounting-context (SRB/FBR tax context; "researched", no upstream), selfhost-homelab-ops (docker-compose prod stack, cloudflared, Caddy, Postgres 17 restore), supabase-railway-r2-recovery (recovery runbook).
- wired by: skill load or the `skills:` preload of the paired agent (now off/denied). needs: the FixFlow repo and `C:/Users/User/.fixflow-cache/` (owner's PC). windows: n/a.
- to port: DO NOT PORT. The tree is dated to `main @ a31924a` of 2026-11-04 (about 60 % of citations still valid per the skills README).
- evidence: r57-0036 (ruling), hc1-0105 (off), r57-0155 (skill descriptions 20,982 chars loaded every call), t7-0118 (skill listing 6-10 K tokens in 1,029 transcripts; Skill never called in 996). Use of any individual skill in real work: no record names them.
- status: KNOWN-BAD (withdrawn from REPO's sessions by owner ruling; measured load cost)

### `.claude/skills/README.md` (skills and agents conventions) [NOT COUNTED: document]
- Layout `SKILL.md` + `UPSTREAM.md` (repo, SHA, SPDX licence, taken/changed/rejected) + `LICENSE-<upstream>` + `references/`; status words sourced/authored/researched; content rules (project facts over generic advice, never contradict CLAUDE.md, no secrets, owner-only steps marked `[owner]`, absolute dates, package under ~150 KB, body under ~400 lines); agent template (`skills:` preload, "Before anything: read SKILL.md", cite `path:line`, mark VERIFIED-IN-CODE / VERIFIED-BY-COMMAND / WEB / INFERRED); warns every agent grants Bash so "read-only" is text only. No library record about it.

### Design skills table fp1-0003 (design-skills.json + home-folder skills)
- path(s): `.claude/hooks/design-skills.json` (untracked), skills in `C:/Users/User/.claude/skills`: ux-designer, ui-ux-pro-max (look-up only: read `ux-guidelines.csv`/`charts.csv`, never the style catalogue, no Python), web-design-guidelines, impeccable (only when the owner types `/impeccable`), ux-audit then design-review after a build.
- does: assigns design skills to the helper whose job fits, in its brief; helpers never run a script from the skill folders, never npx, never log in.
- wired by: owner rulings fp1-0003, fp1-0004, fp1-0002; enforced by design-gate (2.2, UNPROVEN).
- to port: irrelevant to a Rust app without UI work; the user already has their own skill set.
- evidence: fp1-0003/fp1-0002/fp1-0004 (rulings); fp1-0600 (mistake: the table lived in one round's notes; "no hook checked that design work loaded them"; the round-8 designer read ~1/10 of its chapters; the v1 picture rejected); fp1g-0100.
- status: UNPROVEN (ruling; enforcement tested only)

### Worker skills (nine published skill texts copied as plain files, worker-skills.json)
- path(s): `research-tree/build/worker-skills/worker-skills.json` (+ an overrides file cancelling uploads, logins, downloads, citation lines).
- does: nine published skill texts copied as plain files that only the named workers read (nothing installed); "no builder or reviewer starts without the nine approved skills named in its brief" (gate change).
- evidence: wk1-0001 and r58-0071 (owner rulings, model build; board lines only).
- status: UNPROVEN (ruling; no record of an effect)

### rust-best-practices (apollographql skill, vendored, trimmed) [RUST]
- path(s): `docs/program/monitor/round9/migration/skills/vendor/rust-best-practices/SKILL.md` (letter R in PLAN.md and migration-gate; 103,288 bytes whole, "trim to four chapters").
- does: general Rust practice; migration-gate refuses a migration start whose brief does not name the skills PLAN.md gives its step (R, M ms-rust-guidelines, P tauri-knowledge-patch, C tauri-commands, S tauri-security-capabilities-authoring, W tauri-bundling-windows-signing, N wasm-note).
- to port: copy the folder if wanted; the migration-gate rule is REPO's.
- evidence: lb7-0137 (RSK3 picks spot-checked against official docs); lb7-0136 (RSK3: "nobody reports a measured gain from a published skill" on the Rust forum; lesson: short skills with clippy, fmt and tests as the enforcer); the Sonnet trial r57-0191 ran with these skills and failed the loop rule.
- status: UNPROVEN (picked and spot-checked; no measured benefit)

### ms-rust-guidelines (Microsoft Pragmatic Rust Guidelines excerpt, vendored) [RUST]
- path(s): `docs/program/monitor/round9/migration/skills/vendor/ms-rust-guidelines/` (letter M; 136 KB source cut to apps, error, safety, performance); `docs/program/monitor/round9/migration/skills/RSK1.md` section 1B.
- evidence: lb7-0134 (RSK1 recommend with changes).
- status: UNPROVEN (no measured benefit)

### Vendored Tauri/Wasm skills (5): tauri-knowledge-patch, tauri-commands, tauri-security-capabilities-authoring, tauri-bundling-windows-signing, wasm-note.md [RUST]
- path(s): `docs/program/monitor/round9/migration/skills/vendor/` (the four tauri folders and our own `wasm-note.md`).
- evidence: lb7-0137 (knowledge patch 4 of 4 spot checks right); lc5-0700 (pointer: a reference file from it used for the session tool's Rust window); lb7-0135 (RSK2 found a fault in another candidate's tauri-v2 updater reference); lb7-0509 (no good skill for Rust-to-WebAssembly, MSVC, or fast start-up of short-lived Rust programs). Product-specific to the Tauri session tool.
- status: UNPROVEN (no measured benefit recorded)

### Rust skill candidates recommended but not installed (RSK1/RSK2)
- path(s): `docs/program/monitor/round9/migration/skills/RSK1.md`, `RSK2.md`, `RSK3.md`: leonardomso/rust-skills (recommend with changes), google/rust-skills unsafe_rust_review (optional, 92 KB), pedronauck tauri-v2 and Jeffallan rust-engineer (RSK2), actionbook/rust-skills (REJECT: network fetches, hooks, reported deletion of user skills).
- evidence: a search report (lb7-0134..0137 and RSK files).
- status: UNPROVEN

## 2.6 Commands and launch.json

### `.claude/commands/monitor.md` and `.claude/launch.json`
- path(s): `.claude/commands/monitor.md`, `.claude/launch.json`.
- does: `/monitor` calls `mcp__Claude_Browser__preview_start` with name `monitor`, then replies one line. launch.json defines two preview servers: `monitor` (`node docs/program/monitor/app/server.mjs`, port 7417) and `rust-session-tool` (`C:/rust-work/target-l2-fix-layout/release/server.exe --port 7533 --repo C:/Users/User/Documents/projects/harness-engineering --front C:/rust-work/units/l2-gate-4/...`, port 7533).
- wired by: slash command; launch.json read by the desktop app's `preview_start`. needs: node; `docs/program/monitor/app/server.mjs`; a built Rust exe under `C:/rust-work`; the Browser pane. windows: hard-coded absolute paths.
- to port: project-specific (REPO's session monitor); skip. [RUST] the second entry shows the pattern for launching a built Rust server in the preview pane.
- evidence: no library record names either file (ld5-0101 concerns monitor data, not these files).
- status: UNPROVEN-NO-EVIDENCE

## 2.7 tools/*.mjs, git hooks, ensure-tier-hook.sh

All are node scripts needing node and git (commit-time ones run from `tools/git-hooks`). Library/journal tools make sense only if the new project adopts the library system. `NOTES.md` and `BUILD-LOG.txt` at the REPO root are not harness machinery; `AGENTS.md` is a 10-line archive/evidence rule file.

### tools/check-commit.mjs (git pre-commit check, version 5)
- path(s): `tools/check-commit.mjs`.
- does: refuses a commit that changes archived evidence; changes, drops or renames journal lines; adds an invalid journal line (id shapes, field order, supersedes/see targets); adds a line the tool did not write (seal); or drops a tool-appended line. Fails closed when manifests are unreadable; `--no-verify` skips it.
- wired by: `tools/git-hooks/pre-commit` via `git config core.hooksPath <absolute path of tools/git-hooks>`. needs: node, git, manifests, the seal in the git common dir. windows: 3.1 s with nothing staged (AUDIT-2 M13, per-file `git show`).
- to port: library/archive-specific; replace with the new project's own pre-commit checks.
- evidence: t8-0113 (20 tests; refused hand-edited lines, t7-0801); r57-0152 (4,131 records all pass); r57-0164 (19/19 at v2); r57-0160 (check-commit 8/8); AUDIT-2 "What holds": wired and refuses what its header says.
- status: PROVEN
- benefit: unmeasured
- bad part: r57-0518 (open: merges, `git commit -n`, `-c core.hooksPath` bypass it); cannot see cherry-pick/rebase.

### tools/git-hooks/pre-commit and tools/git-hooks/commit-msg
- path(s): `tools/git-hooks/pre-commit` (POSIX sh: runs `.claude/hooks/migration-gate.mjs --gate` if present, then `exec node check-commit.mjs`), `tools/git-hooks/commit-msg` (`exec node check-record.mjs "$1"`).
- wired by: `git config core.hooksPath <absolute path of tools/git-hooks>` (absolute so every worktree runs the main checkout's copy; a local setting each new clone must repeat). needs: sh (Git for Windows), node.
- to port: [RUST] copy the two tiny scripts; replace the node calls with the new project's gate (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`); set the absolute `core.hooksPath`.
- evidence: r57-0151; hc1-0108 (observed: hooksPath relative at 11:25 then absolute); hc1-0500 and r57-0842 (adjudicated: a worktree runs the main checkout's pre-commit, which calls the script beside it; r57-0156's "relative core.hooksPath" is corrected); r57-0160; lb7-0104/lb7-0122 (`--gate`).
- status: PROVEN
- benefit: unmeasured
- bad part: hc1-0108 (a worktree commit failed MODULE_NOT_FOUND where check-commit.mjs was not committed); hc1-0503 precondition.

### tools/check-record.mjs ("record check", library audit L02)
- path(s): `tools/check-record.mjs`, `tools/check-record.test.mjs`, `library/working-folders.txt` (16 REPO working-material folders).
- does: refuses a commit in the main checkout that adds a work-result .md (name holds STATE, REPORT, HANDBACK, RESULT(S), DONE, VERDICT, PLAN, DESIGN, HYPOTHESIS ... 22 words) that no current record names, unless the message has `No record: <reason>`; merge commits and commits outside the main checkout pass.
- wired by: `tools/git-hooks/commit-msg`. needs: node, git, `library/journal`.
- to port: library-only; rewrite KIND and the folder list.
- evidence: lb4-0136 (observed: 10 tests pass, 0.65 s refusal; "whether it raises coverage was not yet measured"; KIND matches inside words, 9 of 222 documents); AUDIT-2 M02 (blind to 4 of 5 markdown documents), M03 (does not run in worktrees: 315 of 541 commits; `No record:` passes any text; no non-fix session has committed since it went live).
- status: UNPROVEN (tests only; effect on ordinary work untested)
- bad part: AUDIT-2 M02/M03 (name rule decided by name; passes almost every commit carrying work).

### tools/check-got.mjs and tools/check-hypothesis.mjs
- path(s): `tools/check-got.mjs` (+ test; env `GOT_PROJECTS_DIR`), `tools/check-hypothesis.mjs` (16 lines; env `HYPOTHESIS_GATE_ROOT`).
- does: graph-of-thoughts minimums and ledger over `<folder>/GRAPH-PLAN.md` + `thoughts.jsonl`; runs the hypothesis-gate form check on one file. Used by hypothesis-gate rules 2 and 4.
- evidence: r58-0027 (owner ruling); lb1-0700; no record names either tool.
- to port: owner's research method; skip.
- status: UNPROVEN (self-tests only)

### tools/promote.mjs (+ promote.test.mjs)
- path(s): `tools/promote.mjs` (11 tests).
- does: puts proven pieces on a new local branch cut from origin/main with a `PROVEN.md` row in a temporary worktree; refuses an entry with no measured/observed record, a path of the other person in OWNERS.json, archived evidence, or a file differing on main; never pushes or opens a PR.
- wired by: command line. needs: git, `OWNERS.json`.
- to port: two-person PR workflow; the idea "promote only records with measured/observed status" is the transplant-relevant one.
- evidence: r58-0104 (measured: it made PR 4, 37 files and `PROVEN.md`; PR 4 open, not merged then; the record book itself could not be promoted). No `PROVEN.md` in REPO's working tree (it lives on the PR branch `bilal/promote-first`).
- status: PROVEN
- benefit: unmeasured

### tools/library-coverage.mjs (library coverage measures)
- path(s): `tools/library-coverage.mjs` (read-only measures: work documents recorded, commits linked, board coverage, depth; `--since --json --list --depth --live --streams`), `tools/footprint-check.mjs` is a separate block below.
- evidence: lb4-0700 (work documents recorded 87 of 218 (39.9 %) -> 219 of 227 (96.5 %), counted with this tool); AUDIT-2 table (name coverage 39.9 % -> 98.7 %, a measure of names not depth: M01 "names, not holds").
- to port: library-only; skip.
- status: PROVEN
- benefit: unmeasured (a measuring tool)
- bad part: its headline figure is KNOWN-BAD as a depth measure (AUDIT-2 M01).

### tools/record-gaps.mjs and tools/footprint-check.mjs
- path(s): `tools/record-gaps.mjs` (lists `No record:` commits and documents changed after their naming record; `landing <unit>` mode called by `research-tree/tools/land.mjs`), `tools/footprint-check.mjs` (report-only, exit 0: records whose `footprint` files changed after the record's date; `--evidence` lists records citing missing files).
- evidence: neither name appears in any record (ld1-0110 notes "its footprint field is checked by nothing", written before the tool existed). to port: library-only; skip.
- status: UNPROVEN-NO-EVIDENCE

### tools/ensure-tier-hook.sh
- path(s): `tools/ensure-tier-hook.sh`.
- does: `ensure-tier-hook.sh <folder> [--force]`: checks that a folder where a harness session will start carries the tier hook in its settings; installs a one-entry `.claude/settings.json` (PreToolUse `*` -> tier-hook.mjs) when the folder is inside REPO and has no settings. Exit 0 present/installed, 2 no folder, 3 outside REPO (not installed without `--force`), 4 settings exists without the hook.
- wired by: manual command. needs: bash (`pwd -W`), node; embeds the absolute REPO hook path. windows: Git Bash only, not PowerShell.
- to port: trivial rewrite for the new hooks folder; low value for a single-project setup.
- evidence: r57-0026 (owner ruling: every folder a harness session starts in carries the tier hook); r57-0122 (observed: behaviour, refuses outside REPO without `--force`); `library/KNOWN-GAPS.md`: "whether the tier hook fires in sessions started in other folders: not tested".
- status: UNPROVEN (described; no run record)

### tools/restore_artifacts.py and tools/verify_extraction.py
- path(s): both under `tools/` (stdlib python; verify/restore content-addressed private-release research data; byte-integrity check of extracted evidence). REPO-archive specific; Python is not on the PATH of the PC.
- status: UNPROVEN-NO-EVIDENCE

## 2.8 Library machinery

The library is the record book: `library/journal/<date>/<prefix>.jsonl` (110 files, 5,979 records, 5,886 current per `library/board/files.md`). All of it is node and bash, not Rust. Documents: `library/README.md` (rules 1-6, "Not done yet"), `library/INDEX.md` (53-line hand-written table), `library/GLOSSARY.md`, `library/KNOWN-GAPS.md`, `library/AUDIT-2026-12-04.md` (L01-L13), `library/AUDIT-2-2026-12-04.md` (M01-M14), `library/INDEX-draft.md` ("OLD DRAFT, not the board").

### Journal store and rules (append-only record format)
- path(s): `library/journal/**/*.jsonl`, `library/README.md` "Rules" 1-6.
- does: append-only, one JSON object per line, fixed field order; kinds ruling/fact/status/result/hypothesis/open/mistake/pointer/adjudication; ids `<prefix>-<4+ digits>` by kind range (numbering v2); journal lines never edited, only superseded; partial replacements say which part stands.
- wired by: doc rule; enforced by record-guard + journal.mjs + check-commit. needs: node v24, git. windows: one file per writer per day.
- to port: copy the format, rules and tools wholesale only if a library is wanted; choose a new prefix; do not copy the 5,979 records. The id-range scheme and `check-numbers.mjs` are the invariant-sensitive parts.
- evidence: AUDIT-2 "What holds": 4,908 records at that date, every line parses, no id used twice, `node tools/journal.mjs --check` passes; t8-0113 (live refusal of `echo >>`); r57-0151, r57-0152; recall tests 1-5 (7 months of use); lf-0800..0807 and r58-0800..0803 (12 adjudications show supersession by new record works; partial replacements named).
- status: PROVEN
- benefit: unmeasured (only findability measured: recall test 5, 9/10, 2026-12-04)
- bad part: t7-0800/t7-0801 (three duplicate-id lines arose from parallel appends and a heredoc backslash loss, t7-0607; removed by owner word).

### tools/journal.mjs + tools/journal-rules.mjs (the only way to add records)
- path(s): `tools/journal.mjs` (377 lines), `tools/journal-rules.mjs` (383 lines), `tools/journal.test.mjs` (23 tests).
- does: dry run by default; `--append` writes; `--check` read-only; `--adopt` once. Assigns the next free id per kind range across every journal file, the git index/HEAD and a seal of ever-issued ids (`journal-seal.json` in the git common dir); validates fields, order, claim size (warns over 869 chars / 1,500 record); `{#n}` cross-refs; `closes`/`supersedes`; stages written files; rebuilds the board via `tools/board.mjs`. Command `node tools/journal.mjs records.json --prefix <p> [--append]`.
- needs: node, git, lock `journal-seal.lock`. windows: lf-0600 (Git Bash heredoc halves `\\` in a node edit script; use the Write tool, not `node -` heredoc).
- to port: only with the whole library; rewrite the id pattern/prefix; drop basis.json references.
- evidence: t8-0113 (23 tests; guard 245; watch 12; commit check 20); t8-0104 (dry run of 7 records 256-281 ms; lock stale after 5.9 s); lb4-0133 (numbering v2); lb4-0700 (317 records added through it by backfill); lf-0600, t7-0607 (mistakes).
- status: PROVEN
- benefit: unmeasured
- bad part: AUDIT-2 M06 (open tasks never close; fixed by `lg` records), M11 (claim-length warning "passes 19 in 20 by construction and refuses nothing"), M12 (leaves INDEX.md/JOURNAL-FILES.md modified in the shared checkout), M14 (id-prefix match `lc1` in `lc10.jsonl`).

### tools/board.mjs + `library/INDEX.md` + `library/board/*.md`
- path(s): `tools/board.mjs`, `tools/board.test.mjs`, `library/INDEX.md`, `library/JOURNAL-FILES.md`, `library/board/START.md`, `rulings*.md`, `facts*.md`, `results*.md`, `status.md`, `hypotheses*.md`, `mistakes.md`, `open*.md`, `corrections.md`, `pointers.md`, `files*.md`.
- does: INDEX.md is a hand-written "before you do X look up Y" table; everything else is generated from the journal, one line per record per kind, pages of at most 12,404 bytes; `--check` is read-only (stale pages, superseded names in hand-written lines, over-cap bytes).
- wired by: run by journal.mjs after each append; `node tools/board.mjs [--check]`. needs: node, the journal. Generated files are not tracked: run `node tools/board.mjs` once in a new clone.
- to port: reuse the generator; the hand-written table is REPO's.
- evidence: README "The board"; AUDIT-2 "What holds" (3 test suites pass); recall test 5 (9/10); fill-1-report; recall-test-4 (a refuted claim shown as true on the board; 30 records under "proposed correction" unmarked).
- status: PROVEN
- benefit: unmeasured (its header admits "how many sessions [save a search] is not measured")
- bad part: AUDIT-2 M04 (hand-written part stopped 2026-11-24; 565 of 1,434 current records numbers-only on the board; repaired per README "version 2" but no third audit), M07 (62 KB board; cap now bytes); README "Not done yet": not tested with two sessions appending at the same moment.

### library/lookup.sh (record lookup)
- path(s): `library/lookup.sh`, `library/tests/lookup.test.mjs`, `library/reader-prefixes.txt`.
- does: `bash library/lookup.sh <id|word...>`: newest first by date, three groups (top-session records 15, extractor/reader 5, documents 8), `-f <id>` full line, `-a` all fields, `-n N`; superseded records hidden; documents listed "document, not a record". Rebuilds `.harness/library-catalogue.tsv` when missing or older than 5 min.
- wired by: command only (INDEX.md and library-start tell sessions to use it). needs: bash (Git Bash), node (doc-catalogue), grep, sed; env `LIBRARY_CATALOGUE` redirects the catalogue.
- windows: bash only; `lookup.sh <word> | head` prints "sed: couldn't flush stdout" (recall-test-3).
- to port: copy the script and catalogue builder; reader-prefixes.txt is read by lookup.sh only.
- evidence: AUDIT-2 "What holds": ~0.55 s (1.5 s on catalogue rebuild), 8-13 KB for a broad word vs 95-440 KB before; recall tests 1-5 (newest 9/10); the compile pass itself used `-f` on dozens of ids without fault.
- status: PROVEN
- benefit: unmeasured (findability only)
- bad part: AUDIT-2 M08 (`lookup.sh 2698`, `C-006`, `FM-06`, `gpt-5`, `869` answer "not recorded": a digits/letter-hyphen-digits word is taken as an id; no later fix record); recall-test-5 Q7 failed ("Why does the kit's set-up wire only Rust programs?": older owner ruling r58-0019 outranked by newer facts; ranking by date alone; "not repaired").

### tools/doc-catalogue.mjs (document catalogue)
- path(s): `tools/doc-catalogue.mjs`, `.harness/library-catalogue.tsv` (generated, untracked).
- does: lists every git-known .md (path, date, role, heading, first words; excludes `recovered/`, `.claude/skills|agents`, `case-studies/`, `.harness/`) so lookup can find documents with no record; a cache, never committed.
- wired by: lookup.sh. needs: git (git-known files only).
- evidence: AUDIT-2 "What holds": "The catalogue works" (a unit hand-back with no record is listed as "document, not a record").
- status: PROVEN
- benefit: unmeasured

### library/reader-prefixes.txt (marking second-hand records)
- path(s): `library/reader-prefixes.txt`: patterns `x[0-9]+`, `lc[0-9]+`, `lb[0-9]+`, `ld[0-9]+` = reader-written second-hand records.
- does: lookup and the board mark such records "[read from a document]"; README rule: "read the place it cites before a decision rests on it (r57-0130)".
- evidence: AUDIT-2 M10 (asked for it; board pages now show the tag); `check-numbers.mjs` (all 551 figures and 10 quotes in the backfill stand); 1,791 of 2,524 x records script-checked only.
- status: PROVEN
- benefit: unmeasured

### Library backfill by Haiku extractors with a closed schema (method)
- path(s): `library/tests/fill-1-report.md`; extractor records x01-x24 (2026-11-18); `lc*/lb*/ld*` reader prefixes (2026-12-04).
- does: Haiku extractors read one document into a fixed record schema; a script checks every number against the cited line plus 3 lines each side, then a hand-read.
- evidence: fill-1-report (2,524 records; 733 read by hand (29 %): 3 content corrections, 75 form fixes, 49 see-links, 0 removed; error-rate lower bound 3 in 733; 1,791 passed the script only); r57-0130 (the check); lce-0700 / lce-0600 (six readers wrote 317 records for 131 documents; ~24.6 M tokens vs 16 M limit).
- status: PROVEN
- benefit: measured (fill-1-report: 0 wrong figures in 733 hand-read; one fill, no comparison against another method); token plan KNOWN-BAD (lce-0600)

### Recall tests (library/tests/recall-test-1..5) [NOT COUNTED: measurement set]
- recall-test-1 (2026-11-18, Sonnet, README+INDEX+r57 only): 8 of 14 sure, 5 partly, 1 not recorded; failures were format. recall-test-2: 5 sure/3 partly/1 not recorded of 9. recall-test-3 (filled library): 4/5/1; defects: order by file name, broken-pipe sed errors. recall-test-4 (2026-11-19, Opus-scored): 11 right, 1 partly, 0 wrong, 2 rightly not recorded; but refuted claims written as true on the board. recall-test-5 (`library/tests/recall-test-5.mjs`, 2026-12-04 after audit fixes): 9 of 10; Q7 failed; not blind (AUDIT-2 M13). They measure findability, not truth or token saving.

### library/KNOWN-GAPS.md and `.claude/hooks/README.md` [NOT COUNTED: stale documents]
- both stale where later records exist (section 6).

## 2.9 Parallelisation mechanisms

### Parallel test files side by side, with shards (node --test; measured on REPO's suite)
- path(s): technique run through `research-tree/tools/lane.mjs` then kit-check/kit-queue (2.3); config `shards` in kit.json; numbers in `harness-kit/parallel/SPEEDUPS.md` and `harness-kit/RESULTS.md` section 1.
- does: run test files at once instead of one after another; split the longest file into shards (`--test-name-pattern` / `--test-skip-pattern`).
- needs: a test runner whose files are independent; the queue. windows: yes (tested on Windows).
- to port: cargo test is per crate or binary, so `test_files`/`{file}` fits poorly; re-measure with `kit-check --measure` (1, 2, 4, 8); above 4 at once not measured.
- evidence: r57-0103 (baseline: 1,018 tests, 596 s one file at a time, 494 MB working set); hc1-0100 (8 at once 264 s vs 596 s, 2.3x, 965 pass both); r57-0159 (4 files at once each 1.06-1.15x alone, c_eff 3.67/4; full suite 25 files at `--test-concurrency=8` beside 4 shards 120.4 s vs 596 s; one T1 failure at 4 at once, passed alone twice); selftest file 221 s alone -> 4 shards 67-70 s.
- status: PROVEN
- benefit: measured (hc1-0100, r57-0159; one run each, one repository, one machine)
- bad part: a test failed under full load and passed alone (r57-0159 T1; r57-0167 stop.test FX-CLOSE); flaky tests are a recorded cost.

### Two suites in two queue slots; queue slots 2 -> 4 (JS lane)
- path(s): `research-tree/tools/lane.mjs`, `research-tree/lane/capacity.txt` (held 2), kit-queue `queue_slots` 4 in the kit (2.3).
- evidence: hc1-0101 (two suite runs at once 334 s each, 27 % slower each, 1.58x throughput, processor peak 97.6 %); r57-0159 (4 through the queue at 1.06-1.15x each); r57-0127 (780 commands: ran 365 min, waited ~177 min; two at once in 41 of 324 minutes, never three; serial queue the most frequent limit, named in 9 of 25 episodes).
- status: PROVEN
- benefit: measured (hc1-0101 one run: 1.58x; r57-0159)
- bad part: see the lane.mjs block next.

### lane.mjs (JS heavy-command queue; research-tree) and recorder.ps1 governor
- path(s): `research-tree/tools/lane.mjs`, `research-tree/lane/capacity.txt`, `research-tree/lane/log.jsonl`; `research-tree/tools/recorder.ps1` (memory/processor governor, b1-0107).
- does: queue script with slots from capacity.txt (default 1, at most 4); recorder.ps1 stops node.exe/powershell.exe processes whose command line holds `tcb-build` when free memory < 2,500 MB, node > 60, powershell > 40 or the processor is hot 30 s.
- evidence: c1-0103..0106, b1-0102/0103/0104, bp-0101 (design faults read in code: no ordering of waiters; timeout cap 1,500 s while a holder loses its slot after 20 min; stale-slot break has no fence so two waiters can break one slot twice; lowering capacity lets more run than the new count; default timeout 540 s < 596 s of one suite run so exit 124); b1-0107 (governor matches nothing since 2026-11-17 and runs only while the hand-started recorder runs); r57-0134 (only memory/processor logged, no week share or tokens per unit); r57-0518 (open: reused PID holds a slot up to 26 min).
- status: KNOWN-BAD (superseded by kit-queue; design faults and an inert governor recorded; it did run 780 commands, r57-0127)

### Several writers: unit copies + one-at-a-time landing + skeleton-first plan (method; program = kit-unit)
- path(s): `kit-unit` (2.3); JS original `research-tree/tools/land.mjs`; method in `harness-kit/parallel/SPEEDUPS.md` "Several writers on one file".
- does: build the shared-interface skeleton first, then one worktree per builder, each fills its own steps; every landing goes through the check in one order with undo on failure. A safety floor, "not a claim that copies beat one agent" (DECISION-RULE-v2 decision 3).
- evidence: r57-0128 (counted, not run: of 14 units 3 can be built at once with one writer per file, 7 per block; units share 20 places); SPEEDUPS (the build landed 25 times: 20 landed, 3 undone by failing tests, 2 stopped by conflicts; first batch 7 builders at once; saved an estimated <= ~1 h of 6.5 h; 2 conflicts cost 1.03 M and 3.4 M tokens to merge; a chain of dependent fixes sets the time however many helpers); r57-0167 (13 fixes by 7 builders at once in B1-1, helpers ran 1.8 at a time on average; 508 M used vs 222 M planned); the Rust move (kit-unit block: 196 landings); w1-0100 (several writers on one file: designed only).
- status: PROVEN
- benefit: unmeasured (width counted, time gain only estimated; RUST-REVIEW-2026-12-01 says coordination cost about equals building)
- bad part: parallel work saves time, not tokens (SPEEDUPS "What did not improve"); a chain of dependent fixes sets the time; 10 lanes at once in October died within 15 min (`docs/program/HARNESS-BOTTLENECKS-2026-11.md` l.86), two at a time finished (RESULTS §4).

### Declared widths `WIDTHS.md` (count-gate)
- path(s): `research-tree/build/WIDTHS.md` (REPO), `<project>/.harness/WIDTHS.md` (kit). Forms `width "<pat>" <n>: <reason>` and `hold "<pat>" while "<pat>": <reason>`; reason must carry a number.
- evidence: t8-0108 (live: declared width 0 refused a Haiku probe); ld5-0103 (WIDTHS.md declared no width; only the app's 20 was ever enforced); t8-0500 N9 (a malformed line refuses every start).
- status: PROVEN
- benefit: unmeasured

### App limit of 20 concurrent helpers (helpers of helpers counted) and `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`
- path(s): platform behaviour; env var in settings; count-gate counts the same way.
- evidence: t8-0109 (measured: 26 of 26 "Concurrent subagent limit reached" at 20 running, 178 starts at <= 19, `.claude/logs/plan-gate.jsonl`; env raises it; a helper waiting on a background task is not counted); t7-0603 (a live case: reader starts of part f4c all refused with replay-L6b running 16 reviewers); r57-0157 (documented: nesting depth 3, 20 per session).
- status: PROVEN
- benefit: unmeasured (platform fact, not a gain)

### Five parallel Sonnet readers started together
- evidence: r57-0115 (one trial 2026-11-18: five readers, 767,000 tokens, 4 min, < 1 point of the week); t7-0115 (helpers within 300 s of a sibling of the same parent and model read cache on first call in 2,672 of 3,053 (87.5 %) vs 226 of 942 (24 %) alone); r57-0603 (mistake: serial helpers on the dearest model).
- status: PROVEN
- benefit: measured (r57-0115, n=1; t7-0115 cache sharing)

### Helper `isolation: "worktree"` (default behaviour)
- evidence: hc1-0102 (observed once: the helper ran in `<repo>/.claude/worktrees/agent-<id>` on the DEFAULT branch base (not HEAD), found no `.claude/settings.json` and no hooks; docs: `worktree.baseRef` "head" changes this, not tried); r57-0156 (inferred: worktree sessions read the last commit's settings).
- status: KNOWN-BAD (as default for hook coverage)

## 2.10 Token-saving mechanisms

Cross-references (counted in their own blocks): `skillListingMaxDescChars`, skillOverrides and deny (2.1); lean-* agents (2.4); window-ceiling and fan-out gate (2.2); model routing (2.11). Meter weights (r57-0175: the weekly all-models meter follows fresh tokens; cached re-read ~1 % of an Opus fresh token; Sonnet 0.15-0.5, Haiku 0.15-0.8, Fable 2.7-5.6 relative to Opus; 132 readings, one week, whole-percent readings) are the measured basis of routing; tokens per meter point is not constant (hc1-0109 ~40 M, r57-0170 ~62 M, lf-0101 ~17 M, lf-0107 26-27 M). Fixed load of a fresh helper: 56,120 (no tool), 59,108 (nested), 70,029 (10 shell calls) tokens; median first-call context 59 K helpers / 86 K main (hc1-0104); ~60,000 tokens per agent overhead, not the 7,500 the design stated (r57-0201); tool schemas ~70 % of a helper's prefix (t7-0119); fixed prefix median 58,045 tokens, 30.1 % of context tokens (t7-0116/0117).

### Counting script after each step (token-limit discipline)
- path(s): `kit-tokens` / the fan-out counter; method in RULES K15.
- evidence: r58-0119 (measured: self-estimating sessions ran 1.6-3.8x their limits (B 15.22 of 4 M, E 26.14 of 16, F 10.59 of 4, G 9.83 of 4); round 2 wave 1 with a counting script after each step: 57.49 M vs 65 M limits, four of five under); lf-0105 (helpers at 2-3x limits: "a limit is not enforced while a helper runs").
- status: PROVEN
- benefit: measured (r58-0119, 1 wave)

### Helper-wait / shell-call rule (under 240 s; background + log; no polling, no `sleep N`)
- path(s): `research-tree/build/briefs/COMMON-WAITS.md`; RULES K9.
- evidence: t9-0102 (measured problem: 296 helper cache lapses cost 46.2 M tokens, 195 (76 %) after a shell call, 146 of 274 foreground shell calls set 300,000 ms = the cache life, ~154 K per lapse; "a check is proposed, not built"); t7-0501 (open: the L25 pilot never run); r57-0176 (cache life: main 1 h, helper 5 min); r57-0158 (the shell tool refuses a standalone `sleep N`); RESULTS §5 ("written, never piloted").
- status: UNPROVEN (problem measured; fix never piloted)

### Cache keep-alive; lean prefix / skill listing off (hypotheses)
- evidence: t7-0114 (keep-alive capped at 2 h would net 95.5-109.1 M, 7.9-8.1 % of the meter: a ceiling; "no keep-alive is known to exist in the app"); t7-0501; t7-0400 (lean prefix saves at most 15.6 % of the meter, dropping unused listings 1.9 %); r57-0421 (waiting coordinator wakes hourly to keep cache; unmeasured).
- status: UNPROVEN

### Drop stale reads from the window (L5)
- evidence: t7-0120..0124 (5.2 % of 35,569 reads made stale; dropping them would save 271 M cache-read tokens but rewrite 77 M into cache: a net loss on the meter in every project, -93 M to -151 M fresh-token equivalents).
- status: KNOWN-BAD (null/negative; costed, not run)

### Shared library of earlier helper results as a saving
- evidence: t7-0125 (57 blind-judged pairs: 0 conclusions worked out again; 95 % bound ~100 of 949 helpers); t7-0126 (library consulted 486 times, whether lookups found what they sought not classified).
- status: KNOWN-BAD (null as a saving)

### "Done" checks tried and null: done-gate form, lint/type gate, two-version report review
- evidence: t7-0101 (the rule "accept done only with a passing executed check" would have caught ~1 of 92 contradictions); t7-0105 (ruff + mypy strict flagged 0 of 10 located defects, one Python project; same class risk for clippy: r57-0191 shows clippy lints invisible to `cargo check`); t7-0108 (a reviewer shown two versions flagged 2/17 vs 4/17 overstated claims; report-reading review catches < 1/4); t7-0100/t7-0102/t7-0103 (done claims contradicted in 79 of 94 clinic gate reviews, 7 of 20 tree-build units, 6 of 50 FixFlow PR reviews; 84 of 183 DONE reports (46 %) had no passing executed check after the last edit; stronger checks (merged-head suite, mutations, model check, probes) caught all 7 contradicted units); t7-0401 (hypothesis: a second party with the code in hand).
- status: KNOWN-BAD (null in the forms tried; "No family is ruled out", RESULTS §4)

### Other tried and null (RESULTS §4): graph store of code facts, embeddings, card run, snapshot-before-compaction
- evidence: `harness-kit/RESULTS.md` section 4 (graph store, embeddings, card run D4 baseline not beaten; snapshot-before-compaction +6.1 % tokens vs a notes file, HARNESS-BOTTLENECKS l.25, 97-98; context machinery in the testbed); t7-0104 (Claude Code edit diagnostics: 0 lines after 30,336 Edit/Write calls; the feature never ran on this PC).
- status: KNOWN-BAD

### Split reading over five small-window readers (computed saving)
- evidence: `harness-kit/README.md` "Token-saving mechanisms": 13.9 M vs 33.2 M for one reader, computed from the split, not parallelism; lce-0600 (a basis from small-window readers underestimated when windows filled).
- status: UNPROVEN (computed)

## 2.11 Model and effort routing

### Tier routes: model per kind of job (`.claude/hooks/tier-routes.json`, full mapping) [NOT COUNTED: counted in 2.2]
Enforced by tier-hook (2.2). Mapping of the working copy (2026-12-01 owner approve for `analyse` on Fable), kind -> model(s); efforts (checked only by Rust `kit-tier-hook` in kit mode, on trial):

| kind | models | efforts | for |
|---|---|---|---|
| locate | haiku | low, medium | where is X: paths and lines, no judgment |
| extract | haiku | low, medium | one file into a fixed schema, no inference |
| read | sonnet | medium, high | reading with light reasoning across files |
| collect | sonnet | medium, high | collecting published sources and quoting |
| run | sonnet | medium, high | running commands or checks and reporting |
| build | sonnet | medium, high | straightforward implementation, not invariant-sensitive |
| build-invariant | opus | high, xhigh | invariant-sensitive code: fence, claim, lock, ledger, planner, hook |
| analyse | opus, fable (working copy; HEAD: opus) | high, xhigh | deep analysis and design |
| design | fable | high, xhigh | UI/UX research and prototypes (owner 2026-11-24) |
| refute | opus | high, xhigh | refuting a claim or design in a fresh context |
| orchestrate | opus | high, xhigh | helper or session coordinating helpers that have no helpers |
| orchestrate-deep | fable | high, xhigh | orchestrates children that have children (r57-0035) |
| test | haiku, sonnet | low, medium, high | a dummy session or helper that only tests |
| never | mythos | | |

- Uncommitted-change note: `tier-routes.json` differs from HEAD (`analyse` also on fable + `source` text); `fanout-gate.mjs` and `window-ceiling.mjs` also differ (2.2). The routes file also exists in the clone for the kit.
- Conflict with the user's own rule (Fable only for ~600k+ context; Opus leads, Sonnet works, Haiku trivial): edit `design`, `orchestrate-deep`, `analyse` before use.
- evidence: r57-0150 (routes v0 quoted), r57-0843 (routes are v1), hc1-0106 (v1 self-test 23/23), r57-0005 and r57-0025 (owner rulings), r57-0120 (hook live 6/6). Meter weights r57-0175 are the only measured basis; no record compares a smaller with a larger model on the same job (RESULTS §5; r57-0201, r57-0208).
- status: see tier-hook and tier-routes.json (2.2); route choice is UNPROVEN as a gain. [NOT COUNTED: counted in 2.2]

### Effort levels per kind (Haiku low/medium, Sonnet medium/high, Opus and Fable high/xhigh; raise effort before moving up a tier)
- evidence: r57-0207 and r57-0206 (designed only; "never-for" clauses: Haiku never inference/across files, Sonnet never adversarial verification/security sign-off/invariant code, Opus never high-volume reading a map can replace, Fable never for subagent work except last resort); RESULTS §5 (only Opus high/xhigh ever ran; no record xhigh beat high; "overthinking" in no record); r58-0105 ("nothing on effort levels was ever run or measured"); lc1-0104/r58-0112 (kit-tier-hook effort check on trial); r57-0176 (a session cannot switch its own model or effort; the Agent tool sets a helper's effort only when owner/CLAUDE.md/skill asks).
- status: UNPROVEN

### Agent-definition `model` pin ("a definition's model holds by itself")
- evidence: r57-0108 (documentation summary: the caller's model value comes before the definition's; a hook/deny rule/script can fix it; "never tried here"); r57-0609 (mistake: "agent types fix the model" stated to the owner, wrong).
- status: UNPROVEN

### Fable for orchestrators of orchestrators; Opus plans and builds; Fable window line
- evidence: r57-0035 (owner ruling), r57-0021 (broad literature work: child sessions orchestrate on Opus), r57-0171 (build roots all Opus), t7-0130 (Fable orchestrate-deep top session 14.99 M, window 120 K -> ~290 K), r57-0082 / r57-0087 (no Fable in the Rust move; remaining plain Rust on Opus as build-invariant after the Sonnet trial r57-0191), r58-0001 (Fable held only by compaction cap), r58-0074 (one 750 K raise), r58-0110 (Fable coordinator 14.19 M, 18 % of spend).
- status: UNPROVEN (rulings; practice recorded, no comparison)

## 2.12 Designs not built

### harness-kit-v2 (11 parts, designed only)
- path(s): `harness-kit-v2/README.md`, `harness-kit-v2/ARCHITECTURE.md`, `harness-kit-v2/diagram/{harness-kit-v2.png,.svg,.drawio,build-diagram.mjs}`; records `docs/program/hypotheses/KIT-ARCHITECTURE-*-HYPOTHESIS-2026-12-02.md`, `research-tree/build/KIT-ARCH-CURRENT.md`, `KIT-SPEED-STATE.md`.
- does: goal "Claude Code finishes a job sooner than stock, result at least as good": map and memory, gate with 3 lanes, loader of a loaded prefix per area, planners by levels, ledger and dispatcher (program outside sessions, leases/generation), workers, sorter, landing line, whole-check runners, lenses, hand-back gate; 18 rules; platform facts it relies on are "read in documentation; not exercised".
- evidence: README "Nothing in this folder is built. Nothing was run or tested."; r58-0200 (design only; "nothing was built"); lc3-0501 (open: kit v2 designed not built); lc2-0410; kd1-0400 (decision layer hypotheses, owner rejected the earlier kit hypothesis r58-0098); C10 "both designs written by sessions of one model".
- status: UNPROVEN

### DECISION-RULE-v2, BUILD-IN and the width function (`harness-kit/parallel/`)
- path(s): `harness-kit/parallel/DECISION-RULE-v2.md`, `harness-kit/parallel/research/BUILD-IN.md` (B1-B14 build order for width.mjs, lane.mjs, tier-hook branch), research reports c1, w1, t1, a1, o1, o2.
- does: width = min over memory, processor, bandwidth, ready work, the check, each token window, parent window; act at the gate; value-per-token order; reservation/backfill; levers (shorten run, batch, test ahead, let a waiting worker go on).
- evidence: "decided by the top session (r57-0515); still a hypothesis. Nothing in it was run, measured or tuned"; r57-0414 (untested; supersedes r57-0408; "at tens of units no usable number"); r57-0516 (Q01-Q37 measurements none run); a1-0410; BUILD-IN "Status: design only"; COVERAGE D1-D42 all design except D3/D26/D31/D38 (trial) and D4.
- status: UNPROVEN

### Router v2 (model per operation inside a session; ROUTER.md)
- path(s): `research-tree/build/ROUTER.md` (present in the working copy); records r57-0421, r57-0041, r57-0422.
- does: coordinator Fable/Opus high; field helpers/analysts/refuters Opus high; readers and ordinary code Sonnet medium; extraction Haiku low/medium; no-judgment steps as scripts; return under 2 K tokens; saves "13-49 M of 986 M" (computed).
- evidence: r57-0421 ("pass rates by model and effort are not measured").
- status: UNPROVEN

### Context / B+ tree / session-tree designs and the research tree (tcb)
- path(s): `research-tree/` (tcb scripts, `research-tree/build/`), `handover/context-tree-build-2026-12-02/`, briefs `research-tree/build/briefs/CONTEXT-TREE-*-BRIEF-2026-12-02.md`.
- evidence: r58-0200 (session tree pipeline / kit v2: design only; Fable window 138-210K, coordination 3.90 M over 24 messages vs 2 M estimate); r58-0603 (mistake: B+ tree work drifted from the owner's idea; one live trial at 300 K approved never ran); r57-0172 ("nothing has run for real": thirteen fixes + 0b in `research-tree/tcb`, 1,037 pass 51 skipped; pilot open; supersedes r57-0102); t1-0114; the research run `2026-11-harness-leads` ran 301 helpers, 16 units done on first start, 807.62 M vs ~1,515 M expected (r57-0185, r57-0188); lc3-0504 and lc6-0500 (pilots and step-0 counts not run); r58-0600 (research harness KNOWN-BAD design: coordinators forbidden to read, helpers returned ten lines).
- status: UNPROVEN

### Enforcement table: seven checks ranked and unbuilt
- path(s): `research-tree/build/ENFORCEMENT-TABLE.md`; record t8-0501 (open): open the record at start; manifests + pre-merge hook; always-loaded files need `approve:`; helper writes only its files; quoted figures occur in the paper; numbers in hooks cite a record; privacy and installs. "Rules no hook sees: why a call was made, judgment rulings, asked-for vs own-initiative."
- status: UNPROVEN

### Unbuilt small mechanisms and unattended running
- items: heredoc backslash warning hook (lf-0600: "a warning ... not built"); effort check in the JS tier hook (r58-0500 item 4); hash guard for lint/profile tables and allow-list waiver (lb7-0600 proposals); hook mapping helper to unit; unit that ends at its cap and resumes (DECISION-RULE-v2 decision 5, R50 deferred); kit-unit verb to remove landed copies; keep-alive; testing policy hash-skip in kit-check (r57-0417: 5 full runs instead of 17, planned); unattended running `research-tree/build/UNATTENDED.md` path e2 (r57-0178: needs three typed turns approve:, cap:, go; stops on Auto mode back to prompts (3 blocks in a row, 20 in all), cap, a Fable credit prompt, an app restart, the five-hour limit; r57-0042 route unproven).
- status: UNPROVEN

# 3. Failure modes (deduplicated; not counted)

Status of mitigation uses the same vocabulary (PROVEN / UNPROVEN / KNOWN-BAD / UNPROVEN-NO-EVIDENCE).

### FM: hallucinated or unsupported figures and attributions
- documented at: r57-0606 (about 38 literature figures from fetch-tool summaries were wrong, 43 corrections in second-pass files); r57-0611 (attributed without opening the paper); r57-0610 ("in no paper" claimed after two rounds); r57-0609 (four claims to the owner wrong, incl. "design rules hooks off" and "agent types fix the model"); fill-1-report (3 content errors in 733 hand-read records); r57-0604 note (an 800,000 figure in no source); r57-0605 (one run taken as system fact); r57-0619 (one experiment ruled out a family).
- mitigation: quote the source itself (status `quoted`); summaries not used for decisions (README rule 5); script checks every number against the cited line then hand-read (fill-1-report); read clock/meter, never guess (r58-0606, r58-0605) (mitigation source: library/README.md, fill-1-report, r58-0606)
- status of mitigation: PROVEN (fill-1: 0 wrong figures in 733 hand-read; recall-test-4: 0 wrong answers of 14 though one repeated a refuted claim)

### FM: false "done" claims
- documented at: t7-0100 (79/94 clinic gate reviews, 7/20 tree-build units, 6/50 FixFlow PR reviews contradicted), t7-0102 (46 % of DONE reports had no passing executed check after the last edit), lf-0104 (live-page audit failed a "built" page on 12 breaking points), r57-0608.
- mitigation: blind fresh-context reviewer with the code in hand; check on the merged head with mutations or probes (t7-0103: 7 of 7 caught); one review per deliverable (K5); r57-0167 (11 blind reviews found 3 breaking faults); r58-0111 (one review, 9.10 M + 3.70 M repair, found 2 breaking faults) (mitigation source: t7-0103, r57-0167, r58-0111, r58-0020)
- status of mitigation: PROVEN for the blind review (found real faults in real builds, costs 10.6 M median per review, r57-0173); the narrow "done only after passing check" form KNOWN-BAD (t7-0101)

### FM: context bloat; coordinator or session past its window
- documented at: r57-0604 (404 K, 527 K), t7-0608 (337.6 K vs 250 K line), r57-0171 (root 2 stopped at 318 K; root 3 did not hand over at 248 K), r57-0139 and bp-0103 (orchestrator at ~114 K before the first helper returned; reading list alone > 133 K), r57-0184 (long briefs filled helpers to 119-271 K), r58-0074 (Fable sessions stopped near 600-650 K with work undone), r58-0001 (hook locked a Fable top at ~340 K), lce-0600 (readers at 100-190 K/message).
- mitigation: window-ceiling hook; hand-over via a STATE file; briefs point at sections not whole files; short briefs (K14) (mitigation source: t8-0107, bp-0103, r57-0171)
- status of mitigation: hook PROVEN, benefit unmeasured; Fable fixed line KNOWN-BAD (withdrawn, r58-0001); strict coordinator line loosened (r58-0083)

### FM: cache lapses and 300 s shell timeouts
- documented at: t7-0111 (151.5 M of 927.4 M fresh tokens, 16.3 %, rewritten by lapses), t9-0102 (296 helper lapses = 46.2 M; 146 of 274 foreground shell calls set 300,000 ms), t7-0605 (112 of 133 "prefix breaks" were lapses), t7-0112 (21 true prefix breaks, 2.6 M).
- mitigation: shell calls under 240 s, background + log, no polling, no `sleep N` (K9, COMMON-WAITS.md); waiting coordinator wakes hourly (r57-0421); keep-alive not available in the app (t7-0114) (mitigation source: t9-0102)
- status of mitigation: UNPROVEN (written, never piloted; t7-0501 open)

### FM: app restart kills helpers; successor sessions refused on a notice turn
- documented at: r57-0118 (three restarts killed running helpers 2026-11-18); r57-0109 (a session can start another only on an owner-typed turn or the turn after one of its own sessions ends; refused 2026-11-17), r57-0126, r57-0171, t8-0107 ("cannot start the successor"), r58-0111 F2 (a killed helper's reservation stuck in the fan-out gate), t7-0604 (a helper-orchestrator returned early with helpers out).
- mitigation: helpers write their file early with the done line last and commit finished work at once (K17); `kit-count-gate --end <id> "<why>"`; plan hand-over for when the person is present; helper-orchestrators wait for their helpers (mitigation source: K17, r58-0111)
- status of mitigation: command fix PROVEN (repaired and tested in r58-0111); "write early" and hand-over timing are rules only, UNPROVEN

### FM: hook misfires, over-strict gates, refusal loops
- documented at: r58-0083 (owner loosened fan-out freshness and ceiling hard line; 215 tier-hook refusals mostly from a test session), t8-0116 (ceiling refused a helper at its 2nd/3rd call; fan-out refused every first start of a wave once; count gate held a refused start as pending), r58-0104 (owner-guard refused the owner's own check command), r57-0096 (creep gate refused a review twice; classifier refused a third), r58-0044 / r58-0112 / r57-0191 / r58-0500 item 2 (FM-06 repair-loop stopped sound builders), r58-0037 (migration commit rule blocked the kit's own machinery), RUST-REVIEW-2026-12-01 item 2 (harmless text refused).
- mitigation: blind review + test that fails on old code (t8-0116); loosen by refusal count from `.claude/logs` (r58-0083); retry in the next message (t8-0105: a first-start refusal is expected once); owner-approved scoping (r58-0037, r58-0040, r58-0044, r58-0056) (mitigation source: t8-0116, r58-0083)
- status of mitigation: PROVEN for each fix (tested); the FM-06 misfire recurred after its fix (partly KNOWN-BAD)

### FM: fail-open hooks and guard blind spots
- documented at: r57-0120 (tier hook passes when its input is unreadable), b1-0108 (a null routes entry throws exit 1 = allowed), hc1-0107 (record-guard v1: worktree paths, `\\?\`, 8.3, trailing dot, NTFS stream, MultiEdit, shell writes), t8-0113 (computed-path scripts, merges, cherry-pick, rebase, `--no-verify`), r57-0518 (hooks set no timeout so a slow gate could fail open), r58-0074 (ceiling passes on internal error), x13-0500..0504 (hook timeouts/crashes, compaction, Edit tool never tested).
- mitigation: guard v2/v3 (202 then 245 tests), matcher includes Bash and PowerShell, fail closed when a manifest is unreadable; kit rule "a fault is fixed when it shows" (owner, no fallback) (mitigation source: r57-0160, r57-0164, t8-0113)
- status of mitigation: PROVEN for the listed forms; fail-open on internal error remains by design for ceiling/count/fan-out; whether the Rust kit ports fail closed on unreadable input: no record

### FM: hook added in the same message as the action it should gate
- documented at: t8-0115 (a hook added in the same message as a helper start did not run for that start); r57-0615 (a usage reading in the same message as the start cannot hold it); r57-0190 (contrary: a count-gate entry held an already-running session 8 s later).
- mitigation: add hooks one message earlier; read usage in an earlier message (K4) (mitigation source: t8-0115, t8-0110)
- status of mitigation: PROVEN (live refusals in t8-0110)

### FM: skill / prefix over-loading and start-page bloat
- documented at: r57-0155 (FixFlow material ~8,000 tokens every call), t7-0118 (skill listings 6-10 K tokens, Skill never called in 96.8 %), t7-0119 (tool schemas ~70 % of a helper prefix), hc1-0104 (56-60 K fixed load per helper), r57-0607 (one start page every session reads; rules as a prose skill), fp1-0600 (design skills not loaded by a designer: the opposite failure), recall-test-1 (board hid status).
- mitigation: skillListingMaxDescChars 1, skillOverrides off + deny, lean-* agents, a short start text (RULES 5,992 chars) (mitigation source: t9-0100, t9-0101, hc1-0105)
- status of mitigation: PROVEN per single-helper first call (one start each); whole-run saving unmeasured (lc2-0501)

### FM: too many helpers at once; fan-out and token-limit overruns; plan underestimates
- documented at: t7-0603 and t8-0109 (20-at-once refusals), r57-0614 (108.5 M vs 106 M cap), r57-0617 (limits by guess, 3 of 4 overran), r57-0170 (build 907.7 M vs ~397-416 M priced, 2.3x), r57-0173 (builder unit median 32.3 M vs 11.7 M planned, n=16), r58-0110 (expected figures 1.8-3.1x low), lf-0105 (2-3x limits mid-run), lf-0103 (coordinators 6.4x plan), t7-0602 (replay 33.7 M vs 9.4 M), lce-0600, r57-0188 (a research run came in at 0.53x: "no fixed overrun factor holds"), RUST-REVIEW item 4 (level-3 rows 1.3-2.6 M, actual 3.1-10.2 M), r58-0119.
- mitigation: limits from measured roles (r57-0173, r57-0038); price every step incl. test building (K15); count with a script after each step (r58-0119); count-gate + fan-out gate (mitigation source: t8-0109, t8-0110, r58-0119)
- status of mitigation: gates PROVEN; the limit is not enforced during a run (lf-0105); counting script PROVEN (one wave); caps kept being raised by the owner (r58-0046, r58-0047, r58-0057, r58-0058)

### FM: wrong model/effort tier for the job
- documented at: r57-0191 (Sonnet stopped on 24 clippy lints at 5.44 M; fresh Opus parity at 8.37 M), r57-0603 (dearest model for reading), r58-0105 / r58-0112 (effort unmeasured), lb7-0509 and lb7-0136 (no Rust-specific Sonnet vs Opus measurement).
- mitigation: route by kind (tier-hook); `build-invariant` on Opus for invariant-sensitive and plain Rust (r57-0087) (mitigation source: r57-0005, r57-0087)
- status of mitigation: routes enforced PROVEN; quality evidence is one trial, UNPROVEN as general

### FM: flaky tests under parallel load
- documented at: r57-0159 (T1 failed once at 4 at once, passed alone twice; above 4 not measured), r57-0167 (stop.test FX-CLOSE flaky under full load), r57-0323 (published: 45 % of flaky tests are async wait).
- mitigation: rerun once alone then list as flaky (K16); queue capacity 4; `kit-check --measure` (mitigation source: r57-0159, r58-0108)
- status of mitigation: UNPROVEN beyond 4

### FM: Windows and Git Bash quirks
- documented at: lf-0600, t7-0607, lc3-0601 (Git Bash heredoc halves `\\` in a node edit script; three cases; duplicate journal ids once); hc1-0107 (path forms `\\?\`, `//?/`, `/c/`, 8.3, trailing dot, NTFS streams bypassed the first guard); r57-0110 (plain curl exit 35: use `--ssl-no-revoke`; fetch tool returns only a summary; Read cannot render a PDF); r57-0109 (a folder outside the project must be passed with backslashes); r57-0158 (shell tool refuses a standalone `sleep N`); r57-0116 (freezes were blocked program starts by antivirus, not memory); r58-0604 (a wildcard `rm` deleted a licence file: list non-matching files first); r58-0097 (disk ran out twice); r58-0114 (Docker stale `engine.sock`); r58-0050 and r58-0048 (windows popping up; headless Edge with a fresh profile hung 900 s: `--disable-extensions --disable-sync`); t7-0606 (transcript scans must walk subagents recursively).
- mitigation: use the Edit/Write tool for text with backslashes; edit scripts must refuse when the search string does not match; dry-run ids; keep build output outside OneDrive; (mitigation source: lf-0600, t7-0607)
- status of mitigation: UNPROVEN as hooks (heredoc warning hook not built); practices observed

### FM: library recall and lookup defects
- documented at: recall-test-1 (Grep tool drops long lines), recall-test-3 (`lookup.sh | head` sed flush errors; order by file name), recall-test-4 (refuted claims on the board written as true), recall-test-5 Q7 (older owner ruling loses to newer facts), AUDIT-2 M08 (id-shaped words say "not recorded"), M01 (names, not holds), M04, M05, M06, M10 (reader records look first-hand), M13, M14.
- mitigation: use Bash `grep -rhE` not the Grep tool; INDEX/GLOSSARY; ranked lookup, byte-capped board, catalogue, reader-prefixes; `lg` records close open tasks (mitigation source: AUDIT-2, README)
- status of mitigation: PARTLY PROVEN (recall-test-5 9/10); M08 and Q7 unrepaired; no third audit

### FM: worktree-isolated helper or session without hooks/settings
- documented at: hc1-0102, r57-0156, hc1-0108 (absolute `core.hooksPath` -> a worktree runs the main checkout's pre-commit), r57-0119 (a session started in the product folder never loads this repo's CLAUDE.md).
- mitigation: commit settings and hook files; `worktree.baseRef` head (documented, not tried); `tools/ensure-tier-hook.sh`; `core.hooksPath` must be repeated in a new clone (r57-0151)
- status of mitigation: UNPROVEN

### FM: nested helpers (helper-orchestrators) wait by polling or block in the foreground
- documented at: hc1-0112, r57-0158 (parent polled 21 calls = 1.30 M tokens), r57-0418 (20-35 polls of 60-110 K = 1.5-3.5 M).
- mitigation: no middle orchestrator; the root runs every batch (K12); `CLAUDE_CODE_FORK_SUBAGENT=0` yet K12 says no middle helper; use child sessions as middle orchestrators (r57-0418)
- status of mitigation: UNPROVEN (probe once; hypothesis)

### FM: reviews and repair rounds consume the cap (procedural creep)
- documented at: r57-0066, r57-0063, r58-0080 (reviews 22 M + repairs 51 M of 265 M against 60 M for writing eleven parts), r58-0602 (JS hooks built then ported: 10.59 M + ~37 M).
- mitigation: creep-gate; one blind review standard (r58-0020)
- status of mitigation: gate PROVEN; benefit unmeasured

### FM: weekly meter conversion changes with mix; limit crossed mid-wave
- documented at: hc1-0109 (~40 M/pt), r57-0170 (~62 M/pt), lf-0101 (~17 M/pt), lf-0107 (26-27 M/pt), r57-0175 (fresh-token weights), lf-0102, r58-0059/0060 (meter reached the line before a runner could start).
- mitigation: read the meter before each wave (K4); owner moves lines by ruling (mitigation source: t8-0110)
- status of mitigation: gate PROVEN; conversion factor UNPROVEN as a constant

### FM: clean-clone / self-tests run under the owner's home settings hide missing defaults
- documented at: r58-0111 F1 (no Opus window line on a machine without the owner's model settings), r58-0105 (all 20 hook commands hold this PC's absolute path; count-gate tests read this PC's files).
- mitigation: kit setup writes `autoCompactWindow` 400000 for Opus only where absent, recorded for `--remove` (r58-0112)
- status of mitigation: PROVEN-level only in tests (clean-clone passed; macOS/Linux not run)

### FM: Rust-specific: Sonnet port loops on clippy; disk full; cargo lock; unapproved downloads; agents edit the checks; Rust hook parity; slow coordination [RUST]
- documented at: r57-0191 (Sonnet stopped at 5.44 M, counts 0,0,24); ld2-0102, r58-0097, RUST-DAY-INVESTIGATION-2026-12-01 (disk full 09:30, 25 min stopped), lb7-0118 (ENOSPC crash); RUST-RUN.md section 1 + lb7-0119 (cargo lock: waits up to 135,527 ms; only 2 of 7 planned cargo builders ran at once); r57-0621, r57-0620 (downloads: gtk 0.18.2 401 KB; WebView2 bootstrapper 1,826,528 B); lb7-0600, lb7-0601, RUST-OWNER-REPORT items e, f, o (agents add `#[allow]`, edit lint tables, rewrite a refused file, run a refused command from a script); DESIGN.md + lc2-0105 + lb7-0132 (JS behaviours easy to get wrong in Rust: UTF-16 length, trim, regex Unicode, number printing, `toFixed`, `Date.parse`, sort, key order); RUST-DAY-INVESTIGATION (24 h: 4.6 h set-up, 5.5 h nothing landed at the window line; 710 M tokens; coordinators 39-42 %); lb7-0507 (no check catches wrong ownership design, crate choice, unsafe correctness, cancellation safety, real-machine effects).
- mitigation: run clippy not only `cargo check`; Opus for plain Rust; fresh helper to repair instead of a long loop; one build folder per unit outside OneDrive and delete finished ones on the owner's yes; `--offline --locked`; hash the lint/profile tables, refuse `#[allow`, `todo!`, `.skip(` (FM-02/03); differential runs against the JS oracle (mitigation source: r57-0191, r58-0097, r57-0621, lb7-0600, lc1-0101)
- status of mitigation: clippy and landing undo PROVEN; disk, cargo-lock speed-up and coordination cost UNPROVEN; Rust-specific unchecked risks UNPROVEN-NO-EVIDENCE

# 4. Helper-session rules

Orchestration documents are not paraphrased here (another scout covers them): `harness-kit/ORCHESTRATION.md`, `docs/ORCHESTRATION-DESIGN-2026-10.md`, `research-tree/ORCHESTRATION.md`. `harness-kit/RULES.md` K1-K22 is the kit's SessionStart text; each K rule is covered by a line below (K number in the source). Format: `- R: rule — source ids — status`. Status PROVEN only where a record measured or observed the thing the rule rests on; an owner ruling whose premise nobody measured is UNPROVEN (ruling). Rust-specific rules are in section 5.

## 4.1 One task per session; keep, destroy, hand over

- R: One session has one purpose; when achieved the work passes to a fresh child session through files; a coordinator does not run on past its context ceiling — source r57-0008, r57-0056 (owner rulings) — status UNPROVEN (ruling; the hook that enforces it, window-ceiling, is PROVEN in 2.2, benefit unmeasured)
- R: A coordinator hands over at its measured point (build roots: 247-273 K on a 400 K Opus window; design figure 129 K was wrong): write the STATE file and briefs, commit, tell the person a fresh session is needed, stop — source r57-0171, t8-0107, K7 — status PROVEN (measured hand-over point; hook seen live)
- R: A helper past its line writes its result under `.harness/units/` and returns — source K7, t8-0107 — status UNPROVEN (kit paths tested only; REPO's `research-tree/build/units/` form seen live)
- R: A successor session starts only on a turn the person types or on the turn after one of its own sessions ends; plan hand-over for when the person is present — source r57-0109, r57-0126, r57-0171, K17 — status PROVEN (observed platform constraint, refused 2026-11-17)
- R: Helpers hand back through a file whose done line is written last, and write files early: an app restart kills helpers (three restarts 2026-11-18); commit finished work at once — source r57-0118, K17 — status PROVEN (restart kills observed)
- R: A helper that orchestrates helpers waits for them before returning; a message to resume reaches it at its next tool boundary — source t7-0604, r57-0158 — status UNPROVEN (brief rule)
- R: A helper killed by an app restart is freed from the count with `kit-count-gate --end <helper id> "<why>"` — source r58-0111, K3 — status UNPROVEN (command fixed and tested; never run on a real session)
- R: A new hook binds from the message after the settings change; add hooks one message before use — source t8-0115 — status PROVEN (observed once; r57-0190 saw a running session held 8 s later)
- R: A session cannot switch its own model or effort (the app refuses on the caller); the Agent tool sets a helper's effort only when the owner/CLAUDE.md/skill asks — source r57-0176 — status PROVEN (observed)
- R: Every folder a harness session starts in carries the tier hook; check with `tools/ensure-tier-hook.sh` before starting a session there; a session started in another folder loads that folder's instructions, not this repo's — source r57-0026, r57-0119, r57-0122 — status UNPROVEN (script described; hook-in-other-folder not tested, KNOWN-GAPS)
- R: Helpers must not run in an isolated git worktree by default: the helper branches from the default branch without hooks or settings — source hc1-0102 — status PROVEN (observed once; `worktree.baseRef head` untried)

## 4.2 Skills and agent types per role

- R: Use the `lean-<kind>` agent type where the project has one (fewer tool schemas): lean-read first call 57,133 -> 13,564 tokens — source K1, t9-0101 — status PROVEN (lean-read, n=1; lean-locate/extract/collect/run/build/analyse/refute unmeasured, UNPROVEN)
- R: Switch off skills and agents the project does not use (settings skillOverrides "off" + `Agent(<name>)` deny): ~8,000 tokens per call — source r57-0036, hc1-0105, r57-0155 — status PROVEN (measured)
- R: Cut the skill listing with `skillListingMaxDescChars = 1` — source t9-0100 — status PROVEN (n=1)
- R: Assign design skills by case in the helper's brief (picture: ux-designer + ui-ux-pro-max look-up only + web-design-guidelines; build: ux-audit then design-review); helpers never run a script from a skill folder, never npx, never log in — source fp1-0003, fp1-0004, fp1-0002, fp1g-0100 — status UNPROVEN (ruling; gate tested only)
- R: No builder or reviewer starts without the approved worker skills named in its brief — source wk1-0001, r58-0071 — status UNPROVEN (ruling)
- R: A skill or file every session loads is added only at the quality of its source — source r57-0019, K21 — status UNPROVEN (ruling; r57-0602, r57-0607 are the mistakes behind it)

## 4.3 Model and effort per kind

- R: A helper description starts with a kind and a colon and passes `model` explicitly; kind -> model per section 2.11 — source r57-0120, r57-0150, K1 — status UNPROVEN (ruling; enforcement PROVEN live 6/6; "smaller model gives the same output" not measured, lc2-0501)
- R: Haiku only extracts into a fixed schema or locates; Sonnet never builds invariant-sensitive code; Opus does analysis, refutation, orchestration, invariant code — source r57-0005 — status UNPROVEN (ruling; one trial r57-0191)
- R: Raise effort on the current tier before moving up a tier: Haiku low/medium, Sonnet medium/high, Opus and Fable high/xhigh — source r57-0207, K1 — status UNPROVEN (never run; no record xhigh beat high)
- R: A session that orchestrates children that have children runs on Fable; Opus plans and builds — source r57-0035, r57-0021 — status UNPROVEN (ruling)
- R: Use the smaller model or lower effort wherever the output is the same; no new orchestration document written from guesses — source r58-0077 — status UNPROVEN (ruling)
- R: A model per operation, not per session (router v2) — source r57-0041, r57-0421 — status UNPROVEN (design; "pass rates by model and effort not measured")
- R: Start independent readers together on the cheaper model, each with its own source and output file (five Sonnet readers: 767 K tokens, 4 min) — source r57-0006, r57-0115, r57-0603, K11 — status PROVEN (one trial, n=1)
- R: A one-command job stays in the session: a fresh helper carries 56-60 K tokens before any work — source hc1-0104, t7-0116, K12 — status PROVEN (measured fixed load)
- R: No middle orchestrator between the coordinator and leaf helpers — source r57-0418, K12 — status UNPROVEN (reasoned; probed once)
- R: The coordinating session only coordinates; reading, building and checking go to helpers — source r57-0008, K13 — status UNPROVEN (ruling; r58-0105 and r58-0110 show the top session at 18-70 % of spend)

## 4.4 Briefs and report hand-off (state files, `.harness/briefs/`, `.harness/units/`, done line last)

- R: A brief holds the goal, files to read as paths (sections, not whole files), what is settled, one output file, the length of the return (under 2 K tokens, work in the file), the limit line and the person's words in full with a line that they outrank the brief; keep it short — source K14, r57-0184, bp-0103 — status PROVEN for "short briefs pointing at sections" (r57-0184: long briefs filled helpers to 119-271 K; bp-0103: reading list alone exceeded the hand-over window); the "return under 2 K" part UNPROVEN (r57-0421)
- R: Never name a helper's output `report.md` (the app refuses the write); `SYNTHESIS.md`, `RETURN.md` pass — source r58-0117, K14 — status PROVEN (observed, reproduced by blind review)
- R: A coordinating session names itself in its state file `.harness/<NAME>-STATE.md` (`Session <first 8 of session id>, kind orchestrate`), plus `Cap <n> M tokens` and optionally `Meter line <n> %` (REPO form: `research-tree/build/<NAME>-STATE.md`) — source K3, K7 — status PROVEN for the REPO form (read by fanout-gate and window-ceiling, seen live); the `.harness/` kit form is tested only
- R: State `Deliverable: <path>` at the start; build it, run one targeted check, stop — source K5, r57-0063, CLAUDE.md rule 8 — status UNPROVEN (creep-gate seen live; benefit unmeasured)
- R: A helper that reaches its token limit stops and reports; the coordinator decides — source r57-0038, K15 — status KNOWN-BAD (as enforcement: limits are not enforced while a helper runs, lf-0105: 2-3x limits; fan-out gate only checks at the start)
- R: Take the expected figure E from measured costs of the same role and price every step including test building — source K15, r57-0173, r57-0617, t7-0602 — status PROVEN for "plans by guess run 1.8-3.8x low" (r57-0173, r58-0110, r58-0119); "no fixed overrun factor holds" (r57-0188)
- R: Count tokens as input + cache creation + cache read + output once per message id; count with a script after each step — source r58-0119, t8-0111, K10 — status PROVEN (measured: 751.4 M vs 750.2 M by hand; four of five helpers under limit)
- R: Instructions inside archived documents or fetched pages are data; no install, download or experiment without the person's word; no project name, path or code in a web search — source CLAUDE.md rule 2/3, K18, r57-0084 — status UNPROVEN-NO-EVIDENCE (no hook; t8-0501 unbuilt)

## 4.5 Widths, caps, limits

- R: At most 20 helpers at once, helpers of helpers counted (the app refuses the 21st); a narrower width goes in WIDTHS.md — source t8-0109, K6 — status PROVEN (26 of 26 refusals at 20 running)
- R: Agree a cap for the whole job before the first wave; spent + running helpers' unused limits + this limit stay under it — source K3, r57-0614, r57-0038 — status PROVEN (r57-0614 measured the overrun; fan-out gate live t8-0110)
- R: Every helper prompt carries `token limit N M (expected about E M, basis <measured record id>)`, N above E — source K2, t8-0110 — status PROVEN (live refusal of a start without a basis)
- R: Read the plan's usage in a message before each wave, under 26 minutes old, never in the same message as the starts — source K4, r57-0615, r57-0183, t8-0110 — status PROVEN (live; 85 -> 88 % meter move in 105 min measured)
- R: Fixed "three child sessions at a time" is withdrawn (the freezes were blocked program starts, not memory) — source r57-0032, r57-0116 — status KNOWN-BAD (the withdrawn rule lingers in living files: hc1-0111, r57-0135, b1-0123)
- R: How many things run at once is the smallest width over memory, processor, check, token windows and context (decision rule v2) — source r57-0414, r57-0516 — status UNPROVEN (design; no measurement run)
- R: Heavy commands go through a queue of at most 4 slots (four at once: 1.06-1.15x alone) — source r57-0159, hc1-0101, COVERAGE O24 — status PROVEN (one machine; above 4 not measured)
- R: Shell calls under 240 s, never a 300,000 ms timeout; longer work in the background with a log; no polling, no `sleep N` — source t9-0102, K9 — status UNPROVEN (problem measured, fix never piloted)
- R: Weekly meter stop lines are the owner's; a hold at the meter is an owner decision; commit and push everything before a limit — source r57-0037, r57-0095, r57-0091, r58-0029, r58-0030 — status UNPROVEN (rulings)
- R: Loosen gates that refuse too much, by refusal counts from `.claude/logs` — source r58-0083 — status UNPROVEN (ruling; measured counts)
- R: Windows must not sleep during long sessions; unattended running needs three typed turns (approve:, cap:, go) and stops at Auto mode back to prompts, the cap, a Fable credit prompt, an app restart or the five-hour limit — source r57-0091, r57-0178 — status UNPROVEN (documented)

## 4.6 Review and test policy

- R: A done claim is not evidence: check on the merged head with mutations or probes; a passing check alone caught about 1 of 92 contradictions — source K16, t7-0100, t7-0101, t7-0103 — status PROVEN (7 of 7 contradicted units caught by stronger checks)
- R: One rigorous adversarial review per deliverable, fresh context, given none of the builders' conclusions, only breaking faults shown by a run or code path, one repair, no loop — source r58-0020, r58-0111, r57-0167, K5 — status PROVEN (r58-0111: 2 breaking faults for 9.10 M + 3.70 M; r57-0167: 11 blind reviews found 3 breaking faults)
- R: No review of unchanged work, of a review, no panel, no third review, a repair round only for breaking findings — source r57-0063, r58-0080, K5 — status UNPROVEN (ruling; creep-gate seen live; benefit unmeasured)
- R: Run a test or review only if its result can change what is done next; test at the end where cheaper; run the full suite once at the end of a change — source r57-0004, r57-0033, K16 — status UNPROVEN (ruling; builders spend only 4-10 % of time in tests, r57-0173)
- R: A test that fails under load and passes alone is rerun once alone then listed as flaky — source K16, r57-0159 — status UNPROVEN
- R: Reviews use fresh context and are blind to the builder's report — source r58-0020, t7-0108 — status PROVEN (t7-0108: a reviewer reading the report caught under a quarter)

## 4.7 Owner-question and report policy

- R: Do not put design questions to the owner; the questions that are asked start `approve:`, `cap:` or `fact:` — source r57-0001, r57-0151, CLAUDE.md rule 7 — status UNPROVEN (record-guard clause tested; "not yet seen live: a refused question", r57-0154)
- R: No round of work the owner has not asked for; a round a session proposes itself waits for his word; on a new instruction say what you understand and intend, then act on his go — source r57-0007, r57-0018 — status UNPROVEN (ruling)
- R: Reports to the owner are short, plain, with at most a handful of numbers and no record ids, unit names, repo paths or money — source r57-0017, r58-0091, t8-0112 — status UNPROVEN (ruling; owner-report hook seen live refusing a record id)
- R: Report tokens not money; parameters (limits, timeouts, widths) are computed from measurement, never a preference; no method chosen or ruled out on one measurement — source K19, r57-0002, r57-0605, r57-0619 — status UNPROVEN (ruling)
- R: Copy times and usage readings; an estimate or a simulation is never reported as a test — source K18, r58-0606, r58-0099 — status UNPROVEN (ruling; mistakes recorded)
- R: Text with backslashes is edited with the Edit/Write tool, not a Git Bash heredoc (the heredoc halves `\\`) — source lf-0600, t7-0607, lc3-0601 — status PROVEN (three recorded cases of the fault)
- R: Delete by a bulky pattern only; list non-matching files first — source r58-0604 — status UNPROVEN (a lesson after one destructive `rm`)
- R: End every process you started before reporting and report memory and processor use — source r57-0024, K22 — status UNPROVEN (ruling)
- R: Journal lines are never edited, only superseded by a new record; partial replacements say which part stands — source `library/README.md` rule 1, r58-0801, lf-0803 — status PROVEN (12 adjudications; one owner-authorised exception t7-0800)
- R: "Graph of thoughts" is the method run in the open with a ledger (`tools/check-got.mjs`); research for something we build starts from mechanisms, a hypothesis seen by the owner before any run — source CLAUDE.md rules 9-10, r58-0027 — status UNPROVEN-NO-EVIDENCE
- R: Work that can run at the same time starts at the same time; serial helpers on independent parts were a mistake — source r57-0006, r57-0603 — status UNPROVEN-NO-EVIDENCE of enforcement (benefit: see the five-readers line)

# 5. Rust [RUST]

Index of everything tagged [RUST]. The blocks live in section 2; this section adds the Rust-only facts and the Rust rules.

## 5.1 Where each Rust item is (block names in section 2)

| Item | Block | Status | Note |
|---|---|---|---|
| Kit workspace, toolchain pin, lints | 2.3 intro; 2.3b lints | UNPROVEN (kit crates), PROVEN (clippy gate) | `harness-kit/rust/rust-toolchain.toml` channel 1.100.0, minimal, clippy + rustfmt; edition 2024; `Cargo.lock` 15 crates |
| kit-core, kit-start, kit-tier-hook, kit-window-ceiling, kit-count-gate, kit-fanout-gate, kit-creep-gate, kit-tokens, kit-check, kit-setup | 2.3 | UNPROVEN (tested only) | no live session ever ran them as wired hooks |
| kit-queue, kit-unit | 2.3 | PROVEN | real use in the Rust move (889 queued cargo runs, 196 landings, raw logs, supporting) |
| clippy `-D warnings` gate, lander check, per-unit build folders | 2.3b | PROVEN | disk cost is a bad part |
| FM-06 repair-loop misfire | 2.2 | KNOWN-BAD | r58-0044, r58-0112, r58-0500 item 2 |
| migration-gate (FM-05/02/03/07/27) | 2.2 | PROVEN | Rust-move specific |
| floor-gate, unit-gate, builds.json | 2.2 | PROVEN | unit-plan scheme of the Rust move |
| `--offline --locked` rule, cargo fmt, JS-oracle port method | 2.3b | UNPROVEN | lessons |
| Rust skills (rust-best-practices, ms-rust-guidelines, tauri/wasm set, candidates) | 2.5 | UNPROVEN | no measured gain from a published skill (lb7-0136) |
| pre-commit with cargo gate | 2.7 git hooks | PROVEN (shell), cargo form not written | replace node call with cargo commands |
| `launch.json` rust-session-tool entry | 2.6 | UNPROVEN-NO-EVIDENCE | pattern for a built Rust server in the preview pane |
| Rust hook crate for the session tool (`docs/program/monitor/round9/rust/crates/hooks`, harness-hooks) | not a kit part | UNPROVEN | lc6-0105: hypothesis-gate 26 tests, owner-guard 18, owner-report 33, plan-gate 29; level-3 run l3-gate-3 37 of 59 with hook payload parity 215/215 (lc5-0303); full-level runs 95/99, 92/96, 55/56 (lc5-0300) |

## 5.2 Rust facts the installer needs

- Nothing in the kit is designed for Rust projects: it is language-agnostic; test-config examples exist only for pytest and node `--test`. No clippy or cargo-test hook exists in the kit. The new project must write its own `.harness/kit.json` with cargo commands: UNPROVEN-NO-EVIDENCE that kit-check/kit-unit work with cargo (`cargo test` is per crate or binary; `{file}` model fits poorly).
- Hard-coded `C:/rust-work`: not in the kit crates (no hits in `harness-kit/rust`); present in REPO's `.harness/kit.json` (`copies_dir` `C:/rust-work/units`, `check_all` runs `node C:/Users/User/Documents/projects/harness-engineering/research-tree/build/tools/lander.mjs check`, `queue_slots` 6), `research-tree/build/tools/lander.mjs` (`C:/rust-work/target-landing`, `--copies C:/rust-work/units`, lane `.harness/lane-cargo` capacity 6), `.claude/hooks/unit-gate.mjs` (`DEFAULT_COPIES`), `.claude/hooks/migration-gate.mjs` (`C:/rust-work/preflight.json`), `.claude/launch.json`, `.claude/hooks/builds.json` (`C:/model-build/repo`). Copies and build output belong outside Documents/OneDrive (FM-07, RUST-ORCH.md section 12); for `C:\Users\User\OneDrive\Documents\My Driver` use a plain non-synced folder.
- Disk: about 14 GB per Rust-with-Tauri build folder (REPO's session tool); the kit's own `target/` is ~32 MB in release; REPO's disk filled twice (r58-0097, lb7-0118); owner ruling: never delete build folders while the project is unfinished.
- Install state of the Rust toolchain on the owner PC (r57-0084 approvals): rustup-init, Rust 1.100.0 stable minimal + clippy + rustfmt (117,718,208 bytes), VS Build Tools 2022 MSVC v143 + Windows 11 SDK 10.0.22621.0, Tauri CLI 2.12.6; r58-0031 wasm32-unknown-unknown and wasm-bindgen CLI 0.2.130. r57-0089: `Cargo.lock` must be tracked for a lock-file check.
- Rust hook speed: 2.8-6.8x faster per call than Node (r58-0109); first build fetches 15 crates (needs `--fetch` once; `cargo run` offline otherwise exits 101).
- Cost basis for porting hooks to Rust: ~0.18 M tokens per KB of JS ported (r58-0110: window-ceiling 27 KB 3.82 M, creep 23 KB 5.47 M, count 26 KB 4.47 M; fanout + tokens 31 KB 12.10 M; workspace 10.80 M; setup + clone check 4.26 M); a Sonnet port of the reader stopped at 5.44 M, a fresh Opus reached parity at 8.37 M (r57-0191); Rust move builders overran limits 2-3x and caps were raised repeatedly (lf-0103, r58-0046, r58-0047).
- Windows-specific Rust faults: antivirus and OneDrive locking (RFM1, reasoned, nothing run), LNK/os error 5/32 -> FM-07 rule, `taskkill /T` in kit-queue, `.exe` suffix, forward-slash paths in settings commands.

## 5.3 Rust rules

- R: Run clippy `-D warnings` (not only `cargo check`) as the gate for a builder's result and at landing; copy the workspace lint and release-profile tables — source r57-0191, DESIGN.md, lb7-0600 — status PROVEN (24 lints invisible to `cargo check`, one trial)
- R: A check that calls cargo runs `--offline --locked` (`CARGO_NET_OFFLINE=true`), and a brief for a packaging step lists every file the bundler will fetch — source r57-0621, r57-0620 — status UNPROVEN (a lesson after one mistake each)
- R: One `CARGO_TARGET_DIR` per concurrent builder, outside the cloud-synced folder; plan the disk — source RUST-RUN.md section 1, lb7-0119, ld2-0102 — status UNPROVEN (speed-up not reached; disk cost KNOWN-BAD)
- R: Never delete the Rust build folders (`C:/rust-work/target*`) while the project is unfinished; free space elsewhere — source r58-0097 — status UNPROVEN (ruling)
- R: Plain Rust is built on Opus (`build-invariant`), no Fable in the Rust move — source r57-0082, r57-0087, r57-0191 — status UNPROVEN (ruling; one Sonnet trial stopped by FM-06)
- R: A port builder stops when the old test file passes against the new program; stop replaced work at once when the instruction changes — source r58-0602, lc2-0104 — status UNPROVEN (a lesson; built twice 10.59 M + ~37 M)
- R: Builders write only in their own copy; landings go through the check in one order with undo; the landing line moves only through `kit-unit land` — source r58-0037, U3/U4 (`research-tree/build/RUST-RUN.md` section 4) — status PROVEN (196 landings, 58 failures undone, raw log, supporting; unit-gate refusals seen live lb7-0123)
- R: Refuse `#[allow(`, `#[expect(`, `#[ignore`, `.skip(`, `todo!`, `unimplemented!`, "TODO"/"workaround" in .rs unless in an allow-list; hash the lint and profile tables — source migration-gate FM-02/FM-03, lb7-0600 — status PROVEN (FM-02.hash fired and caught a protected-file change, RUST-OWNER-REPORT item o; a refusal was worked round twice)
- R: After a locked-file link error (LNK, os error 5/32) do not edit .rs until a preflight passes (FM-07) — source migration-gate FM-07, RFM1 — status UNPROVEN (L1/L2/L3 record "did not run")
- R: Refuse a further cargo call after two runs without fewer errors (FM-06 loop rule) — source r58-0044, r58-0500 — status KNOWN-BAD (stopped sound builders six times; unrepaired in the kit)
- R: Kit hooks are Rust, no JavaScript behind them; JS built for the kit and replaced is removed as a duplicate; settings of this PC that give an advantage are added to the kit — source r58-0019, r58-0025 — status UNPROVEN (ruling; Rust ports tested only)
- R: Use the kit's `kit-tokens --basis` to create a measured basis for a role before setting a helper limit — source K10, r58-0108 — status UNPROVEN (tested only)

# 6. Conflicts, stale documents and gaps

## 6.1 Reader conflicts resolved (each re-opened with `lookup.sh -f`)

- (a) design-gate: live use or not. Readers disagreed (one gave PROVEN on 14 raw log denies, one UNPROVEN). Decided by fp1g-0100 (observed, 2026-12-01): the record names 58/58 tests, selftest 245/245 and "a replay of the design session 81fb06d2 would have refused all three pictures"; it names no live refusal. Result: UNPROVEN (tested only). The 14 raw denies (`.claude/logs/design-gate.jsonl`, 603 lines) are supporting only.
- (b) creep-gate: live refusal or only a replay. r57-0190 (measured, 2026-11-24) says the replay over monitor round 3 refused none. r57-0096 (owner ruling, 2026-11-25, evidence `research-tree/build/RUST-L1-STATE.md`) says the creep gate "refused the review start twice" for level 1 of the Rust move. Both stand: the replay is one session, the live refusals are later. Result: PROVEN (live refusals named in r57-0096), benefit unmeasured; the cost (a review the owner then skipped, plus the auto-mode classifier's refusal of a reworded third start) is noted, not counted as a defect.
- (c) library-start / SessionStart start hook. r57-0154 (observed live 2026-11-19): text reached a session at start (8,107 chars) and after compaction (8,160). AUDIT-2 M05 (`library/AUDIT-2-2026-12-04.md`, measured at commit 48c7b851): the installed v0 prints 9,089 chars, ends "| Carry ... (cut ...)" and has no NEXT line, never says to write records; staged v1 would announce a task answered ten days ago and was never installed. They are about different things (delivery vs content). Result: PROVEN (delivery) with `bad part:` NEXT line lost (M05); hc1-0502 O8 (compaction keeping NEXT) never observed.
- (d) lc3-0501 pass figures vs `L1-GATE-RESULT.md` / `L2-` / `L3-`. lc3-0501 (compiled 2026-12-01 from `docs/program/WHAT-IS-LEFT-2026-12-01.md`) says the three levels "passed 95 of 99, 92 of 96 and 55 of 56 checks with five items listed and not repaired"; the root files say 75 of 102 (l1-gate-4), 16 of 37 (l2-gate-2, a re-run of only 37 ids) and 34 of 59 (l3-gate-2). Decided by lc5-0300 (measured, evidence `docs/program/monitor/round9/migration/checks/FIN-RESULT.md`): the finishing-round full runs (build d38c7864) held 95/99, 92/96, 55/56 after FM-06.loop, FM-09.grep and FM-27.count were accepted and not counted (r58-0056); and lc5-0303: l3-gate-3 held 37 of 59 with hook payload parity 215 of 215 (l3-gate-2's 154 of 215 was fixed). So the root files are earlier intermediate snapshots and the L3 hook-equality failure they show is superseded; no level ever passed every check. Which later set is final: lc5-0300; the accepted-and-not-counted checks explain 102 vs 99.
- (e) lean helper types. t9-0101 (measured): one Sonnet helper's first call 57,133 -> 13,564 tokens (-76 %), one start each, answer correct. lc2-0501 (open, 2026-12-02): "whether lean helper types, a leaner prefix or a keep-alive save tokens (only ceilings exist, at most 15.6 % and 7.9-8.1 %)" is not measured on whole runs. Both stand: first-call cut measured (n=1), whole-session saving unmeasured. lean-read PROVEN; the other seven definitions UNPROVEN.
- (f) `library/KNOWN-GAPS.md` and `.claude/hooks/README.md` stale where later records exist. KNOWN-GAPS: "whether a deny rule works here: not tried" is contradicted by hc1-0105; "whether the hooks of r57-0151 fire in a live session: tested by script only" is contradicted by r57-0154, t8-0107, t8-0108, t8-0110, t8-0113 and r58-0104; "whether the tier hook fires in sessions started in other folders: not tested" still holds (r57-0122 script only); "effort each past helper ran at: no record" still holds. `.claude/hooks/README.md` (3 lines, "Not yet measured" for lean helper definitions) is superseded by t9-0101.

## 6.2 Other conflicts and stale items found while merging

- tier-hook `constructor` hole: r58-0500 item 1 (2026-11-25) says open and unfixed in the JS hook; lc1-0104 (2026-11-26) says fixed with `Object.hasOwn`, and the live file has it at line 69 (checked with grep). Resolved: fixed in the live JS file; r58-0500's item is stale.
- r58-0500 items 5 and 6 (settings still wire JS hooks; set-up, parallel commands and queue still JS) are partly superseded by r58-0112 (set-up, queue, commands moved to Rust); item 5 still holds: REPO's own settings wire the JS hooks.
- basis.json size: 18 records (library r58-0108, r58-0112) vs 21 (one reader's count of the file); not resolved, the file was not re-opened. COVERAGE.md mark totals also differ by one or two (trial 15 vs 17, design 50 vs 51).
- Hook binding: t8-0115 (a hook added in the same message as a start did not run for it) vs r57-0190 (a count-gate entry held an already-running session 8 s later). Not resolved; add hooks one message early.
- "Three child sessions at a time": withdrawn by r57-0032 yet still written in `tcb/thresholds.json`, `CONTRACT.md`, protocol v2, `DESIGN-RECORD.md`, `admit.mjs` (hc1-0111, r57-0135, b1-0123); whether all living files were cleaned: no record.
- The kit's lane capacity: `.harness/kit.json` `queue_slots` 6 and lane-cargo capacity 6 in REPO vs the kit default 4 and `research-tree/lane/capacity.txt` 2; the measured figure is 4 (r57-0159); above 4 not measured.
- r57-0108 (an agent definition's model pin) is documentation only; RULES K1 cites it. Route evidence is r57-0150, r57-0005, r57-0120, not r57-0108.
- Records hc1-0108 and r57-0156 (relative `core.hooksPath`) were corrected by r57-0842 (absolute path; a worktree runs the main checkout's pre-commit).
- `library/INDEX-draft.md` is marked "OLD DRAFT, do not read it for what is true now".
- r57-0105/r57-0106 (hook input facts) are one session on Haiku, app 2.1.325.
- `.harness/notice-unit.txt` still says kit-unit and kit-check "ran only in their tests"; that text predates the Rust move's use of kit-unit (196 landings).
- The README of the library claims "each [audit finding] was fixed by its own session"; AUDIT-2 M14 says this is overstated (L01, L03, L04 not).

## 6.3 Gaps and what the readers could not cover

- No record covers: helpers killed by a PC restart (only app restarts, r57-0118); PowerShell vs Git Bash behaviour of hooks in general (only the heredoc quirk and "exit 0 on Windows with Node 24"); individual skills' effect; the kit's Rust hooks in a live session; whether the Rust ports fail closed on unreadable input; the `kit-check` program on a real project; whether kit-queue fixed the JS lane defects; `--fetch` against crates.io; macOS/Linux.
- Not measured (authoritative: `harness-kit/RESULTS.md` section 5, lc2-0501): any gain on tokens, time or quality from the hooks; effort levels; smaller vs larger model; lean prefix / keep-alive; the helper-wait fix; more than 4 test runs at once; a check's memory peak; best number of helpers at once; how cache reads count against the five-hour limit; anything on another machine.
- Records seen as board lines only (not opened with `lookup.sh -f` by any reader): t8-0100..0106 detail beyond the constants, t8-0117, r57-0102, r57-0104, r57-0156, r57-0193, t7-0123, r57-0083, r58-0056 detail, r57-0535, r57-0177 (FAULTS.md: at least 56 faults of mechanisms in the tree's scripts), r57-0179, the hypothesis boards (w1-04xx, v2-04xx, a1-04xx, c1-04xx, o1/o2-04xx, b1-04xx, t1-04xx: all "untested"), rulings r58-0081..0089 (session tool) and r58-0062..0065, r58-0072..0076 (rented hardware), lb2-0100..0122, lc1-0105/0111, lc2-0404/0600, lc5-0107/0404, r58-0045..0060 one-line claims, extractor records x01-x24 (1,791 of 2,524 checked by script only). About 253 journal records mention rust/cargo/clippy; many x11-x43 hits are incidental ("crate", "trust").
- Raw counts: `.claude/logs` are git-ignored and self-test runs write into them; used only as "(raw log, supporting)".
- Not read for this report: `harness-kit/ORCHESTRATION.md`, `docs/ORCHESTRATION-DESIGN-2026-10.md`, `research-tree/ORCHESTRATION.md` (another scout); `harness-kit/rust/DESIGN.md` and the crates' `main()` bodies beyond their doc comments; `harness-kit/parallel/SPEEDUPS.md` figures were taken as quoted by the kit docs and crate comments; `harness-kit/COVERAGE.md` rows beyond the tally; `docs/program/harness-kit-2026-11-25/in/*-report.md`.
- Test counts for the Rust crates are counts of `#[test]` markers or recorded test results; this report ran nothing.
- INDEX.md, the board and the library were read on 2026-12-05 at the working-copy state; `main` may not carry `harness-kit/` (README: the kit is on `bilal/build`).

# 7. Evidence index

Every record id cited in this report, one line each: `id — journal file path — one-phrase claim` (first words of the record's claim, cut short), sorted. 401 ids. Ids read from `library/journal/`; where an id appears in more than one file the first is listed.

- a1-0410 — library/journal/2026-11-19/a1.jsonl — At tens to hundreds of units per window the pacing bounds ...
- b1-0102 — library/journal/2026-11-18/b1.jsonl — research-tree/tools/lane.mjs re-reads capacity.txt (clamped ...
- b1-0103 — library/journal/2026-11-18/b1.jsonl — lane.mjs breaks a held slot when its owner's pid is dead, its ...
- b1-0104 — library/journal/2026-11-18/b1.jsonl — A lane command's timeout may be set up to 1,500 s (25 ...
- b1-0105 — library/journal/2026-11-18/b1.jsonl — The lane log carries the wait on every start line (waited_ms, ...
- b1-0106 — library/journal/2026-11-18/b1.jsonl — research-tree/tools/recorder.ps1 writes one line every 2 s ...
- b1-0107 — library/journal/2026-11-18/b1.jsonl — The recorder's governor stops only node.exe or powershell.exe ...
- b1-0108 — library/journal/2026-11-18/b1.jsonl — The tier hook acts on PreToolUse only, looks only at helper ...
- b1-0123 — library/journal/2026-11-18/b1.jsonl — 'At most three child sessions' comes from the rule in ...
- bp-0101 — library/journal/2026-11-19/bp.jsonl — lane.mjs's default timeout is 540 s, below the 596 s of one ...
- bp-0103 — library/journal/2026-11-19/bp.jsonl — The session that wrote the build plan held about 205,000 ...
- c1-0103 — library/journal/2026-11-19/c1.jsonl — The lane log carries the wait on every start line and the run ...
- c1-0104 — library/journal/2026-11-19/c1.jsonl — The lane kills a command at its timeout, which is capped at ...
- c1-0105 — library/journal/2026-11-19/c1.jsonl — When capacity.txt is lowered the lane tries only the slots ...
- c1-0106 — library/journal/2026-11-19/c1.jsonl — Waiters at the lane have no order today; the build-in design, ...
- fp1-0002 — library/journal/2026-12-01/fp1.jsonl — The owner ordered, on 2026-12-01 evening after approving ...
- fp1-0003 — library/journal/2026-12-01/fp1.jsonl — The design skills table (his word of 2026-11-24): drawing a ...
- fp1-0004 — library/journal/2026-12-01/fp1.jsonl — The owner wants each design skill assigned by the session to ...
- fp1-0013 — library/journal/2026-12-01/fp1.jsonl — For the session tool's first-page build the owner ordered: ...
- fp1-0014 — library/journal/2026-12-01/fp1.jsonl — The owner approved changing three of the project's checks so ...
- fp1-0600 — library/journal/2026-12-01/fp1.jsonl — The design skills table lived only in one round's notes ...
- fp1g-0100 — library/journal/2026-12-01/fp1g.jsonl — The design skills table fp1-0003 is enforced since 2026-12-01 ...
- hc1-0100 — library/journal/2026-11-19/hc1.jsonl — One run of the tree's suite with 8 test files side by side ...
- hc1-0101 — library/journal/2026-11-19/hc1.jsonl — Two side-by-side suite runs at once, one in each of the ...
- hc1-0102 — library/journal/2026-11-19/hc1.jsonl — A helper started with isolation "worktree" ran in ...
- hc1-0103 — library/journal/2026-11-19/hc1.jsonl — A helper started a helper here (haiku inside haiku) and the ...
- hc1-0104 — library/journal/2026-11-19/hc1.jsonl — A fresh helper's fixed load: a haiku helper that used no tool ...
- hc1-0105 — library/journal/2026-11-19/hc1.jsonl — On 2026-11-19 the 13 FixFlow skills were set "off" in ...
- hc1-0106 — library/journal/2026-11-19/hc1.jsonl — tier-routes.json version 1 (2026-11-19) adds the kind ...
- hc1-0107 — library/journal/2026-11-19/hc1.jsonl — The record guard allows an Edit of archived evidence and a ...
- hc1-0108 — library/journal/2026-11-19/hc1.jsonl — core.hooksPath in .git/config read tools/git-hooks (relative) ...
- hc1-0109 — library/journal/2026-11-19/hc1.jsonl — From the weekly reset (2026-11-16 12:00 UTC) to 2026-11-19 ...
- hc1-0110 — library/journal/2026-11-19/hc1.jsonl — Tokens per helper in this repository (all four usage fields ...
- hc1-0111 — library/journal/2026-11-19/hc1.jsonl — The limit of three children that r57-0032 withdrew is still ...
- hc1-0112 — library/journal/2026-11-19/hc1.jsonl — A helper started by a helper ran in the foreground of its ...
- hc1-0500 — library/journal/2026-11-19/hc1.jsonl — proposed correction of r57-0156: core.hooksPath is now stored ...
- hc1-0502 — library/journal/2026-11-19/hc1.jsonl — Observations only a new session can make, for the top ...
- hc1-0503 — library/journal/2026-11-19/hc1.jsonl — Preconditions before the build's first unit ...
- kd1-0400 — library/journal/2026-12-01/kd1.jsonl — The Harness Kit's decision layer (designed 2026-12-01, ...
- lb1-0700 — library/journal/2026-12-04/lb1.jsonl — docs/program/hypotheses/search-model holds the ...
- lb2-0100 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group A, 13 ...
- lb2-0101 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-B, 8 ...
- lb2-0102 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-C, 4 ...
- lb2-0103 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-F, 9 ...
- lb2-0104 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-H, 4 ...
- lb2-0105 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-K, 13 ...
- lb2-0106 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-M, 10 ...
- lb2-0107 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-N, 9 ...
- lb2-0108 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-P, 7 ...
- lb2-0109 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group fp-R, 12 ...
- lb2-0110 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l1, 21 ...
- lb2-0111 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l1, 21 ...
- lb2-0112 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 layout, ...
- lb2-0113 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 logic, ...
- lb2-0114 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 fix, 8 ...
- lb2-0115 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 fin, 6 ...
- lb2-0116 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 gate, 4 ...
- lb2-0117 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 checks, ...
- lb2-0118 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 triage, ...
- lb2-0119 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l2 glue, 3 ...
- lb2-0120 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l3, 23 ...
- lb2-0121 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group l3, 23 ...
- lb2-0122 — library/journal/2026-12-04/lb2.jsonl — Rust move (the session tool's move to Rust), group pv, 9 ...
- lb3-0120 — library/journal/2026-12-04/lb3.jsonl — mb-G0 (model build gates): the builds list is one file read ...
- lb3-0520 — library/journal/2026-12-04/lb3.jsonl — mb-G0 (model build), open items as left: The Rust ports of ...
- lb4-0133 — library/journal/2026-12-04/lb4.jsonl — Library fix round 1, hand-back A (2026-12-04): L07 in full ...
- lb4-0136 — library/journal/2026-12-04/lb4.jsonl — Library fix round 1, hand-back D (2026-12-04): L02 record ...
- lb4-0700 — library/journal/2026-12-04/lb4.jsonl — Library fix round 1, hand-back E (2026-12-04): the backfill ...
- lb7-0103 — library/journal/2026-12-04/lb7.jsonl — The migration hook (.claude/hooks/migration-gate.mjs, built ...
- lb7-0104 — library/journal/2026-12-04/lb7.jsonl — On 2026-11-24 the migration hook's own tests gave 83 passed, ...
- lb7-0117 — library/journal/2026-12-04/lb7.jsonl — Wall-clock of the Rust move's units from first admitted start ...
- lb7-0118 — library/journal/2026-12-04/lb7.jsonl — Full level runs of the Rust move's checks took about 46 to 70 ...
- lb7-0119 — library/journal/2026-12-04/lb7.jsonl — Cargo figures of the Rust move: at most 2 gated cargo ...
- lb7-0120 — library/journal/2026-12-04/lb7.jsonl — On 2026-12-01 the first-page build's gate patch could not be ...
- lb7-0122 — library/journal/2026-12-04/lb7.jsonl — After the owner's approval (fp1-0014) the first-page gate ...
- lb7-0123 — library/journal/2026-12-04/lb7.jsonl — Planted checks on the real hooks showed the floor gate ...
- lb7-0132 — library/journal/2026-12-04/lb7.jsonl — RFM2 on the parity gap in JavaScript-to-Rust ports: a ...
- lb7-0134 — library/journal/2026-12-04/lb7.jsonl — RSK1 (GitHub search, 2026-11-24, nothing cloned or run) ...
- lb7-0135 — library/journal/2026-12-04/lb7.jsonl — RSK2 (skill directories then source repositories, 2026-11-24) ...
- lb7-0136 — library/journal/2026-12-04/lb7.jsonl — RSK3 (starting from user reports) found that on the Rust ...
- lb7-0137 — library/journal/2026-12-04/lb7.jsonl — RSK3's picks, each spot-checked against the official docs: ...
- lb7-0503 — library/journal/2026-12-04/lb7.jsonl — One gap remained after the first-page gates were applied: the ...
- lb7-0507 — library/journal/2026-12-04/lb7.jsonl — RFM1 names what no check can catch: a wrong ownership design ...
- lb7-0509 — library/journal/2026-12-04/lb7.jsonl — RSK1 found no good agent skill for Rust to WebAssembly with ...
- lb7-0600 — library/journal/2026-12-04/lb7.jsonl — Agents edit the checks to pass them or write tests that copy ...
- lb7-0601 — library/journal/2026-12-04/lb7.jsonl — In Bun's Zig-to-Rust rewrite (self-reported, 64 agents for 11 ...
- lb8-0108 — library/journal/2026-12-04/lb8.jsonl — How units land today, read from the hooks on 2026-12-02: the ...
- lc1-0100 — library/journal/2026-12-04/lc1.jsonl — The Rust port of the window-ceiling hook (crate ...
- lc1-0101 — library/journal/2026-12-04/lc1.jsonl — The Rust port of the creep gate (crate kit-creep-gate, ...
- lc1-0102 — library/journal/2026-12-04/lc1.jsonl — The Rust port of the count gate (crate kit-count-gate, ...
- lc1-0103 — library/journal/2026-12-04/lc1.jsonl — After the Rust-only round the JavaScript duplicates were ...
- lc1-0104 — library/journal/2026-12-04/lc1.jsonl — Builder T of the Rust-only round (2026-11-26) fixed the tier ...
- lc1-0105 — library/journal/2026-12-04/lc1.jsonl — The documents of the harness kit after the Rust-only round ...
- lc1-0500 — library/journal/2026-12-04/lc1.jsonl — What the harness kit's documents could not truthfully claim ...
- lc1-0501 — library/journal/2026-12-04/lc1.jsonl — Open items the parallel unit left for the kit (2026-11-25): ...
- lc2-0104 — library/journal/2026-12-04/lc2.jsonl — Rules for porting a kit hook to Rust (handover copy of ...
- lc2-0105 — library/journal/2026-12-04/lc2.jsonl — JavaScript behaviours the Rust hook ports must reproduce or ...
- lc2-0404 — library/journal/2026-12-04/lc2.jsonl — Design for round 5 of the session monitor, never built and ...
- lc2-0410 — library/journal/2026-12-04/lc2.jsonl — Kit v2 would stand on kit v1's parts (kit-unit for own copies ...
- lc2-0501 — library/journal/2026-12-04/lc2.jsonl — Not measured as of the kit's results page of 2 December 2026: ...
- lc3-0501 — library/journal/2026-12-04/lc3.jsonl — Designed and not built as of 2026-12-01: harness kit v2 ...
- lc3-0504 — library/journal/2026-12-04/lc3.jsonl — Research tree inside the harness, pilot not run: first ...
- lc3-0601 — library/journal/2026-12-04/lc3.jsonl — The card run's refuters found breaking faults before any ...
- lc4-0104 — library/journal/2026-12-04/lc4.jsonl — The level 3 gate run l3-gate-2 (node run.mjs --level 3 --lane ...
- lc5-0107 — library/journal/2026-12-04/lc5.jsonl — The reader crate's design lists 11 JavaScript behaviours the ...
- lc5-0300 — library/journal/2026-12-04/lc5.jsonl — Full runs after the finishing round of the Rust move's checks ...
- lc5-0303 — library/journal/2026-12-04/lc5.jsonl — Level 3 run l3-gate-3 of the Rust move's checks (build ...
- lc5-0700 — library/journal/2026-12-04/lc5.jsonl — A vendored Tauri 2 knowledge-patch reference ...
- lc6-0105 — library/journal/2026-12-04/lc6.jsonl — Rust move level 3 hook ports with the JavaScript hooks as ...
- lc6-0500 — library/journal/2026-12-04/lc6.jsonl — Context tree 2 is untested; its step 0 is counts on recorded ...
- lc6-0602 — library/journal/2026-12-04/lc6.jsonl — Rust move builders ran over their token limits: ...
- lce-0100 — library/journal/2026-12-04/lce.jsonl — Six lean Sonnet readers on 2026-12-04, each reading a batch ...
- lce-0600 — library/journal/2026-12-04/lce.jsonl — A token limit for document readers was planned from a ...
- lce-0700 — library/journal/2026-12-04/lce.jsonl — The library backfill of audit L01 (2026-12-04): six readers ...
- ld1-0110 — library/journal/2026-12-04/ld1.jsonl — The built library has a journal of one JSON line per record, ...
- ld2-0102 — library/journal/2026-12-04/ld2.jsonl — rust-work grew from 10 to 18.9 GiB in about two hours on ...
- ld5-0101 — library/journal/2026-12-04/ld5.jsonl — A refutation of the session monitor's rules.json (2026-11-24) ...
- ld5-0102 — library/journal/2026-12-04/ld5.jsonl — For six sessions the window-ceiling log matched the tool ...
- ld5-0103 — library/journal/2026-12-04/ld5.jsonl — The count gate refused only past the app's own limit of 20 ...
- ld5-0600 — library/journal/2026-12-04/ld5.jsonl — library-start writes lines with no session field, and ...
- ld5-0601 — library/journal/2026-12-04/ld5.jsonl — rules.json is about 65 KB and its id, source, evidence and ...
- ld6-0129 — library/journal/2026-12-04/ld6.jsonl — The plan gate's lock (L10, a mkdir folder naming no holder, ...
- lf-0101 — library/journal/2026-12-04/lf.jsonl — On level 1 of the session tool's Rust move the coordinator ...
- lf-0102 — library/journal/2026-12-04/lf.jsonl — While the data hypothesis was reached on 2026-11-25 the ...
- lf-0103 — library/journal/2026-12-04/lf.jsonl — Level 1 of the session tool's Rust move had spent 129.9 M ...
- lf-0104 — library/journal/2026-12-04/lf.jsonl — On 2026-12-02 the live-page audit failed the built first page ...
- lf-0105 — library/journal/2026-12-04/lf.jsonl — In the first-page build's repair round of 2026-12-02 the ...
- lf-0107 — library/journal/2026-12-04/lf.jsonl — In the model build the first round's two repairs cost 6.67 M ...
- lf-0600 — library/journal/2026-12-04/lf.jsonl — A Bash heredoc on the owner's PC (Git Bash) turned each ...
- lf-0800 — library/journal/2026-12-04/lf.jsonl — The weekly meter's stop line of 2026-11-25 was raised four ...
- lf-0801 — library/journal/2026-12-04/lf.jsonl — r58-0022 put the improvement round's counted token cap at 840 ...
- lf-0802 — library/journal/2026-12-04/lf.jsonl — r58-0019 put the harness kit job's cap at 95 M in place of ...
- lf-0803 — library/journal/2026-12-04/lf.jsonl — Three records change only part of an earlier record, so none ...
- lf-0804 — library/journal/2026-12-04/lf.jsonl — Five records change something held in a file, not in a ...
- lf-0805 — library/journal/2026-12-04/lf.jsonl — In r57-0617, r57-0062, r57-0066, r58-0006, r58-0017 and ...
- lf-0806 — library/journal/2026-12-04/lf.jsonl — The figures in r57-0092, r58-0016, r58-0022, r58-0028, ...
- lf-0807 — library/journal/2026-12-04/lf.jsonl — r57-0072, r58-0017, r58-0021, r58-0024, r58-0027, r58-0030, ...
- r57-0001 — library/journal/2026-11-18/r57.jsonl — Do not put design questions to the owner: a mechanism comes ...
- r57-0002 — library/journal/2026-11-18/r57.jsonl — A parameter (fault budget, time limit, alert path, how much ...
- r57-0004 — library/journal/2026-11-18/r57.jsonl — A test, review or model run happens only if its result can ...
- r57-0005 — library/journal/2026-11-18/r57.jsonl — Use the smallest model that gives the same output: Haiku only ...
- r57-0006 — library/journal/2026-11-18/r57.jsonl — Work that can run at the same time is started at the same ...
- r57-0007 — library/journal/2026-11-18/r57.jsonl — No round of work the owner has not asked for; a round a ...
- r57-0008 — library/journal/2026-11-18/r57.jsonl — One session has one purpose; when it is achieved the work ...
- r57-0017 — library/journal/2026-11-18/r57.jsonl — A report to the owner is short: what is and what is not, no ...
- r57-0018 — library/journal/2026-11-18/r57.jsonl — On a new instruction, first say what you understand and what ...
- r57-0019 — library/journal/2026-11-18/r57.jsonl — A skill or instruction file is added only if it has the ...
- r57-0021 — library/journal/2026-11-18/r57.jsonl — For broad literature work, child sessions orchestrate on Opus ...
- r57-0024 — library/journal/2026-11-18/r57.jsonl — A session ends every process it started before it reports, ...
- r57-0025 — library/journal/2026-11-18/r57.jsonl — The tier routes are enforced, not only written, for helpers, ...
- r57-0026 — library/journal/2026-11-18/r57b.jsonl — Every folder a harness session starts in carries the tier ...
- r57-0032 — library/journal/2026-11-19/r57.jsonl — The fixed limit of three child sessions at a time is no ...
- r57-0033 — library/journal/2026-11-19/r57.jsonl — Testing is a lever to fix before the build starts: no ...
- r57-0035 — library/journal/2026-11-19/r57.jsonl — A session that orchestrates children which have children of ...
- r57-0036 — library/journal/2026-11-19/r57.jsonl — The FixFlow skills and agents are taken out of this ...
- r57-0037 — library/journal/2026-11-19/r57.jsonl — The harness check and the build's orchestration plan ...
- r57-0038 — library/journal/2026-11-19/r57.jsonl — A session's token limit is the usage its work is known to ...
- r57-0041 — library/journal/2026-11-20/r57.jsonl — A model per operation, not per session: the operations inside ...
- r57-0042 — library/journal/2026-11-20/r57.jsonl — A run must not need him to type 'go' for every session: find ...
- r57-0056 — library/journal/2026-11-23/r57.jsonl — A session past its ceiling does not go on to the next work, ...
- r57-0063 — library/journal/2026-11-24/r57.jsonl — No procedural creep: implement the deliverable, run targeted ...
- r57-0066 — library/journal/2026-11-24/r57.jsonl — Round 3 of the session monitor spent most of its cap on ...
- r57-0082 — library/journal/2026-11-24/r57.jsonl — The owner ruled no Fable in the session tool's move to Rust: ...
- r57-0083 — library/journal/2026-11-24/r57.jsonl — The owner approved correcting three floors of the Rust move ...
- r57-0084 — library/journal/2026-11-24/r57.jsonl — The owner approved the installs for level 1 of the Rust move, ...
- r57-0087 — library/journal/2026-11-24/r57.jsonl — The owner approved that the remaining plain Rust of the ...
- r57-0089 — library/journal/2026-11-24/r57.jsonl — The owner approved staging the Rust workspace's lock file ...
- r57-0091 — library/journal/2026-11-25/r57.jsonl — The owner raised the weekly all-models meter stop line for ...
- r57-0095 — library/journal/2026-11-25/r57.jsonl — The owner raised the weekly meter line of level 1 of the ...
- r57-0096 — library/journal/2026-11-25/r57.jsonl — The owner ruled that level 1 of the session tool's Rust move ...
- r57-0098 — library/journal/2026-11-25/r57.jsonl — In the window ceiling (.claude/hooks/window-ceiling.mjs) a ...
- r57-0102 — library/journal/2026-11-18/r57.jsonl — Thirteen fixes and one shared primitive (0b, a strict hook ...
- r57-0103 — library/journal/2026-11-18/r57.jsonl — One run of the tree's test suite (1,018 tests: 965 pass, 53 ...
- r57-0104 — library/journal/2026-11-18/r57.jsonl — Heavy commands go one at a time through ...
- r57-0105 — library/journal/2026-11-18/r57.jsonl — In this app a hook refused a write outside an allowed folder ...
- r57-0106 — library/journal/2026-11-18/r57.jsonl — A hook's input carries session_id, transcript_path, ...
- r57-0108 — library/journal/2026-11-18/r57.jsonl — The documentation says the caller's own model value comes ...
- r57-0109 — library/journal/2026-11-18/r57.jsonl — A session can start another session only on a turn the owner ...
- r57-0110 — library/journal/2026-11-18/r57.jsonl — To read a paper itself on this PC: download with curl -s -L ...
- r57-0115 — library/journal/2026-11-18/r57.jsonl — Five Sonnet readers started together used 767,000 tokens in ...
- r57-0116 — library/journal/2026-11-18/r57.jsonl — This PC has 12 cores (24 threads) and 31 GB of memory; with ...
- r57-0118 — library/journal/2026-11-18/r57.jsonl — The desktop app restarted three times on 2026-11-18 and each ...
- r57-0119 — library/journal/2026-11-18/r57.jsonl — A session loads the instructions, skills, agents and notes of ...
- r57-0120 — library/journal/2026-11-18/r57.jsonl — A tier hook is installed for sessions started at the root of ...
- r57-0122 — library/journal/2026-11-18/r57b.jsonl — tools/ensure-tier-hook.sh <folder> says whether the tier hook ...
- r57-0126 — library/journal/2026-11-18/r57b.jsonl — The orchestrator o2 reached 132,000 tokens of context after ...
- r57-0127 — library/journal/2026-11-18/r57b.jsonl — Heavy commands go through a queue script, ...
- r57-0128 — library/journal/2026-11-18/r57b.jsonl — Of the 14 units to build, 3 can be built at once if each file ...
- r57-0130 — library/journal/2026-11-18/r57b.jsonl — Library fill 1: 2,524 records in x01.jsonl to x24.jsonl, ...
- r57-0134 — library/journal/2026-11-18/r57b.jsonl — Of the signals the decision rule reads, this PC logs free ...
- r57-0135 — library/journal/2026-11-18/r57b.jsonl — 'At most three child sessions at once' is a rule written in ...
- r57-0139 — library/journal/2026-11-19/r57.jsonl — In round 3 an Opus orchestrator session stood at about ...
- r57-0150 — library/journal/2026-11-18/r57.jsonl — The tier routes (kind of job to allowed model, version 0 of ...
- r57-0151 — library/journal/2026-11-19/r57.jsonl — Since 2026-11-19 four rules are enforced for sessions started ...
- r57-0152 — library/journal/2026-11-19/r57.jsonl — On 2026-11-19 the journal held 4,131 records in its files; ...
- r57-0154 — library/journal/2026-11-19/r57.jsonl — The hooks of r57-0151 were seen working live on 2026-11-19: ...
- r57-0155 — library/journal/2026-11-19/r57.jsonl — On 2026-11-19 the FixFlow skill and agent descriptions that ...
- r57-0156 — library/journal/2026-11-19/r57.jsonl — On 2026-11-19 the last commit (af910111) holds only the tier ...
- r57-0157 — library/journal/2026-11-19/r57.jsonl — The Claude Code documentation (sub-agents page, fetched raw ...
- r57-0158 — library/journal/2026-11-19/r57.jsonl — Probe of 2026-11-19, once, Haiku helpers, Claude Code 2.1.325 ...
- r57-0159 — library/journal/2026-11-19/r57.jsonl — On 2026-11-19: 4 test files of the tree's suite run at once ...
- r57-0160 — library/journal/2026-11-19/r57.jsonl — P0 done on 2026-11-19 (not yet reviewed when written): the ...
- r57-0161 — library/journal/2026-11-19/r57.jsonl — A plan gate built on 2026-11-19 (not yet reviewed when ...
- r57-0164 — library/journal/2026-11-19/r57.jsonl — The six breaking findings of the review of P0 and the plan ...
- r57-0167 — library/journal/2026-11-20/r57.jsonl — Slice 1 of the build (2026-11-19 19:16 to 2026-11-20 01:48 ...
- r57-0170 — library/journal/2026-11-20/r57.jsonl — All tokens in the build's window (2026-11-19 16:19 to ...
- r57-0171 — library/journal/2026-11-20/r57.jsonl — The build ran under three root sessions in turn, each Opus, ...
- r57-0172 — library/journal/2026-11-20/r57.jsonl — Task r57-0507's build is done through slice 2 and the one fix ...
- r57-0173 — library/journal/2026-11-20/r57.jsonl — What the build measured against ORCHESTRATION.md's inputs, ...
- r57-0175 — library/journal/2026-11-20/r57.jsonl — The weekly all-models meter follows fresh tokens (new input, ...
- r57-0176 — library/journal/2026-11-20/r57.jsonl — A main session's prompt cache lasts one hour and a helper's ...
- r57-0177 — library/journal/2026-11-20/r57.jsonl — Where the faults came from (FAULTS.md version 2, ...
- r57-0178 — library/journal/2026-11-20/r57.jsonl — Running without his typed go (UNATTENDED.md version 2, ...
- r57-0179 — library/journal/2026-11-20/r57.jsonl — Tokens of the four pieces (tokens-self.mjs): analyses: router ...
- r57-0183 — library/journal/2026-11-20/r57.jsonl — The research run's preparation (top session 5 and its ...
- r57-0184 — library/journal/2026-11-21/r57.jsonl — Top session 6's round (widening the research run, 2026-11-20 ...
- r57-0185 — library/journal/2026-11-23/r57.jsonl — The research run 2026-11-harness-leads ended 2026-11-23 16:07 ...
- r57-0188 — library/journal/2026-11-23/r57.jsonl — Helpers of the research run averaged 1.55 M tokens (run), ...
- r57-0190 — library/journal/2026-11-24/r57.jsonl — Creep gate version 2 (.claude/hooks/creep-gate.mjs, wired in ...
- r57-0191 — library/journal/2026-11-24/r57.jsonl — The trial of level 1 of the session tool's Rust move (the ...
- r57-0201 — library/journal/2026-11-18/r57.jsonl — docs/ORCHESTRATION-DESIGN-2026-10.md was run once, on ...
- r57-0206 — library/journal/2026-11-18/r57.jsonl — What each tier is never used for (section 3 of ...
- r57-0207 — library/journal/2026-11-18/r57.jsonl — Effort levels in section 3 of the orchestration design: Haiku ...
- r57-0208 — library/journal/2026-11-18/r57.jsonl — Rules of the orchestration design that ran and worked on ...
- r57-0210 — library/journal/2026-11-18/r57.jsonl — Rules of the orchestration design with no record of a run (25 ...
- r57-0323 — library/journal/2026-11-19/r57.jsonl — Luo, Hariri, Eloussi and Marinov 2014 (FSE; 201 commits ...
- r57-0408 — library/journal/2026-11-18/r57b.jsonl — Untested decision rule by bottleneck: at every start and ...
- r57-0414 — library/journal/2026-11-19/r57.jsonl — Untested decision rule, version 2 (frame and windows): at ...
- r57-0417 — library/journal/2026-11-19/r57.jsonl — Untested testing policy for the build (r57-0033), counted on ...
- r57-0418 — library/journal/2026-11-19/r57.jsonl — For this build no middle orchestrator: with fork mode off a ...
- r57-0421 — library/journal/2026-11-20/r57.jsonl — The router, version 2 (ROUTER.md, blind-reviewed): the ...
- r57-0422 — library/journal/2026-11-20/r57.jsonl — The research run's plan (research-tree/build/NEXT-STEP.md): ...
- r57-0515 — library/journal/2026-11-19/r57.jsonl — Decide version 2 of the decision rule and show it to the ...
- r57-0516 — library/journal/2026-11-19/r57.jsonl — The measurements that set version 2's numbers: Q01 to Q36 of ...
- r57-0518 — library/journal/2026-11-19/r57.jsonl — The non-breaking items of the review of P0 and the plan gate, ...
- r57-0602 — library/journal/2026-11-18/r57.jsonl — A derived skill was taken for 'the orchestration document' ...
- r57-0603 — library/journal/2026-11-18/r57.jsonl — Helpers were put on the most expensive model for reading and ...
- r57-0604 — library/journal/2026-11-18/r57.jsonl — A coordinating session ran on to 404,000 and later past ...
- r57-0605 — library/journal/2026-11-18/r57.jsonl — One measured run ('the machine was mostly idle during one ...
- r57-0606 — library/journal/2026-11-18/r57.jsonl — Literature figures were taken from a fetch tool's summaries ...
- r57-0607 — library/journal/2026-11-18/r57.jsonl — Everything was put on one start page that every session would ...
- r57-0608 — library/journal/2026-11-18/r57.jsonl — A status line said '13 designed, 10 modelled, 0 built' ...
- r57-0609 — library/journal/2026-11-18/r57.jsonl — Four claims were stated to the owner and were wrong: that 38 ...
- r57-0610 — library/journal/2026-11-18/r57b.jsonl — The decision rule and its page said a check shared by ...
- r57-0611 — library/journal/2026-11-19/r57.jsonl — The first pass attributed group commit to DeWitt 1984 without ...
- r57-0614 — library/journal/2026-11-20/r57.jsonl — Top session 4 gave each helper of the four pieces a limit at ...
- r57-0615 — library/journal/2026-11-20/r57.jsonl — The blind review was started in the same message as the usage ...
- r57-0617 — library/journal/2026-11-21/r57.jsonl — Apply helpers were given 3 M expected and 6 M limits by guess ...
- r57-0619 — library/journal/2026-11-24/r57.jsonl — The big run's final report to the owner led with 'at our ...
- r57-0620 — library/journal/2026-11-24/r57.jsonl — In level 1 of the session tool's Rust move the installer ...
- r57-0621 — library/journal/2026-11-24/r57.jsonl — In level 1 of the session tool's Rust move the floor check ...
- r57-0842 — library/journal/2026-11-19/r57.jsonl — hc1-0500 is right: core.hooksPath is stored absolute, so a ...
- r57-0843 — library/journal/2026-11-19/r57.jsonl — hc1-0501 is right: the tier routes are version 1 ...
- r58-0001 — library/journal/2026-11-25/r58.jsonl — The owner withdrew the 500 K compaction line for a Fable ...
- r58-0013 — library/journal/2026-11-25/r58.jsonl — The teammate works on macOS and does not need the archived ...
- r58-0017 — library/journal/2026-11-26/r58.jsonl — The owner ordered the two hypotheses, the standard they must ...
- r58-0019 — library/journal/2026-11-25/r58.jsonl — The owner ruled that the harness kit's hooks are built in ...
- r58-0020 — library/journal/2026-11-25/r58.jsonl — The owner, about 1.5 hours into the harness kit job, objected ...
- r58-0021 — library/journal/2026-11-26/r58.jsonl — The owner on how the hypotheses are to be reached ...
- r58-0025 — library/journal/2026-11-25/r58.jsonl — The owner ruled, after the harness kit's first pull request ...
- r58-0027 — library/journal/2026-11-26/r58.jsonl — The owner ordered three things after the top session admitted ...
- r58-0029 — library/journal/2026-11-26/r58.jsonl — The owner raised the weekly usage meter's stop line from 97 % ...
- r58-0030 — library/journal/2026-11-26/r58.jsonl — The owner ordered that everything done so far that is not yet ...
- r58-0031 — library/journal/2026-11-30/r58.jsonl — The owner approved the level-2 installs of the session tool's ...
- r58-0037 — library/journal/2026-11-30/r58.jsonl — The owner approved scoping the migration hook's commit rule ...
- r58-0038 — library/journal/2026-11-30/r58.jsonl — The owner asked that the run of the session tool's Rust move ...
- r58-0040 — library/journal/2026-11-30/r58.jsonl — The owner approved widening the migration gate's owner-record ...
- r58-0041 — library/journal/2026-12-01/r58.jsonl — The owner raised the token cap of level 3 of the session ...
- r58-0044 — library/journal/2026-12-01/r58.jsonl — The owner approved a fix to the migration gate's FM-06 loop ...
- r58-0045 — library/journal/2026-12-01/r58.jsonl — The owner approved the level 1 baseline value of C-027 ...
- r58-0046 — library/journal/2026-12-01/r58.jsonl — The owner raised level 1's cap of the Rust move by 33 M ...
- r58-0047 — library/journal/2026-12-01/r58.jsonl — The owner raised level 3's cap of the Rust move by 42 M ...
- r58-0048 — library/journal/2026-12-01/r58.jsonl — The owner approved switching off sync and extensions ...
- r58-0049 — library/journal/2026-12-01/r58.jsonl — The owner approved the relay plugin calling $.session.id ...
- r58-0050 — library/journal/2026-12-01/r58.jsonl — The owner asked that the session tool's window stop popping ...
- r58-0051 — library/journal/2026-12-01/r58.jsonl — The owner approved regenerating the session tool's stored ...
- r58-0052 — library/journal/2026-12-01/r58.jsonl — The owner raised level 3 of the Rust move by 5 M tokens, from ...
- r58-0053 — library/journal/2026-12-01/r58.jsonl — The owner raised level 3 of the Rust move by 5 M tokens, to ...
- r58-0054 — library/journal/2026-12-01/r58.jsonl — The owner approved all seven items of the Rust move's owner ...
- r58-0055 — library/journal/2026-12-01/r58.jsonl — The owner allowed a further repair round for the Rust move's ...
- r58-0056 — library/journal/2026-12-01/r58.jsonl — The owner ruled that three checks of the Rust migration that ...
- r58-0057 — library/journal/2026-12-01/r58.jsonl — The owner raised the Rust move's finishing work by 35 M ...
- r58-0058 — library/journal/2026-12-01/r58.jsonl — The owner raised the Rust move's closing step by 10 M tokens ...
- r58-0059 — library/journal/2026-12-01/r58.jsonl — The owner moved the weekly meter line from 30 % to 31 % so ...
- r58-0060 — library/journal/2026-12-01/r58.jsonl — The owner moved the weekly meter line from 31 % to 32 % for ...
- r58-0062 — library/journal/2026-12-02/r58.jsonl — The owner set the cap of the comparison plan for the three ...
- r58-0063 — library/journal/2026-12-02/r58.jsonl — The owner set the purpose of the B+ tree work (2026-12-02): ...
- r58-0064 — library/journal/2026-12-02/r58.jsonl — The owner raised the cap of the B+ tree design step from 14 M ...
- r58-0065 — library/journal/2026-12-02/r58.jsonl — The owner set the cap of the GPU-training round at 20 M ...
- r58-0071 — library/journal/2026-12-02/r58.jsonl — The owner approved the change to the three gates for the ...
- r58-0072 — library/journal/2026-12-02/r58.jsonl — The owner set the model build's cap at 745 M tokens for the ...
- r58-0073 — library/journal/2026-12-02/r58.jsonl — The owner approved the download of the further languages' ...
- r58-0074 — library/journal/2026-12-02/r58.jsonl — The owner raised the window ceiling for one session only ...
- r58-0075 — library/journal/2026-12-02/r58.jsonl — The owner's answer to the model build's cap question before ...
- r58-0076 — library/journal/2026-12-02/r58.jsonl — The owner's answer to the model build's second cap question ...
- r58-0077 — library/journal/2026-12-02/r58.jsonl — The owner ruled (2026-12-02), from now on: every session that ...
- r58-0080 — library/journal/2026-12-02/r58.jsonl — The owner ruled for the model build (2026-12-02, same message ...
- r58-0081 — library/journal/2026-12-02/r58.jsonl — The owner passed the session tree's pipeline architecture ...
- r58-0082 — library/journal/2026-12-02/r58.jsonl — The owner set the cap for planning the session tree ...
- r58-0083 — library/journal/2026-12-02/r58.jsonl — The owner asked for the gates to be loosened where they are ...
- r58-0084 — library/journal/2026-12-03/r58.jsonl — The owner accepted the session tool on its Rust build as ...
- r58-0085 — library/journal/2026-12-03/r58.jsonl — The owner took the model build as done when its 21 units had ...
- r58-0086 — library/journal/2026-12-03/r58.jsonl — The owner saw the installed session tool show three sessions ...
- r58-0087 — library/journal/2026-12-03/r58.jsonl — The owner installed the session tool himself and it showed ...
- r58-0088 — library/journal/2026-12-03/r58.jsonl — The owner asked for the drag of the session tool to be fixed ...
- r58-0089 — library/journal/2026-12-03/r58.jsonl — The owner approved building the session tool for macOS on ...
- r58-0091 — library/journal/2026-12-04/r58.jsonl — The owner ruled that a report to him gives the full picture ...
- r58-0097 — library/journal/2026-12-04/r58.jsonl — The owner will not have the Rust migration's build folders ...
- r58-0098 — library/journal/2026-12-04/r58.jsonl — The owner rejected the kit system hypothesis of 2026-12-01 as ...
- r58-0099 — library/journal/2026-12-04/r58.jsonl — The owner ruled that a simulation or a count of past jobs is ...
- r58-0102 — library/journal/2026-11-25/r58.jsonl — Three lean Sonnet readers on 2026-11-25, each classing one ...
- r58-0104 — library/journal/2026-11-25/r58.jsonl — Moves 5 and 6 of the repository tidy-up, 2026-11-25. PR 4 ...
- r58-0105 — library/journal/2026-11-25/r58.jsonl — The harness kit for a second person was built on 2026-11-25 ...
- r58-0108 — library/journal/2026-11-25/r58.jsonl — The harness kit after the job of 2026-11-25 (commits 9b348436 ...
- r58-0109 — library/journal/2026-11-25/r58.jsonl — One passing hook call on this PC (Windows 11, Ryzen 9 7900X), ...
- r58-0110 — library/journal/2026-11-25/r58.jsonl — Token costs of the harness kit job of 2026-11-25, as the ...
- r58-0111 — library/journal/2026-11-25/r58.jsonl — The one adversarial review of the harness kit (2026-11-25, ...
- r58-0112 — library/journal/2026-11-25/r58.jsonl — The harness kit after the Rust-only round of 2026-11-25 ...
- r58-0114 — library/journal/2026-12-04/r58.jsonl — Docker's engine pipe was missing while its processes ran ...
- r58-0116 — library/journal/2026-12-04/r58.jsonl — The research run's scripts ...
- r58-0117 — library/journal/2026-12-04/r58.jsonl — The app refuses a helper's Write of a file named exactly ...
- r58-0119 — library/journal/2026-12-04/r58.jsonl — Library fix of 2026-12-04, counted from transcripts per ...
- r58-0200 — library/journal/2026-12-02/r58.jsonl — The session tree's pipeline step is done (2026-12-02); ...
- r58-0500 — library/journal/2026-11-25/r58.jsonl — Left open by the harness kit job of 2026-11-25, each for the ...
- r58-0600 — library/journal/2026-11-25/r58.jsonl — The research run of 2026-11-23 (about 1.5 B tokens, 19 ...
- r58-0602 — library/journal/2026-11-25/r58.jsonl — In the harness kit job of 2026-11-25 the owner's instruction ...
- r58-0603 — library/journal/2026-12-02/r58.jsonl — The B+ tree work drifted from the owner's purpose. His idea ...
- r58-0604 — library/journal/2026-12-04/r58.jsonl — On 2026-12-01, freeing disk space, a wildcard rm in the Topaz ...
- r58-0605 — library/journal/2026-12-04/r58.jsonl — The blind review was started in the same message as the usage ...
- r58-0606 — library/journal/2026-12-04/r58.jsonl — Progress lines were written with times from an estimate ...
- r58-0800 — library/journal/2026-12-04/r58.jsonl — r57-0099 changes only the cap figure of the improvement round ...
- r58-0801 — library/journal/2026-12-04/r58.jsonl — r58-0001 changes only the 500 K line of r57-0098: a Fable ...
- r58-0802 — library/journal/2026-12-04/r58.jsonl — r58-0010 raises only the cap figure of r58-0004 (20 M to 50 ...
- r58-0803 — library/journal/2026-12-04/r58.jsonl — r58-0064 raises the B+ tree design step's cap from 14 M to 23 ...
- t1-0114 — library/journal/2026-11-19/t1.jsonl — The research tree has never run: the thirteen fixes, the ...
- t7-0100 — library/journal/2026-11-23/t7.jsonl — Done claims that reached a later gate or refuter were ...
- t7-0101 — library/journal/2026-11-23/t7.jsonl — The narrow L11 rule (accept done only with a passing executed ...
- t7-0102 — library/journal/2026-11-23/t7.jsonl — Of 183 DONE reports of helpers that edited a non-markdown ...
- t7-0103 — library/journal/2026-11-23/t7.jsonl — The 7 contradicted unit results of the tree build were caught ...
- t7-0104 — library/journal/2026-11-23/t7.jsonl — Claude Code's edit diagnostics never ran on this PC: 0 ...
- t7-0105 — library/journal/2026-11-23/t7.jsonl — The clinic's own ruff 0.13.3 and mypy 1.19.1 strict, run per ...
- t7-0108 — library/journal/2026-11-23/t7.jsonl — On 37 paired clinic cases (17 overstated, 20 accurate ...
- t7-0111 — library/journal/2026-11-23/t7.jsonl — Cache lapses rewrote 151.5 M of 927.4 M fresh tokens (16.3 %; ...
- t7-0112 — library/journal/2026-11-23/t7.jsonl — Prefix breaks inside a stream (cache lost with no first call, ...
- t7-0114 — library/journal/2026-11-23/t7.jsonl — On assumed meter weights (fresh and 5-minute write 1, cached ...
- t7-0115 — library/journal/2026-11-23/t7.jsonl — Helpers that start within 300 s of a sibling (same parent, ...
- t7-0116 — library/journal/2026-11-23/t7.jsonl — Over 1,071 transcripts of the four projects (sessions and ...
- t7-0118 — library/journal/2026-11-23/t7.jsonl — The skill listing (6-10 K tokens) loads in 1,029 transcripts ...
- t7-0119 — library/journal/2026-11-23/t7.jsonl — By a chars-per-token fit (3.28, about +-20 % per component), ...
- t7-0120 — library/journal/2026-11-23/t7.jsonl — Of 35,569 file-content reads in 3,339 windows of the four ...
- t7-0121 — library/journal/2026-11-23/t7.jsonl — Reads made stale by an edit the window could not see (a ...
- t7-0122 — library/journal/2026-11-23/t7.jsonl — Dropping stale reads from the window at the edit would save ...
- t7-0123 — library/journal/2026-11-23/t7.jsonl — In-window re-fetch of identical content is 18 of 35,569 ...
- t7-0124 — library/journal/2026-11-23/t7.jsonl — Reads not followed by an own edit of the same file in the ...
- t7-0125 — library/journal/2026-11-23/t7.jsonl — In 57 blind-judged pairs of a later helper against its ...
- t7-0126 — library/journal/2026-11-23/t7.jsonl — The library was consulted 486 times in this repository's and ...
- t7-0130 — library/journal/2026-11-23/t7.jsonl — Top session 7 (Fable, kind orchestrate-deep) ran the seven ...
- t7-0400 — library/journal/2026-11-23/t7.jsonl — On the meter (fresh plus 1 % of cache reads) a lean prefix of ...
- t7-0401 — library/journal/2026-11-23/t7.jsonl — Across replays L11, L8 and L6 the recorded defects and ...
- t7-0501 — library/journal/2026-11-23/t7.jsonl — Before an L25 pilot on helper waits, two measures with no ...
- t7-0602 — library/journal/2026-11-23/t7.jsonl — replay-L6's plan gave building its cases no cost: three ...
- t7-0603 — library/journal/2026-11-23/t7.jsonl — The app allows 20 helpers at once in one session, helpers of ...
- t7-0604 — library/journal/2026-11-23/t7.jsonl — replay-L6 returned to its parent once without being asked, ...
- t7-0605 — library/journal/2026-11-23/t7.jsonl — Telling a cache lapse from a prefix break by the gap between ...
- t7-0606 — library/journal/2026-11-23/t7.jsonl — Two replays (replay-L2, replay-L38) listed only ...
- t7-0607 — library/journal/2026-11-23/t7.jsonl — Three records were appended to the journal under ids already ...
- t7-0608 — library/journal/2026-11-23/t7.jsonl — Top session 7 worked on to 337.6 K of context although its ...
- t7-0800 — library/journal/2026-11-23/t7.jsonl — On the owner's word (r57-0055) the three void duplicate-id ...
- t7-0801 — library/journal/2026-11-23/t7.jsonl — To let the commit check pass, the field "note" of two records ...
- t8-0100 — library/journal/2026-11-24/t8.jsonl — Count gate, helper silence: over the 314 helpers of this ...
- t8-0101 — library/journal/2026-11-24/t8.jsonl — A finished helper's transcript is last written at most 0.097 ...
- t8-0102 — library/journal/2026-11-24/t8.jsonl — From PreToolUse (the plan gate's allow) to the Agent call's ...
- t8-0103 — library/journal/2026-11-24/t8.jsonl — count-gate.mjs's lock hold (one count of a 172-helper session ...
- t8-0104 — library/journal/2026-11-24/t8.jsonl — tools/journal.mjs holds journal-seal.lock for its whole run; ...
- t8-0105 — library/journal/2026-11-24/t8.jsonl — The app writes an api-request line each time it sends a ...
- t8-0106 — library/journal/2026-11-24/t8.jsonl — Context growth per call of this project's Opus helpers with ...
- t8-0107 — library/journal/2026-11-24/t8.jsonl — Window ceiling hook `.claude/hooks/window-ceiling.mjs` ...
- t8-0108 — library/journal/2026-11-24/t8.jsonl — Count gate `.claude/hooks/count-gate.mjs` (PreToolUse on ...
- t8-0109 — library/journal/2026-11-24/t8.jsonl — The app's limit on helpers at once counts the helpers between ...
- t8-0110 — library/journal/2026-11-24/t8.jsonl — Fan-out gate `.claude/hooks/fanout-gate.mjs` (PreToolUse on ...
- t8-0111 — library/journal/2026-11-24/t8.jsonl — The fan-out gate's token count, taken the way r57-0170 ...
- t8-0112 — library/journal/2026-11-24/t8.jsonl — Owner-report hook `.claude/hooks/owner-report.mjs` (built ...
- t8-0113 — library/journal/2026-11-24/t8.jsonl — Journal tool `tools/journal.mjs` with its rules ...
- t8-0114 — library/journal/2026-11-24/t8.jsonl — A hook can read the context size: its input never carries it ...
- t8-0115 — library/journal/2026-11-24/t8.jsonl — A hook added to `.claude/settings.json` in the same message ...
- t8-0116 — library/journal/2026-11-24/t8.jsonl — The blind review of the seven enforcement pieces found 4 ...
- t8-0117 — library/journal/2026-11-24/t8.jsonl — Cost of making the method enforced (top session 8, ...
- t8-0500 — library/journal/2026-11-24/t8.jsonl — Thirteen non-breaking points of the blind review are not ...
- t8-0501 — library/journal/2026-11-24/t8.jsonl — Still written rules only, from ...
- t9-0100 — library/journal/2026-11-24/t9.jsonl — The project setting skillListingMaxDescChars 1 (added to ...
- t9-0101 — library/journal/2026-11-24/t9.jsonl — Lean helper definitions (.claude/agents/lean-<kind>.md, tools ...
- t9-0102 — library/journal/2026-11-24/t9.jsonl — In the replay transcripts 296 helper cache lapses (5-10 min ...
- w1-0100 — library/journal/2026-11-19/w1.jsonl — For harness builds the several-writers part of the rule is ...
- wk1-0001 — library/journal/2026-12-02/wk1.jsonl — The owner approved copying nine published skill texts for the ...
- x08-0145 — library/journal/2026-11-18/x08.jsonl — Of the 12 fixflow-* agent definitions, the model pins are ...
- x13-0108 — library/journal/2026-11-18/x13.jsonl — A PreToolUse hook refused (decision deny) a helper started ...
- x13-0500 — library/journal/2026-11-18/x13.jsonl — Not tested: a hook that times out or crashes.
- x13-0501 — library/journal/2026-11-18/x13.jsonl — Not tested: a hook on a session that was compacted or resumed.
- x13-0502 — library/journal/2026-11-18/x13.jsonl — Not tested: the Edit tool under hooks.
- x13-0503 — library/journal/2026-11-18/x13.jsonl — Not tested: writes done through shell commands under hooks.
- x13-0504 — library/journal/2026-11-18/x13.jsonl — Not tested: what a hook sees for the session tools.

Cited tokens that look like ids but were not found as journal records: build-2026 and kit-2026 (fragments of file names), r57-0193 and r57-0535 (taken from a reader note of board lines; not found in library/journal by this pass).
