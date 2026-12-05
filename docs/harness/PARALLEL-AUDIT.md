# Parallelisation and token audit: harness-engineering parts not installed in My Driver

Deliverable of the `analyse: parallel-audit` session, 2026-12-05. Nothing was installed, staged, built or run. HE = `C:\Users\User\Documents\projects\harness-engineering`. INV = `docs\scout\harness-inventory.md`. PT = `docs\plan\product-timeline.md`. Reader fact files (each fact cited `path:line — quote`): `.harness\units\pa-hooks-a.md`, `pa-hooks-b.md`, `pa-parallel.md`, `pa-parallel-research.md`, `pa-rustkit.md`, `pa-lanes-agents.md`, `pa-inventory.md`, `pa-wave.md`. Where this file says "checked", the lead session read the cited lines itself.

## 0. The answer in five lines

1. The parallelisation work is real, and part of it ran live. HE's Rust move (2026-11-30 to 12-02) landed 196 times through `kit-unit` (HE `.harness\landings.jsonl`, 196 lines, checked). 89 of 112 units reached a passing landing, with a median of 16.9 minutes from start to landing and up to 21 units at once (lb7-0117, measured). 45 pieces landed in about 2.5 hours (HE `research-tree\build\RUST-REVIEW-2026-12-01.md:11`, checked).
2. That machinery (`kit-unit`, `kit-queue`, `unit-gate`, `floor-gate`, `lean-build`) is for **code built by parallel writers**. HE's own summary says so: "Parallel work saves time, not tokens … Several writers do not help research. Every reader writes its own file, so the method saves nothing there" (`harness-kit\parallel\SPEEDUPS.md:385-386`).
3. Wave 1 is 18 document-only sessions started together, and that is already the plan (PT:146). The measured figures show no uninstalled HE component that would shorten it or cut its tokens materially (§4).
4. The scout and setup were right to leave out most of the 13 hooks: 8 are tied to HE's owner, record book, migration or research method. They were wrong in two places. They called fanout-gate "heavy edits", but it ports with path and data changes only (§2, D1). And they rated `kit-unit` and the Rust-move gates on stale or understated evidence, though without changing a rating (§2).
5. No component is "install now". Every PROVEN candidate sits behind a decision only the user can change: C6, C12, C14, C2, or the open Rust-kit question. Recommended: install the Rust-build set on the user's word **before the first parallel Rust build wave**, not before wave 1 (§5, §6).

## 1. Components not installed (one row each)

Ratings: HE = HE's own status words; INV = the scout inventory. Evidence: **live** (ran in real sessions, with a log or record), **tests** (only its tests), **design** (never run). Port: **P/D** = path constants and data files only (C5); **L** = a logic change (new code, which needs the user's word under KR K18 and C12). Port cost basis: copying and editing a small file plus its test costs 0.2-1.1 M (r58-0104 small script 0.20 M; r57-0173 build reader/runner 0.4-1.1 M), and a live check session costs about 1.4 M (hc1-0110 run). These are role medians, not measurements of these ports.

### 1a. The 13 hooks

| Hook | What it does | Gain (figure, record) | Evidence | HE / INV (agree?) | Depends on | Port | Cost | Risk | Recommendation |
|---|---|---|---|---|---|---|---|---|---|
| fanout-gate | Before every `Agent`/`Task` start it refuses a start that lacks `token limit N (expected E, basis <id>)` with a measured/observed basis. It also refuses if spent tokens (counted from transcripts, once per message id) + running helpers' unused limits + the new limit would pass the `Cap` in the session's state file, or if `get_usage` was not read in an earlier message less than 26.25 minutes old (`fanout-gate.mjs:1-40`, checked) | No gain measured (`harness-kit\RESULTS.md:79-81`). It prevents recorded failures: r57-0614 (108.5 M against a 106 M cap) and r57-0615 (review started in the same message as the reading) | **live**: 1,251 log lines, 382 deny / 869 allow, 2026-11-23 to 12-04 (pa-hooks-a B6); t8-0110 observed | HE "Works in use, no gain measured" (`harness-kit\README.md:251`) / INV PROVEN, "needs edits (heavy)" (INV:94, 265). Rating agrees; port size does not (§2.1) | `library\journal\*.jsonl` lines `{"id","kind","status"}` (`fanout-gate.mjs` journalStatus); state dir `research-tree\build` (stateFile); `get_usage` tool; count-gate log (installed); transcripts. Does **not** match `start_session`, so it never gates the orchestrator's session starts (header "child sessions (start_session is not matched)") | **P/D**: two path constants → `.harness`, plus a `.harness\journal\basis.jsonl` data file built from BJ's records. Version must be chosen: HE HEAD or the uncommitted working copy (C4) | ~1 M port + ~1.4 M live check | Friction: 382 of 1,251 refused, 61 for a meter read before the last wave. Fails open on its own error. Overlaps the S1 counter (C20) | **User's word** (reverses C6; new hook, C12). Default: with the Rust-build set (§5 batch B). Little use in wave 1 (§4) |
| unit-gate | Holds a parallel build's builders to their units: one helper per unit, the right kind and model, needs landed; writes only inside the unit's own copy; the landing branch moves only through `kit-unit land`; a finished helper is never revived (`unit-gate.mjs:1-5, 45-70`) | No gain measured | **live**: 772 log lines; 121 deny (U3 writes outside the copy 69, U1 39), 373 allow, 277 starts of Rust-move units (pa-hooks-b) | HE none / INV PROVEN, "planted checks only" (INV:388). Rating agrees; evidence understated (§2.4) | `builds.json`, `research-tree\build\rust-plan\`, `RUST-TOP-STATE.md`, `.harness\kit.json`, `.harness\landings.jsonl` (kit-unit), app helper files | **P/D**: path constants (`RUST_WS`, `DEFAULT_COPIES` `C:/rust-work/units`, plan and state paths), a new `builds.json` entry, skill-name constants (`rust-best-practices`, `tauri-*` → this project's six skills: names) | ~1 M + check | Refuses every start of a held session if `builds.json` is unreadable (INV:396-399) | **User's word** (C12), with kit-unit, before the first parallel Rust build |
| floor-gate | Stop hook: the top session may not end its turn while a unit is ready and a slot is free; at most 8 blocks in a row (`floor-gate.mjs:1-3`) | Keeps parallel slots full: the only hook aimed at wall-clock. No gain measured | **live**: 435 lines, 28 blocks, e.g. `ready:["A-picture"], running 7, limit 20` (pa-hooks-b) | HE none / INV PROVEN, "planted checks only" (INV:376). Agrees; evidence understated | count-gate (installed), `builds.json`, landings, unit-gate log | **P/D** as unit-gate | ~0.8 M + check | A wrong `builds.json` keeps the top session working | **User's word**, with unit-gate |
| plan-gate | Admission control for HE's research-tree build: each start matches its `plan.json` row (kind, model), its dependencies are done, there is one helper per unit and role, and a batch stays within its width (`plan-gate.mjs:1-27`) | No gain measured | **live**: 5,050 lines, 3 deny, 999 starts (2026-11-19 on) | HE "not a kit part" (COVERAGE.md:84) / INV PROVEN; agree | `research-tree\build\plan.json`, `STATE.md`, git `refs/heads/build`, `.claude\worktrees` | **L**: unit-id regex `ID_FORMS` is plan-v1 code; stale-lock defect ld6-0129 (INV:324) | n/a | Superseded in HE's own Rust move by unit-gate | **Leave out**. unit-gate covers the same ground for a Rust build; does not see session starts |
| record-guard | Archived evidence never changed; journal append-only; every `AskUserQuestion` must start `approve:`/`cap:`/`fact:` | None for speed or tokens | live (427 lines, 390 deny, mostly self-tests) | INV PROVEN; agree | migration manifests, library journal | **L** (the AskUserQuestion clause would be active, INSTALL-RECORD:65-67) | n/a | — | **Leave out** (C7 stands; not a parallel or token part) |
| library-start | SessionStart: injects the record-book index (≤ 9,000 characters) | Adds up to ~2.2 K tokens per start (9,000 characters / 4): a cost | live (515 fires) | INV PROVEN; agree | `library\INDEX.md` (not in this project) | **L** (no library) | n/a | — | **Leave out** (C8) |
| migration-gate | HE's Rust-migration rules: context, floors, commit gate, routes, failure modes | None measured; FM-06 rule KNOWN-BAD (stopped sound builders, r58-0044) | live (269 deny) | INV PROVEN, FM-06 KNOWN-BAD; agree | `docs/program/monitor/round9`, branches `bilal/*`, `C:/rust-work` | **L** (rewrite) | n/a | — | **Leave out**. Its FM-05 idea (refuse `git stash`, `reset --hard`, `clean` in a shared tree) is worth a written rule for the Rust phase |
| owner-guard | Two-person repository guard (OWNERS.json) | None | live (3 deny) | INV PROVEN, "do not port unless several people share the repo"; agree | OWNERS.json, `gh` | n/a | n/a | — | **Leave out** (one person) |
| owner-report | Text that reaches the owner: no record ids or paths; Stop hook | None | live (699 deny) | INV PROVEN, project-specific; agree | journal and unit names | **L** | n/a | — | **Leave out** (not speed or tokens; C19 puts user text with the orchestrator) |
| design-gate | Design skills loaded before a picture is shown | None | live (14 deny, pa-hooks-b) | INV UNPROVEN (§2.5) | `~/.claude/skills`, design-skills.json | P/D | n/a | — | **Leave out** (UI parked, decision 8) |
| hypothesis-gate | HE research-method form for hypothesis files | None | tests; no log | INV UNPROVEN; agree | HE learning files | **L** | n/a | — | **Leave out** |
| got-reminder | Graph-of-thoughts reminder on a user prompt | None | tests only | INV UNPROVEN; agree | none | P/D | n/a | — | **Leave out** (HE owner's method) |
| journal-watch | Catches journal writes record-guard cannot read | None | tests only (t8-0113 "not seen live") | INV UNPROVEN; agree | library journal | **L** | n/a | — | **Leave out** |

### 1b. Kit programs (`harness-kit\rust\crates\`), all Rust

The JavaScript for kit-unit, kit-check, kit-queue, kit-tokens, kit-setup and kit-start was removed in HE commit 19d85582 (pa-rustkit). The five hook ports (kit-window-ceiling, -tier-hook, -count-gate, -creep-gate, -fanout-gate) still have their JS originals.

| Program | What it does | Gain (figure, record) | Evidence | HE / INV (agree?) | Depends on | Port | Cost | Risk | Recommendation |
|---|---|---|---|---|---|---|---|---|---|
| kit-unit | Several writers: each unit in its own git worktree and branch `u/<name>`; landed one at a time with `--no-ff` through the project's check; a failing landing is undone (`kit-unit/src/main.rs:1-32`) | Rust move: 89 of 112 units landed, median 16.9 min per unit, up to 21 at once (lb7-0117); 45 pieces in ~2.5 h (RUST-REVIEW:11); 196 landings, a check failure is undone (HE `.harness\landings.jsonl`, checked). Earlier JS method: 7 writers at once instead of 3 (r57-0128, a count), "at most about 1 hour" of 6.5 h (SPEEDUPS.md:84, estimate). Cost: "coordination and rules cost about as much as the building" (INV:542 quoting RUST-REVIEW) | **live** (called by HE `research-tree\build\tools\lander.mjs:66` `exe('kit-unit')`, checked) | HE "never used for real" (`README.md:252`, stale, §2.3) / INV PROVEN; INV right | git worktrees, kit-queue, `.harness\kit.json` (`landing_branch`, `copies_dir` outside OneDrive, `check_all`), a landing check script | **P/D** if the prebuilt `kit-unit.exe` (2026-11-30) is copied, or a Rust build (`cargo build --release --locked --offline`, toolchain 1.100). A cargo `check_all` needs a landing-check script for this project: **L**, new code (INV:615 "write a new project's own check … do not reuse lander.mjs") | ~1 M copy + kit.json; ~1-2 M landing script; ~1.4 M live check | It **commits** (merges on a local `build` branch), which conflicts with C2. No verb removes landed copies (lc1-0501). Target folder 16 GB (lb7-0119) | **User's word** (the Rust-kit question and C2), before the first parallel Rust build wave |
| kit-queue | One queue of N slots for heavy commands; timeout ends the whole process tree (`kit-queue/src/main.rs:1-22`) | Node tests, 4 at once: each 1.06-1.15 times its time alone (r57-0159); 177 min of waiting in 780 commands at 2 slots (r57-0127). Both figures come from the JS `lane.mjs`. Cargo: 889 queued runs, at most 2 gated cargo builders at once against 7 planned (lb7-0119) | **live** via `lander.mjs:27` `exe('kit-queue')` (checked) | HE "never used for real" (stale) / INV PROVEN; agree on use; the measured gain is the JS lane's (§2.2) | processor count, `.harness\lane*` | **P/D** (binary + capacity); slots set by measure, not copied | in kit-unit's cost | Slot count is per machine; above 4 not measured | **User's word**, with kit-unit |
| kit-check | Test files side by side through the queue; slow files cut into shards; `--measure` times 1/2/4/8 at once | Node suite 596 s → 120.4 s, 5.0x (r57-0159, r57-0103) | tests (parallel.test.mjs P5-P6) | HE "trial" (COVERAGE.md:35) / INV UNPROVEN; agree | kit-queue, kit.json, a file-based test runner | P/D (binary) | — | `cargo test` is per crate, not per file; "cargo form NO-EVIDENCE" (INV:568) | **Leave out**. Measuring it on cargo would be an experiment |
| kit-tokens | Per-helper token cost from transcripts; can write `own-NNNN` basis records | none measured | tests only | INV UNPROVEN; agree | transcripts, `.harness\basis.json` | P/D | — | Overlaps the S1 counter (C20 settled) | **Leave out** |
| kit-window-ceiling, kit-tier-hook, kit-count-gate, kit-creep-gate, kit-fanout-gate | Rust ports of the JS hooks | 2.8-6.8 times faster per call, about 35-40 ms saved per tool call (r58-0109); milliseconds, not tokens | tests and replay differentials (r58-0111); "no live Claude Code session has run on the kit's wired programs" (INV:450) | HE "never used for real" / INV UNPROVEN; agree | Rust build, the HE clone path | P/D | — | — | **Leave out** (the user excluded Rust hooks) |
| kit-start | SessionStart: injects `RULES.md` (≤ 9,000 characters) and state-file names | none | tests only | INV UNPROVEN; agree | HE clone | P/D | — | Adds context per start | **Leave out** (CLAUDE.md does this; C8) |
| kit-setup | Builds the kit and writes `settings.local.json` that points into the HE clone | none | tests only; never on a second machine | INV UNPROVEN; agree | cargo, the HE clone | n/a | — | Writes settings (conflicts with C3); the project path has spaces (INV:550) | **Leave out** |
| kit-core | Library shared by the programs | — | tests | INV UNPROVEN | — | — | — | — | Comes with any program built from source |

### 1c. The seven other lean agents (`.claude\agents\lean-*.md`, 8 lines each)

| Agent | What it does | Gain | Evidence | HE / INV | Port | Recommendation |
|---|---|---|---|---|---|---|
| lean-build | Sonnet; Read, Grep, Glob, Bash, Write, Edit; "Change only the files the brief names" | The lean form cut a first call from 57,133 to 13,564 tokens, -76 % (t9-0101). That was measured on **lean-read**, one start; no whole-session saving measured | **live use**: HE Rust move ran builders as lean-build (`research-tree\build\RUST-RUN.md:158` "All 20 running (lean-build …)"; 138 mentions in state files) | HE "five tools only; saving not measured" / INV UNPROVEN (§2.6) | P/D (copy) | **User's word** (C14), for the Rust build waves |
| lean-run | Sonnet; runs commands, reports exit codes | as above, unmeasured | named 9 times in HE state files | INV UNPROVEN | P/D | **User's word** (C14), with lean-build |
| lean-analyse, lean-refute | pin `opus` | unmeasured | 9 / 7 mentions | INV UNPROVEN | P/D | **Leave out**. Analyse and refute run as sessions here, and their helpers run on Sonnet (A4) |
| lean-collect, lean-locate, lean-extract | web collect; locate; fixed-schema extract | unmeasured | plans only; lean-locate lists no Write but its body says to write (`lean-locate.md:4` vs `:8`) | INV UNPROVEN; agree | P/D | **Leave out** (C14 interim rule covers them) |

### 1d. Lanes, landing, command queue and other HE parts

| Part | What it is | Evidence | HE / INV | Recommendation |
|---|---|---|---|---|
| `research-tree\tools\lane.mjs` (JS queue) | Predecessor of kit-queue; 780 commands, 2,994 log lines (2026-11-16 to 11-24) | live; design faults recorded | INV KNOWN-BAD (INV:903); agree | **Leave out**; kit-queue replaces it |
| `research-tree\tools\land.mjs` (JS landing) | Predecessor of kit-unit; 32 landings (exit 0 ×27, 1 ×3, 2 ×2) | live; open faults ld7-0617 (landed on top of a failing merge), ld7-0616 (crash exit 1 equals "tests failed") | INV not rated on its own; named as kit-unit's JS original | **Leave out**. If the user rules out all Rust, this is the only JS landing route, and it is not PROVEN |
| `research-tree\build\tools\lander.mjs` | The Rust move's landing check: clippy `-D warnings` and `cargo test` of the crates a merge touched, through `kit-queue lane-cargo` | live | INV PROVEN, "do not reuse; write a new project's own check" (INV:615-617); agree | Model for this project's own check (kit-unit row) |
| `recorder.ps1`, `av-watch.ps1`, `coordinator\` scripts | Machine logger and governor; antivirus watcher for one PC; one-off build scripts with hard-coded temp paths | logs from 11-17 | recorder governor KNOWN-BAD; others not rated | **Leave out** |
| `harness-kit\parallel\DECISION-RULE-v2.md`, `research\` (BUILD-IN and six reports), `harness-kit-v2\` | Width and pacing rule; build-in plan; v2 job design | "still a hypothesis. Nothing in it was run, measured or tuned" (DR:3); "Status: design only. Nothing here was built, run or measured" (BUILD-IN.md:3); "Nothing here is built. Nothing was run, simulated or tested" (ARCHITECTURE.md:6-7) | INV UNPROVEN; agree | **Leave out** (no experimentation) |
| `tools\journal.mjs`, board, lookup, check-commit, check-record, promote, git hooks | HE's record book and commit checks | live (journal) | INV PROVEN, "only with the whole library" | **Leave out** (record book not adopted) |
| `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` | Raises the app's 20-helper limit | 26 of 26 refusals came at 20 running (t8-0109); a higher value never tried | INV PROVEN as a platform fact | **Leave out** (raising it is untested; no wave plans more than 20 helpers in one session) |

## 2. Disagreements between the scout inventory and the evidence

1. **fanout-gate's port is not "heavy edits".** INV:94 says "needs edits (heavy)", and the timeline turned that into C6, "heavy edits are new code (an experiment)" (`session-timeline.md:82`). The code (checked) reads the journal by walking one directory, `resolve(ROOT, 'library', 'journal')`, for lines matching `{"id":"…","kind":"…","status":"…"}`. It finds the state file in one directory, `resolve(ROOT, 'research-tree', 'build')`. Both are path constants. The basis records are data that can be written in that line form from BJ. `get_usage` exists in the desktop app's session tools. So the port is path plus data, within C5. The inventory's PROVEN rating stands. Two parts are still open: HEAD versus working copy (C4), and "the uncommitted loosening (tests changed, no live record)" (INV:265-268).
2. **kit-queue's measured gain is the JS lane's.** INV rates kit-queue PROVEN, with "benefit: measured for node tests at 4 slots (r57-0159 …)" (INV:522). That figure was measured on `lane.mjs`, which INV rates KNOWN-BAD (INV:903). The inventory itself notes that the cargo log "does not name which binary ran". `lander.mjs:27` calls `exe('kit-queue')` (checked), so kit-queue did run live in the Rust move, and the PROVEN-for-use rating stands. Its gain on cargo runs is unmeasured.
3. **kit-unit: HE's own README is stale, and the inventory is right.** `harness-kit\README.md:252` and RULES K8 say "run only in its tests", and ORCHESTRATION.md §9 copies that as "on trial, run only in its tests; not in this project". HE `.harness\landings.jsonl` holds 196 real landings from 2026-11-30 to 12-02, and `lander.mjs:66` calls `kit-unit` (both checked). INV rates it PROVEN (INV:542). The orchestration document's §9 wording should be corrected by its owner; this session does not edit it.
4. **unit-gate and floor-gate ran in real use, not only in planted checks.** INV:376 and 388 say "live firing seen only in planted checks". HE logs show 277 unit-gate starts and 121 refusals of Rust-move builders, and floor-gate blocks naming real units (pa-hooks-b). Whether a refusal caught a real fault is not recorded. The rating (PROVEN) is unchanged.
5. **design-gate refused live.** INV:336 says UNPROVEN, "names no live refusal". HE's log has 14 refusals, including a real `SendUserFile` in session 42b26166 (pa-hooks-b). By INV's own rule that is live use. It does not matter here (UI parked).
6. **lean-build was used live.** INV:664 says "no record of their individual use". HE's Rust-move state files start builders as `lean-build` (RUST-RUN.md:158; RUST-TOP-STATE.md:1055). Use is live, the saving is unmeasured, and for lean-build the rating should read "used live, saving unmeasured".
7. **A citation in ORCHESTRATION.md §3.** It cites r57-0155 for the lean-helper rule (L92). Record r57-0155 is about FixFlow skill and agent load (32,317 characters), not lean helpers (pa-lanes-agents Part A). The lean-helper figure is t9-0101. This is for the document's owner.
8. **Where the inventory was right to leave things out:** record-guard, library-start, migration-gate, owner-guard, owner-report, plan-gate, hypothesis-gate, got-reminder, journal-watch, the journal and library tools, the JS lane and governor, the five Rust hook ports, kit-setup, kit-start, kit-tokens, kit-check, DECISION-RULE-v2, the parallel research, and harness-kit-v2. Each is tied to HE's owner, record book or research method, was never run, or is a Rust port of a JS hook the user excluded. The install record gives only the blanket reason "every other hook" (INSTALL-RECORD.md:117), but the per-hook reasons are in `session-timeline.md:275`.

## 3. Token and speed measures that are not hooks

| Measure | Figure (record) | In My Driver |
|---|---|---|
| `skillListingMaxDescChars: 1` | first call 57,133 → 50,846 (t9-0100, n=1) | **applied** (settings.json:53) |
| Plugin, connector and MCP pruning | estimate ~22 K per session, chars/4 (context-pruning.md:9) | **applied** (5 plugins off, 41 `deniedMcpServers`, 25 denies); plugin ids unconfirmed (context-pruning.md:196) |
| `autoCompactWindow` 400000 for Opus | basis r57-0107 | **applied** in user settings (INSTALL-RECORD.md:84) |
| Lean helper type (lean-read) | -76 % first call (t9-0101, n=1) | **applied** for read; the other seven are not (§1c) |
| Readers started together, each on its own file | 5 readers, 767 K, 4 min (r57-0115, n=1) | **applied** (ORCHESTRATION §4) |
| Hand-over line 247-273 K | r57-0171 | **applied** (window-ceiling) |
| Shell calls under 240 s, background plus log | 296 cache lapses, 46.2 M (t9-0102); fix "never piloted" | **written rule**, unenforced |
| One-command job done in the session (helper fixed load 56-60 K) | hc1-0104 | **written rule** |
| Short briefs pointing at sections | briefs filled windows to 200-270 K (r57-0184) | **applied** (template) |
| Token counting from transcripts | r58-0102 rule | **applied** via S1 counter (C20) |
| `CLAUDE_CODE_FORK_SUBAGENT=0` | "probed once, no gain" (r57-0158: polling cost 1.30 M) | **not applied**; UNPROVEN; leave (C13) |
| `skillOverrides` and `Agent(fixflow-*)` denies | ~8,000 tokens per session in HE (r57-0155) | **not applicable** (no FixFlow content here) |
| Test files side by side and sharded | 596 → 120.4 s (r57-0159) | not applied; code only; cargo unmeasured |
| Heavy-command queue of at most 4 slots | r57-0159 | written rule (ORCHESTRATION L102); no queue installed; code only |
| Testing policy (5 suite runs instead of 17) | designed (r57-0417) | not applied; design |
| Router (effort first, then a cheaper helper) | 1-5 %, designed (SPEEDUPS.md:30) | not applied; design |
| DECISION-RULE-v2 widths and pacing | hypothesis (DR:3) | not applied; design |
| Cache keep-alive, lean prefix | UNPROVEN (INV:951) | not applied |
| Drop stale reads; shared library of earlier results | KNOWN-BAD (INV:955, 959) | not applied, correctly |

## 4. What changes the coming product wave

**Wave 1** (PT §7.6): 18 sessions started at once, 16 of them Opus learn-first sessions, all writing documents only. The learning steps start no helpers. Each step 3 starts one Sonnet `lean-read` helper. Reviewers start none. P08 starts one Sonnet `build:` helper. Expected 301.5 M for the phase; wave 1 holds 109.4 M of limits (pa-wave).

- **Wall-clock.** Everything that can start together already does (PT:146). The time limit on wave 1 is the app's cap on concurrent *sessions* ("not recorded here", PT:312). Nothing in HE measures or raises that cap: count-gate and `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` concern helpers inside a session. kit-unit, kit-queue, kit-check, unit-gate and floor-gate serve parallel code writers and a test suite, and wave 1 has neither. SPEEDUPS.md:386: "Several writers do not help research". **Change from installing any uninstalled part: none measured.**
- **Tokens.** 97 % of tokens are re-reads of a window already there (t1-0108). Tokens follow window size × calls, which the installed window-ceiling, pruning and lean-read already act on. Of the uninstalled parts:
  - lean-build would affect only P08's one helper. The measured saving is ~43.6 K per call on a first call (t9-0101, lean-read); the whole-session figure is unmeasured.
  - fanout-gate saves no tokens. In wave 1 it would gate only about 17 helper starts, and never the orchestrator's 18 session starts.
  - The phase cap is applied by the orchestrator with the S1 counter (C20), which fanout-gate does not replace.
  - **Change: below 0.1 % of 301.5 M by the measured figures.**
- **The 16 learn-first sessions** are single Opus sessions that do not use helpers. No HE part acts on them beyond what is installed: window-ceiling (stop line ~190 K, PT:136), the one-hour session cache (PT:159) and pruning.
- **Parts that matter only once Rust code is built in parallel:**
  - kit-unit and kit-queue, with a project landing check: measured live as 45 pieces in ~2.5 h and up to 21 units at once.
  - unit-gate (writes kept inside a unit's copy: 69 refusals in HE) and floor-gate (slots kept full).
  - lean-build and lean-run.
  - fanout-gate, for many helper starts per session.
  - Measured cautions for that phase:
    - "coordination and rules cost about as much as the building" (RUST-REVIEW via INV:542)
    - at most 2 gated cargo builders ran at once against 7 planned
    - one target folder took 16 GB
    - full release builds took 2-4 min each
    - incremental builds took 25-30 s (lb7-0119)

## 5. Install order

**Install now: nothing.** Every PROVEN candidate needs a user decision first (§6). Wave 1 does not wait on any of them (§4).

**Batch B, the Rust-build set, ported together before the first parallel Rust build wave**, on the user's word (D1-D5). One `build` session on Sonnet, high effort, writes everything under `docs\plan\staged\` with a merge note (C3). Then the orchestrator places it, and a fresh `run (judged)` session checks it live.

| Order | Part | Port | Expected / limit (basis) | Live check after placement |
|---|---|---|---|---|
| 1 | kit-unit + kit-queue (prebuilt .exe copied, or built `--offline --locked`) and `.harness\kit.json` (cargo `check_all`, `copies_dir` outside OneDrive, slots from the machine's processor count) | P/D | 1.0 / 1.6 M (r57-0173 runner) | Start two throwaway units on different files: both land in order. A unit whose check fails is undone and the tip is unchanged. Two units on the same lines: the second exits 2. A second `land` while one runs is refused |
| 2 | This project's landing check script (clippy `-D warnings` and `cargo test` of the touched crates, through kit-queue) | L, new code | 1.5 / 2.5 M (r58-0104 small script, ×7 margin for tests) | Shown failing once on a planted clippy lint before it is trusted (ORCHESTRATION §8) |
| 3 | unit-gate + floor-gate + `builds.json` entry | P/D | 1.8 / 3.0 M (2 hooks × r57-0173) | A builder's write outside its copy is refused (U3). A stop with a ready unit and a free slot is blocked once |
| 4 | fanout-gate (version chosen, D2) + `.harness\journal\basis.jsonl` from BJ | P/D | 1.0 / 1.6 M | A start with no basis is refused. A start in the same message as the meter reading is refused. The next message passes |
| 5 | lean-build, lean-run | P/D (copy) | 0.2 / 0.4 M (r58-0104) | One build helper starts as `lean-build` with an explicit model; the tier hook passes it |
| — | Live-check session for all of the above | — | 1.4 / 2.6 M (hc1-0110 run; RT run fence 2.6 M) | — |

**Total: about 6.9 M expected, limits 11.7 M.** One blind review of the install, if wanted, adds a median 10.6 M (r57-0173), limit 15.6 M. Parts 1, 3, 4 and 5 can be written in one session; part 2 needs the Rust workspace layout from P36's ARCHITECTURE.md. Parts 3 and 4 are hooks: they bind from the message after placement, and a new session is needed after wiring (ORCHESTRATION §10).

**Optional batch A, before wave 1:** fanout-gate alone, if the user wants the limit-line and meter rules enforced on helper starts now. About 2.4 M expected (port + check); gain in wave 1 small (§4). Default: no; fold it into batch B.

## 6. Open decisions for the user

| Id | Question | Options | Gates | Default |
|---|---|---|---|---|
| D1 | You said "exclude the rust hooks". Does that also exclude the Rust-only kit **programs**? `kit-unit`, `kit-queue`, `kit-check`, `kit-tokens`, `kit-setup`, `kit-start` and `kit-core` exist only in Rust; their JavaScript was removed in HE commit 19d85582. The five hook ports have JS originals, so they are not in question | (a) exclude all Rust: then no PROVEN landing route exists; `land.mjs`/`lane.mjs` have recorded faults and parallel Rust writers would have no landing machinery; (b) allow the command programs `kit-unit` and `kit-queue` only, copied as built .exe files (hooks stay JS); (c) allow them, built from source offline | Batch B parts 1-2; any parallel Rust writers | (b) |
| D2 | Reverse C6 and port fanout-gate with path and data changes (§2.1)? Which version: HE HEAD or the uncommitted working copy? | (a) port HEAD; (b) port the working copy (ran live to 2026-12-04, its loosening has no live record of its own); (c) keep it out | Enforcement of limit lines, cap and meter on helper starts | (a), in batch B |
| D3 | `kit-unit` makes merge commits on a local `build` branch (nothing is pushed). Allow that under C2? | (a) allow merges on the local `build` branch only, and the user lands `build` to `main`; (b) no commits at all, so no kit-unit | kit-unit | (a) |
| D4 | Install `lean-build` and `lean-run` (C14)? | (a) both, for the Rust waves; (b) keep the interim rule (paste the body into a general helper's brief) | Builder helpers' fixed load | (a) |
| D5 | Wire `unit-gate` and `floor-gate` (new hooks need your word, C12)? | (a) with kit-unit in batch B; (b) leave out and keep the rules written | Writes kept inside unit copies; slots kept full | (a) |
| D6 | Hold wave 1 for any install? | (a) no: start wave 1 as planned; batch B before Rust building; (b) batch A (fanout-gate) first | Wave 1 start | (a) |

Correction for the document owner (not a user decision): ORCHESTRATION.md §9 L200 ("`kit-unit`: on trial, run only in its tests") and §3 L92 (r57-0155) cite stale or wrong evidence (§2.3, §2.7).

DONE 2026-12-05 13:43 PST
