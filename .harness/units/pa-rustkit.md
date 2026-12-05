# pa-rustkit: facts about the harness-engineering (HE) Rust kit

HE root: `C:\Users\User\Documents\projects\harness-engineering`. Kit root: `harness-kit\` (paths below relative to HE root unless shown). No verdicts. Kit says of itself "Six hooks and five commands, all Rust programs" (harness-kit/README.md:5).

## Fact base (applies to all programs)

- harness-kit/rust/Cargo.toml:15-18 — `[workspace.dependencies] serde_json = "1"  regex = "1"  kit-core = { path = "crates/kit-core" }`; Cargo.toml:4 "Dependencies: serde_json 1 and regex 1, nothing else."
- harness-kit/rust/Cargo.toml:6-7 — `resolver = "3"`, `members = ["crates/*"]`; :12 `edition = "2024"`; :13 `rust-version = "1.100"`.
- harness-kit/rust/rust-toolchain.toml:2 — `channel = "1.100.0"`; :4 `components = ["clippy", "rustfmt"]`.
- harness-kit/rust/Cargo.toml:58-62 — release profile `overflow-checks = true  lto = true  codegen-units = 1  strip = true`; :21 `unsafe_code = "forbid"`; clippy deny table lines 24-56 (unwrap_used, expect_used, panic, indexing_slicing, arithmetic_side_effects, print_stdout, print_stderr, exit ...).
- harness-kit/README.md:18 — "the 15 crates `harness-kit/rust/Cargo.lock` names, all from crates.io."
- Crates present (ls harness-kit/rust/crates): kit-check, kit-core, kit-count-gate, kit-creep-gate, kit-fanout-gate, kit-queue, kit-setup, kit-start, kit-tier-hook, kit-tokens, kit-unit, kit-window-ceiling (12; no other crate).
- Built binaries: `harness-kit\rust\target\release\` (ls): kit-check.exe, kit-count-gate.exe, kit-creep-gate.exe, kit-fanout-gate.exe, kit-queue.exe, kit-setup.exe, kit-start.exe, kit-tier-hook.exe, kit-tokens.exe, kit-unit.exe, kit-window-ceiling.exe (all dated Nov 30 19:15), plus .d, .pdb, libkit_core.d, dirs build/examples/incremental. `harness-kit\rust\target\` holds CACHEDIR.TAG and `release` only. (kit-core is a library; no kit-core.exe.)
- harness-kit/rust/DESIGN.md:3-6 — "Every kit hook is a program `kit-<hook>` in this workspace. It behaves exactly as its JavaScript hook does (`.claude/hooks/<hook>.mjs`, `harness-kit/hooks/kit-start.mjs`), and it is done when that hook's own test file passes against it in both modes (with and without `--harness-kit`)."
- harness-kit/rust/DESIGN.md:28-29 — "A builder replaces its crate's `src/main.rs` ... it does not touch any `Cargo.toml` or `Cargo.lock`."
- harness-kit/rust/DESIGN.md:12-13 — "kit-window-ceiling, kit-creep-gate, kit-count-gate, kit-fanout-gate, kit-tokens already exist with a final Cargo.toml and a placeholder main (exit 1, "not ported yet")" (design-time text; later commit finished them, README.md:92 "All three were finished after that run").
- harness-kit/rust/crates/kit-core/src/context.rs:15 — `const CLONE_MARK: [&str; 3] = [".claude", "hooks", "tier-routes.json"];` (clone found by this file).
- Hook wiring form: harness-kit/rust/crates/kit-setup/src/main.rs:21-22 — `"<clone>/harness-kit/rust/target/release/kit-<hook>" --harness-kit "--clone=<clone>" "--project=<project>"`.
- JS removal: git commit 19d85582 (Thu Nov 26 2026 01:10) message — "kit-setup replaces setup.mjs ... kit-queue, kit-check and kit-unit replace lane.mjs's use by the kit, check.mjs, unit.mjs and kitlib.mjs ... Removed: setup.mjs, setup.test.mjs, unit.mjs, check.mjs, kitlib.mjs, tokens.mjs, hooks/kit-start.mjs, .claude/hooks/kit-mode.mjs." and "A second person now needs the Rust toolchain and git; Node only to run the test files and the clean-clone check ... Not run: macOS and Linux, a live session on the wired programs."
- harness-kit/README.md:13-15 — "There is no JavaScript hook behind the programs: without Rust nothing is wired (the owner's word: no fallback; a fault is fixed when it shows)." (Note: HE `.claude/hooks/` still holds the five original JS hooks, used as the ported-from reference and in HE's own sessions.)
- harness-kit/hooks/ (ls): only `kit-start.test.mjs` (no kit-start.mjs). Header harness-kit/hooks/kit-start.test.mjs:1 — "Tests of the program kit-start (2026-11-25). Run: KIT_HOOK_BIN_DIR=<folder of built programs> node harness-kit/hooks/kit-start.test.mjs".
- Test switch: harness-kit/rust/DESIGN.md:46-54 — `.claude/hooks/hook-under-test.mjs`; "Used now by `tier-hook.test.mjs` (24 cases) and `harness-kit/hooks/kit-start.test.mjs` (10)."
- Other harness-kit files: ORCHESTRATION.md, RESULTS.md, COVERAGE.md, RULES.md, README.md, basis.json (6600 B), basis.build.mjs, check-clone.mjs, tokens.test.mjs, setup.cmd, setup.sh, parallel\ (DECISION-RULE-v2.md, SPEEDUPS.md, kit.example.json, kit.node.example.json, parallel.test.mjs, research\, speedups.html/pdf).
- Cargo `#[test]` attribute counts (grep -c, not run): kit-core 44, kit-count-gate 19, kit-creep-gate 14, kit-fanout-gate 21, kit-queue 12, kit-setup 22 (tests.rs has 45 `fn` lines), kit-start 4, kit-tier-hook 12, kit-tokens 9, kit-window-ceiling 19, kit-check 0, kit-unit 0.

## Part A: programs

### kit-core (library, no binary)
- crates/kit-core/Cargo.toml:3 — `description = "What every hook program of the harness kit needs: arguments and kit mode, the hook's input, logs, the way a hook ends, transcript lines, token counts, and JavaScript's behaviours where a port must match them."`
- Depends on: serde_json, regex (Cargo.toml dependencies). Used by every other crate (each Cargo.toml `kit-core.workspace = true`).
- JS equivalent: replaces `.claude/hooks/kit-mode.mjs` (removed in 19d85582; no longer in HE .claude/hooks listing). Rust only now.
- Tests: 44 `#[test]` in crates/kit-core/src/*.rs (context 6, input 6, js 12, log 3, outcome 3, paths 6, tokens 3, transcript 5).
- Status: harness-kit/README.md:252 — "Built and tested, never used for real | kit mode of every hook; the programs; ...". Speed line README.md:134 — "The Rust core's own run: tier hook 36.9 against 6.1 ms."

### kit-check
- Does: crates/kit-check/src/main.rs:1-2 — "the project's test files side by side, each through the project's queue with the one-file command of `<project>/.harness/kit.json`"; :7-8 usage `kit-check [test file...] [--at N] [--in DIR] [--project DIR]` / `kit-check --measure [--in DIR] [--project DIR]`; :20 "Exit: 0 all passed; 1 a file failed or got no result; 64 usage or set-up; 70 internal error."
- :16-19 — "--measure: the whole set at 1, 2, 4 and 8 at once (never above the processor count) ... writes them to `<project>/.harness/check-measure.json`."
- JS equivalent: none now; was `harness-kit/parallel/check.mjs` (removed, commit 19d85582). Related HE JS: `research-tree/tools/lane.mjs`, `research-tree/tools/land.mjs` (not kit-check itself). Rust only in the kit.
- Depends on: crate kit-queue (Cargo.toml `kit-queue = { path = "../kit-queue" }`), kit-core, serde_json; `<project>/.harness/kit.json`; git (kit-queue kit.rs:203 `Command::new("git")`); `<project>/.harness/lane` queue folder; `lane-measure`; test_files patterns matched against git-tracked files.
- Tests: no `#[test]` in crate; driven by harness-kit/parallel/parallel.test.mjs:9-10 (P5 "kit-check runs files side by side ... a failing file is exit 1, shards replace their file", P6 "kit-check --measure prints its table and writes check-measure.json").
- Figures: README.md:119-123 context — "596 s one file at a time became 264 s with 8 files at once and **120.4 s** with the slowest file cut into 4 shards (r57-0159, r57-0103, hc1-0100)". Record r57-0159 measured (below).
- HE status: README.md:222 — "`kit-check` and the pytest defaults | your test files through the queue, `queue_slots` at once; the pytest commands never ran"; README.md:252 "Built and tested, never used for real | ... `kit-unit`, `kit-check`, `kit-queue`"; COVERAGE.md:35 (S4) mark `trial`, today "in; run only in its tests (`harness-kit/parallel/parallel.test.mjs`); the pytest defaults never run".

### kit-count-gate
- Does: crates/kit-count-gate/src/main.rs:1-3 — "the port of `.claude/hooks/count-gate.mjs` (PreToolUse on Agent, Task and SendMessage). Counts the helpers running in a session from the app's own files (`<session>/subagents/agent-<id>.meta.json` and `.jsonl`), helpers of helpers included"; :5-7 refuses "a start or a revival that would pass the app's limit (20, or `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`) or a width or hold declared in `research-tree/build/WIDTHS.md` (`<project>/.harness/WIDTHS.md` with `--harness-kit`)"; :8 "An error while counting lets the start through and logs it; unreadable input passes."; :10 "By hand: `kit-count-gate --end <agent id> <why>` and `kit-count-gate --status <session id or its first characters>`."
- JS equivalent: `.claude/hooks/count-gate.mjs` (+ `count-gate.test.mjs`) in HE.
- Depends on: kit-core, serde_json; `~/.claude/projects/...` transcripts/subagent files; `<project>/.harness/WIDTHS.md`; logs `count-gate.jsonl`, `count-gate.lock` in logs folder (`<project>/.claude/logs`).
- Tests: 19 `#[test]` (count.rs 3, main.rs 4, text.rs 8, widths.rs 4); JS test file `.claude/hooks/count-gate.test.mjs` run against it. README.md:138 — "count gate 29 of 29 (27 and 2 skipped in a clean clone, both ways, because two cases read files outside the kit)".
- Figures: README.md:132 — "`kit-count-gate` 41.3 against 13.9" ms (JS against Rust). Records t8-0109 (below).
- HE status: README.md:253 table "Works in use, no gain measured | ... count gate (t8-0109) ..."; README.md:252 kit mode "Built and tested, never used for real". COVERAGE.md:93 (E19) hook / in; :259 (O23) hook / in; :318 (O82) hook / in.

### kit-creep-gate
- Does: crates/kit-creep-gate/src/main.rs:1-7 — "the port of `.claude/hooks/creep-gate.mjs` (PreToolUse on Agent and Task; no procedural creep, r57-0063). Refuses a review while nothing was written since the last review finished, a review while another runs, a review of a review, a third review of one piece, a repair round on findings that are not breaking, and a review or check aimed elsewhere before the stated deliverable changed."; :11 "`--replay <session id or transcript path> [--deliverable <path>]` prints the decisions over a finished session."; :10 "It fails open".
- Quote (README.md:106): "there is no way round it in your repository (the owner's escape needs his record book)" — main.rs:6-7: "A prompt line `owner: r57-NNNN` naming a journal record whose status is `owner` passes every rule."
- JS equivalent: `.claude/hooks/creep-gate.mjs` (+ `creep-gate.test.mjs`).
- Depends on: kit-core, serde_json; env `CREEP_GATE_ROOT`; session transcripts; log `<root>/.claude/logs/creep-gate.jsonl`.
- Tests: 14 `#[test]` (decide 2, main 3, rules 7, session 2); JS: README.md:138 "creep gate 42 of 42".
- Figures: README.md:133 — "`kit-creep-gate` 42.6 against 12.7" ms. Record r57-0063 status `owner`.
- HE status: README.md:253 "Works in use ... creep gate (r57-0063)"; COVERAGE.md:296 (O60), :297 (O61), :184 (E110) hook / in.

### kit-fanout-gate
- Does: crates/kit-fanout-gate/src/main.rs:1-6 — "the port of `.claude/hooks/fanout-gate.mjs` (PreToolUse on Agent and Task). Every helper start states a token limit with an expected figure and a measured basis (a record with status `measured` or `observed`); under a cap in the session's state file, the tokens spent plus the rest of every running helper's limit plus this limit must stay under it; and the meter (`get_usage`) must have been read in an earlier message, after the previous wave, recently, and under the state file's meter lines."; :8-10 root = project in kit mode else `FANOUT_GATE_ROOT`; time `FANOUT_GATE_NOW`; "It fails open".
- JS equivalent: `.claude/hooks/fanout-gate.mjs` (+ `fanout-gate.test.mjs`).
- Depends on: kit-core, serde_json; `harness-kit/basis.json` and `<project>/.harness/basis.json` (README.md:105); state file `<project>/.harness/<NAME>-STATE.md` (`Session`, `Cap`, `Meter line`, README.md:117-121); app usage tool `get_usage` (off with `--no-usage-tool`); transcripts; log `fanout-gate.jsonl`.
- Tests: 21 `#[test]` (cap 2, fsx 2, jsadd 5, jsv 5, limit 2, patterns 5); JS: README.md:138 "fan-out gate 48 of 48".
- Figures: README.md:132-133 — "`kit-fanout-gate` 39.0 against 8.5" ms. Records t8-0110, r57-0038 (not looked up).
- HE status: README.md:253 "Works in use ... fan-out gate (t8-0110)"; README.md:226 "`--no-usage-tool` | the meter rule off, every other rule on" on trial table; COVERAGE.md:81 (E7), :82 (E8), :90 (E16), :165 (E91), :264 (O28), :273 (O37), :274 (O38), :312 (O76), :314 (O78), :317 (O81) hook / in. Orchestration doc of this project: C6 says fanout-gate not installed.

### kit-queue
- Does: crates/kit-queue/src/main.rs:1-14 — "the one queue for heavy commands of a project ... lets only `capacity` commands run at a time across all agents (`<dir>/capacity.txt`, default 1), runs the command and everything it starts at below-normal priority, caps the heap of every Node process the command starts (`NODE_OPTIONS`), ends the command's whole process tree at its timeout ... on Windows with `taskkill /T`; elsewhere ... a process group ... writes a line to `<dir>/log.jsonl`"; :3-4 usage `kit-queue [--dir DIR] [--label NAME] [--heap MB] [--timeout-s N] [--max-timeout-s N] [--wait-s N] -- <program> [args...]` and `kit-queue [--dir DIR] --capacity [N]`; :21-22 "Exit code: the command's own; 124 on timeout; 75 when no slot came free within --wait-s; 127 when the command could not start; 64 on bad usage."
- Library parts (crates/kit-queue/src/lib.rs:1-10): `queue`, `kit` (project, `<project>/.harness/kit.json`, git, test-file list), `json`, `sys`. kit-queue is also a library used by kit-check and kit-unit.
- JS equivalent: `research-tree/tools/lane.mjs` (header line 4 has the same flag list `--dir --label --heap --timeout-s --max-timeout-s --wait-s`); not in `.claude/hooks\` or `tools\`. Kit's copy of JS was removed (19d85582 "kit-queue ... replace lane.mjs's use by the kit").
- Depends on: kit-core, serde_json; git (kit.rs:203); Windows `C:/Windows/System32/tasklist.exe`, `taskkill.exe` (sys.rs:39,101); `kill`, `sh` elsewhere (sys.rs:53,110,136); default dir `<project>/.harness/lane`.
- Tests: 12 `#[test]` (json 2, kit 5, queue 5); also parallel.test.mjs P4.
- Figures: README.md:185 — "four runs at once at 3.67 of a perfect 4 (92 %), each 6 to 15 % slower than alone (r57-0127, r57-0159); above 4 not measured."
- HE status: README.md:223 "the queue off Windows | a timeout ends the command's whole process group; written, not run on macOS or Linux"; README.md:270 "written, not run there (`kit-queue`)"; README.md:252 never used for real; COVERAGE.md:36 (S5) mark `command`, today "in; off Windows the timeout ends the whole process group (written, not run there)"; :260 (O24) command.

### kit-setup
- Does: crates/kit-setup/src/main.rs:1-2 — "builds the kit's programs (Rust) and wires its hooks into one project's per-machine settings file, `<project>/.claude/settings.local.json`."; :6-9 usage `setup [--project <folder>] [--no-usage-tool]` (dry run), `--apply [--fetch]`, `--status`, `--remove`; :15-19 "`--apply` first builds the workspace: `cargo build --release --locked --offline` in `harness-kit/rust`, into `harness-kit/rust/target` ... Then it refuses to wire a program that is not built."; :27-30 "writes the settings of `own.rs` where the file has none of its own, makes `<project>/.harness/` with `kit.json` (a copy of `harness-kit/parallel/kit.example.json`), `WIDTHS.md` and `briefs/`, never overwriting a file there. It writes nothing else: never `.claude/settings.json`, never `.gitignore` ... no git setting."
- own.rs:1-15: switches off FixFlow skills/agents (`skillOverrides`, `permissions.deny "Agent(<name>)"`), `env.CLAUDE_CODE_FORK_SUBAGENT = "0"`, `modelSettings["claude-opus-5-5"] = { "autoCompactWindow": 400000 }`, `skillListingMaxDescChars = 1` (clone only); recorded in `env.HARNESS_KIT_OFF`.
- wiring.rs:74-82 COMMANDS (4): kit-unit, kit-check, kit-queue, kit-tokens; KIT (6 hooks): kit-start, window-ceiling, tier-hook, count-gate, fanout-gate, creep-gate (wiring.rs:26-40; check-clone.mjs:35-41).
- main.rs:48-52 NEEDS files: `.claude/hooks/tier-routes.json`, `harness-kit/rust/Cargo.toml`, `harness-kit/rust/Cargo.lock`.
- JS equivalent: none now (`setup.mjs` removed in 19d85582). Rust only.
- Depends on: cargo (build.rs:48 `Command::new("cargo")`), git (main.rs:278), kit-core, serde_json; `.claude/hooks/tier-routes.json`; `parallel/kit.example.json`.
- Tests: 22 `#[test]` in crates/kit-setup/src/tests.rs (45 `fn` lines); commit message 19d85582: "58 cases ported as cargo tests, 7 new".
- HE status: README.md:224 "`--fetch` | run only with a stand-in for cargo; never against crates.io"; README.md:252 "`kit-setup` on a second machine" listed under "Built and tested, never used for real"; README.md:222 (trial table) "the programs on macOS, in a live session | built and tested on Windows only; no live Claude Code session has run on the kit's settings".

### kit-start
- Does: crates/kit-start/src/main.rs:1-9 — "the port of `harness-kit/hooks/kit-start.mjs` (SessionStart). At every start, resume, clear and compaction it puts into the session, in this order: where the kit is ..., the text of `<clone>/harness-kit/RULES.md` (cut at 9,000 UTF-16 units; if it is missing, one line pointing at `ORCHESTRATION.md`), the names of the state files in `<project>/.harness/`, and after a compaction the line that the summary is not the record." Log `<project>/.claude/logs/kit-start.jsonl`; "It never fails a start."
- JS equivalent: `harness-kit/hooks/kit-start.mjs` removed (commit 19d85582); Rust only. (Not in HE `.claude/hooks/`; HE's `.claude/hooks/library-start.mjs` is a different hook.)
- Depends on: kit-core, serde_json; `<clone>/harness-kit/RULES.md`; `<project>/.harness/*state.md`.
- Tests: 4 `#[test]`; harness-kit/hooks/kit-start.test.mjs (10 cases, README.md:138 "kit-start 10 of 10").
- Figures: README.md:131 — "`kit-start` 42.5 against 6.7 ms" (JS vs Rust).
- HE status: COVERAGE.md:7 names it as what "puts [RULES.md] into every session"; README.md:101 table row; README.md:252 kit mode never used for real.

### kit-tier-hook
- Does: crates/kit-tier-hook/src/main.rs:1-7 — "the port of `.claude/hooks/tier-hook.mjs` (PreToolUse). Refuses a helper or a child session that is started without a named kind of job at the start of its description (helper) or title (session), without an explicit model, or on a model the route for that kind does not allow."; :9-13 differences: child session folder counts wired when settings name `tier-hook.mjs` or `kit-tier-hook`; kit mode adds effort check "(on trial)"; FAMILIES at :30 `["haiku", "sonnet", "opus", "fable", "mythos"]`.
- JS equivalent: `.claude/hooks/tier-hook.mjs` (+ `tier-hook.test.mjs`, `tier-routes.json`). `tools/ensure-tier-hook.sh` also exists in HE tools\.
- Depends on: kit-core, serde_json; `<clone>/.claude/hooks/tier-routes.json` (main.rs:106; if unreadable: "Nothing is started until it is fixed", :114); log `tier-hook.jsonl`.
- Tests: 12 `#[test]`; JS: README.md:138 "tier hook 30 of 31 with 1 skipped (a missing JavaScript module ...)"; DESIGN.md:54 "24 cases".
- Figures: README.md:132 — "`kit-tier-hook` 40.0 against 5.9" ms; README.md:134 "The two hooks that run on every tool call cost about 13 ms in place of 82 ms". README.md:141-142 "the Rust tier hook refuses the kind `constructor`, which the JavaScript hook let through unchecked."
- HE status: README.md:253 "Works in use ... tier hook (r57-0120)"; README.md:227 effort check on trial ("designed and never run"); COVERAGE.md:54 (S23) hook / in; rows O2-O15 hook.

### kit-tokens
- Does: crates/kit-tokens/src/main.rs:1-2 — "what each helper of a session cost, so that limits get a basis of one's own."; :5-9 usage `kit-tokens [--project <folder>] [<session id or its first characters>]` and `kit-tokens [--project <folder>] --basis "<what was measured>" <agent id or its first characters>` adds "{ id: "own-NNNN", status: "measured", date, claim }" to `<project>/.harness/basis.json`; :12-13 "input + cache creation + cache read + output, once per message id".
- JS equivalent: `tokens.mjs` removed (commit 19d85582 message lists "tokens.mjs"; directory not stated). In HE `.claude/hooks/`/`tools/` no tokens program; Rust only in the kit. Shares code by `#[path = "../../kit-fanout-gate/src/jsadd.rs"]` (main.rs:19).
- Depends on: kit-core, serde_json; Claude config dir (`$CLAUDE_CONFIG_DIR` or `~/.claude`) transcripts `projects/<path with non-alphanumerics as "-">/<session>.jsonl` and `subagents/agent-<id>.jsonl` (main.rs:14-16); `<project>/.harness/basis.json`; `powershell` (main.rs:684) and `date +%Y-%m-%d` (main.rs:693) for the date.
- Tests: 9 `#[test]`; harness-kit/tokens.test.mjs (8 cases; header :1 "Tests of the program kit-tokens (2026-11-25)"; :9 "skip tokens, 8 cases: the Rust program only ... run with KIT_HOOK_BIN_DIR=<folder of built programs>").
- HE status: README.md:92 (clean-clone check text) "`harness-kit/tokens.test.mjs` against the program `kit-tokens`, then a placeholder. All three were finished after that run, which was not repeated."; COVERAGE.md:47 (S16) mark `command`, in; :276 (O40) command; README.md:272 "`kit-tokens --basis` dates its entry with `date +%Y-%m-%d`, run on Windows only."; README.md:252 never used for real.

### kit-unit
- Does: crates/kit-unit/src/main.rs:1-4 — "several writers in one project: each unit of work in its own copy and branch, landed one at a time, in the order called, through the project's own check; a landing whose check fails is undone."; :5-8 verbs `start <name>`, `land <name> [test file...]`, `list`, `report` with `[--project DIR] [--json]`; :12 start makes branch `<unit_prefix><name>` + git worktree at `<copies_dir>/<name>`; :15 lock `<project>/.harness/land.lock`; :30-32 exits "0 done or landed; 1 check failed, merge undone; 2 textual conflict, merge aborted; 4 ...; 5 no result, merge undone; 6 nothing to merge ...; 64 usage or set-up; 70 internal error." :27 log `<project>/.harness/landings.jsonl`; :29 `.harness/landings/`. "Nothing is pushed" (:24).
- JS equivalent: HE `.claude/hooks/unit-gate.mjs` is a different gate (not equal). Kit JS `harness-kit/parallel/unit.mjs` removed (19d85582). Related HE JS (not the kit's): `research-tree/tools/land.mjs`. Rust-only in the kit.
- Depends on: kit-queue (Cargo.toml), kit-core, serde_json; git (worktrees, `git merge --no-ff`); `<project>/.harness/kit.json` (`landing_branch` default "build", `unit_prefix` "u/", `copies_dir` "../{project}-units", `check_one`, `check_all`, `queue_slots`, `shards` from parallel/kit.example.json); the queue `<project>/.harness/lane`.
- Tests: no `#[test]`; harness-kit/parallel/parallel.test.mjs P1-P4 (header :6-9: P1 two units land in order; P2 failing unit undone; P3 same lines -> exit 2 nothing changes; P4 second land refused). README.md:221 "run only in its tests (6 of 6), never on a real project".
- Figures: README.md:158-160 "25 landings: 20 landed, 3 undone by a failing test, 2 stopped by a conflict, none silent" (build with JS tooling); "7 builders at once" (r57-0128).
- HE status: README.md:221 trial table; README.md:252 never used for real; README.md:244 "Designed, not built | removing a landed unit's copy | a fifth verb in `kit-unit`"; COVERAGE.md:34 (S3) trial, :50 (S19) trial, :97 (E23) trial, :99 (E25) trial, :197 (D3) trial, :225 (D31) trial, :232 (D38) trial.

### kit-window-ceiling
- Does: crates/kit-window-ceiling/src/main.rs:1-7 — "the port of `.claude/hooks/window-ceiling.mjs` (PreToolUse, matcher `*`). A session does not run on past its context line: from the warning line every call passes with a notice; at the hard line only the calls that serve the hand-over pass, every other call is refused (exit 2, one line). ... any error passes the call (logged). Modes: `--test <session> <scale> <minutes> [agent]`, `--test-off`, `--show <transcript> [helper|coordinator]`. Environment: `WINDOW_CEILING_LOGDIR`, `WINDOW_CEILING_BUILD`, `WINDOW_CEILING_SETTINGS`."; :26-27 `const FABLE_ID: &str = "r58-0001";` ("a Fable transcript is held by the compaction cap only").
- JS equivalent: `.claude/hooks/window-ceiling.mjs` (+ `window-ceiling.test.mjs`).
- Depends on: kit-core, serde_json; transcripts; settings files for `autoCompactWindow` (README.md:123-126: `~/.claude/settings.json`, `<clone>/.claude/settings.json`, `<clone>/.claude/settings.local.json`); state file `<project>/.harness/<NAME>-STATE.md` with `Session <8>, kind orchestrate` (README.md:117); log `window-ceiling.jsonl`.
- Tests: 19 `#[test]` (handover 5, jsx 5, limits 4, reading 5); JS: README.md:137 "window ceiling 134 of 134".
- Figures: README.md:131-132 "`kit-window-ceiling` 42.4 against 7.5" ms; README.md:123-125 hand-over line "W*, measured 247-273 K, r57-0171"; "without it a session gets the checkpoint line (about 330 K on Opus)."
- HE status: README.md:253 "Works in use ... window ceiling (t8-0107)"; COVERAGE.md:42 (S11), :83 (E9), :111 (E37), :127 (E53), :135 (E61), :183 (E109), :187 (E113), :188 (E114), :288 (O52), :289 (O53), :315 (O79), :316 (O80) hook / in.

### Other kit files (not Rust crates)
- harness-kit/check-clone.mjs:1-2 — "the clean-clone check of the kit (Rust hooks; CONTRACT.md section 7)"; :4 `node harness-kit/check-clone.mjs [--keep] [--base <ref>] [--no-overlay] [--repo <path>]`; needs Node; README.md:78-79 "(about 3 minutes; it needs the crates in your cargo cache ...)"; README.md:91-92 last run 2026-11-25, "every line held except those for files still being written".
- harness-kit/basis.build.mjs:1-2 — "makes harness-kit/basis.json from the record book; nothing in basis.json is typed by hand."; :7 "Runs only where library/ exists (the owner's clone; main does not hold the record book)."
- harness-kit/tokens.test.mjs and harness-kit/hooks/kit-start.test.mjs: see kit-tokens, kit-start.
- harness-kit/RULES.md:1-36 — rules K1-K22; program names cited: K1 kit-tier-hook, K2/K3 kit-fanout-gate, K5 kit-creep-gate, K6 kit-count-gate, K7 kit-window-ceiling, K8 kit-unit, K9 kit-check/kit-queue, K10 kit-tokens. RULES.md:12-13 K8 "On trial: run only in its tests."

### Records looked up (`bash library/lookup.sh -f <id>`; 19 lookups)
- r57-0159 | measured | "On 2026-11-19: 4 test files of the tree's suite run at once each took 1.06-1.15 times their time alone (c_eff 3.67 of 4 ...), so the lane's capacity was set to 4 ... selftest.test.mjs (31 tests, 221 s alone) splits into 4 ... shards ... 67-70 s ... the full suite as 25 files at --test-concurrency=8 beside the 4 shards took 120.4 s ... against 264 s and 596 s before. Once, status T1 failed at 4 at once and passed alone twice. Above 4 at once not measured."
- r57-0103 | measured | "One run of the tree's test suite (1,018 tests: 965 pass, 53 skipped ...) took 596 s with one test file at a time ... one run only, side-by-side files untested."
- r57-0127 | measured | queue script lane.mjs; "Over the 780 commands that had finished in the log by 03:20 on 2026-11-18 they ran 365 minutes and waited about 177 minutes in the queue; two ran at once for 41 of the 324 minutes ..."
- r57-0128 | measured | "Of the 14 units to build, 3 can be built at once if each file has one writer ... and 7 if each function or block has one ..."
- r57-0120 | observed | tier hook "17 self-tests passed and a real session gave the expected result on 6 of 6 steps (2 started, 4 refused), but it cannot see a job given the wrong kind, does not check effort ..."
- t8-0107 | observed | window ceiling hook built 2026-11-24; "a coordinating session's line is W* = F + sqrt(2 R g)".
- t8-0110 | observed | fan-out gate built 2026-11-24; refuses a start with no `token limit N M (expected about E M, basis r57-nnnn)` line, limit above expected, cited records absent or none measured/observed.
- t8-0109 | measured | "26 of 26 refusals ("Concurrent subagent limit reached") came with 20 running and 178 successful starts came at 19 or fewer"; variable `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` raises it.
- r57-0063 | owner | "No procedural creep: implement the deliverable, run targeted tests, merge once the acceptance criteria are met. Not allowed: several review lenses ..."
- r58-0104 | measured | "Moves 5 and 6 of the repository tidy-up, 2026-11-25. PR 4 ... is open and not merged: it adds 37 files and PROVEN.md to main (the hooks with their tests and the lean helper types, the journal tool and commit check, the lane and landing scripts)"; tools/promote.mjs 11 tests pass.
- r57-0172 | observed | "Task r57-0507's build is done through slice 2 ... the last full suite passes (1,037 pass, 0 fail, 51 skipped)"; RESULTS.md:90 cites it as "nothing has run for real".
- r57-0157 | quoted | Claude Code docs: with fork mode off (`CLAUDE_CODE_FORK_SUBAGENT=0`) nested helpers start in the background (the basis for kit-setup's env setting).
- r57-0107 | measured | "When checked on 2026-11-18 ... the one setting was autoCompactWindow 400000 for Opus only" (basis for kit-setup's modelSettings).
- r58-0001 | owner | Fable session not held by a fixed 500 K line; "held only by the compaction cap (0.92 of the window, less K calls)".
- r57-0171 | measured | build under three root sessions; "handed over ... at 278 K"; (RESULTS.md:44 "247-273 K").
- r57-0207 | designed-only | effort levels "Haiku low ..., Sonnet medium and high ..., Opus high and xhigh ...; Opus high and xhigh ran once and worked ..., the Haiku and Sonnet levels and the raise-effort rule were never run."
- t9-0102 | measured | "296 helper cache lapses (5-10 min gaps) cost 46.2 M tokens; 195 of them (35.0 M, 76 %) followed a shell call ... about 154 K tokens per lapse ... a check is proposed, not built."
- r57-0115 | measured | "Five Sonnet readers started together used 767,000 tokens in four minutes and less than one point of the week's usage (one trial, 2026-11-18)."
- r58-0102 | measured | "Three lean Sonnet readers ... cost 0.60 M, 0.80 M and 0.90 M tokens ... 14, 19 and 18 messages, about 45 K a message."

## Part B: RESULTS.md and COVERAGE.md rating rows

### B1. RESULTS.md (harness-kit/RESULTS.md) rows that bear on a component
Statuses there are measured/observed/not measured; ids copied from the line.

| component | status | figure | record | path:line |
|---|---|---|---|---|
| kit-check / test suite side by side | measured, one run | 596 s -> 120.4 s, about 5 times | r57-0159, r57-0103 | harness-kit/RESULTS.md:12 |
| kit-queue (4 slots) | measured, "one test failed at 4 and passed alone twice; above 4 not measured" | 1.06-1.15 times each, 3.67 of 4 | r57-0159 | harness-kit/RESULTS.md:21 |
| kit-queue (2 suites per slot) | measured | 334 s each, 1.58 times throughput | hc1-0101 | harness-kit/RESULTS.md:20 |
| kit-count-gate (20 limit) | measured | "20 (26 of 26 refusals at 20 running)" | t8-0109 | harness-kit/RESULTS.md:36 |
| kit-unit (7 builders) | not in RESULTS table (README:158 only) | "Build of 13 fixes, 7 builders at once in the first batch 6.5 h; helpers ran 1.8 at a time" | r57-0167 | harness-kit/RESULTS.md:34 |
| kit-window-ceiling hand-over point | measured | 247-273 K (design said 129 K) | r57-0171 | harness-kit/RESULTS.md:44 |
| helper roles (kit-fanout-gate bases) | measured | 0.60, 0.80, 0.90 M; 0.20 M / 3.73 M; 32.3 M vs 11.7 M | r58-0102, r58-0104, r57-0173 | harness-kit/RESULTS.md:28-31 |
| all hooks (gain) | not measured | "Any gain on tokens, time or quality from the hooks (tier routes, window ceiling, fan-out gate, count gate, creep gate, record guard, owner guard). Their self-tests and live refusals are recorded (r57-0120, t8-0107, t8-0110, r58-0104); no before-and-after run of the work they guard exists." | r57-0120, t8-0107, t8-0110, r58-0104 | harness-kit/RESULTS.md:79-81 |
| anything off this PC (queue's 4 slots) | not measured | "Anything on a machine other than this PC ... The queue's 4 slots were set on this PC." | - | harness-kit/RESULTS.md:82 |
| effort levels (kit-tier-hook effort check) | not measured | "Only Opus high and xhigh ever ran; the levels per tier are designed only" | r57-0207, r57-0421 | harness-kit/RESULTS.md:83-84 |
| smaller model vs larger | not measured | "no record compares them" | r57-0201, r57-0208 | harness-kit/RESULTS.md:85 |
| lean helper types, leaner prefix, keep-alive | not measured | "only ceilings exist (t7-0400 at most 15.6 %, t7-0114 at most 7.9-8.1 %); nothing was switched and re-measured" | t7-0400, t7-0114 | harness-kit/RESULTS.md:86-87 |
| helper-wait fix (shell < 240 s) | not measured | "written, never piloted" | t9-0102, t7-0501 | harness-kit/RESULTS.md:88 |
| more than 4 test runs at once | not measured | - | - | harness-kit/RESULTS.md:89 |
| research tree real run | not measured | "nothing has run for real" | r57-0172 | harness-kit/RESULTS.md:90 |
| best number of helpers | not measured | "decision rule is a hypothesis" | r57-0414 | harness-kit/RESULTS.md:92 |
| done-gates (done claims) | measured/null | "about 1 of 92 contradictions" caught by a "done only after a passing check" rule; 7 of 20 build units contradicted; 84 of 183 DONE reports with no passing check after last edit | t7-0101, t7-0100, t7-0102 | harness-kit/RESULTS.md:49-50, 66-69 |
| cache lapses (K9) | measured | 296 lapses, 46.2 M tokens | t9-0102 | harness-kit/RESULTS.md:48 |
| fixed load of fresh helper (K12) | measured | 56-60 K | hc1-0104 | harness-kit/RESULTS.md:33 |

### B2. README.md status table lines (harness-kit/README.md:246-256, 217-231, 131-141)
- README.md:250 — "Measured gain, on one machine | tests side by side and in shards (r57-0159, hc1-0100); 7 writers at once in place of 3 (r57-0128); helper roles' token costs (r57-0173, r58-0102, hc1-0110); meter weights per model (r57-0175); the hand-over point (r57-0171); the programs 3 to 7 times faster per call than the JavaScript hooks (clean-clone check, 2026-11-25)"
- README.md:251 — "Works in use, no gain measured | the JavaScript hooks the programs were ported from, in the harness repository's sessions: tier hook (r57-0120), window ceiling (t8-0107), fan-out gate (t8-0110), count gate (t8-0109), creep gate (r57-0063); the programs pass the same test files"
- README.md:252 — "Built and tested, never used for real | kit mode of every hook; the programs; `kit-unit`, `kit-check`, `kit-queue`; `kit-setup` on a second machine; the effort check (on trial)"
- README.md:253 — "Designed, never run | the table above; the effort levels per tier (r57-0207), now checked on trial"
- README.md:254 — "Tested, null in the form tried | graph store of code facts; embeddings; narrow done-gates; a shared library of earlier results"
- README.md:256-257 — "No record measures a gain on tokens, time or quality from any hook: their tests and live refusals are recorded, a before-and-after run of the work they guard is not."
- README.md:217 — "In the kit and switched on, never proven." (on-trial table heading), rows 221-231: kit-unit; kit-check and pytest defaults; queue off Windows; programs on macOS in a live session; --fetch; --no-usage-tool; effort check; K12; K14; K9 ("written, never piloted (t9-0102)"); lean helper types ("five tools only; saving not measured").
- README.md:236-244 "Designed, not built": width function, pacing, router, several writers inside one file, testing policy, helper kept to its files, unit that ends at cap, removing landed unit copy.

### B3. COVERAGE.md (harness-kit/COVERAGE.md): marks and counts
- COVERAGE.md:25-26 — "Rows: 280 (S 38, E 115, D 42, O 85). Per mark: hook 55, loaded 50, command 6, trial 17, owner's own 49, cannot 0, design 50, result 53. Counted by script on 2026-11-26."
- COVERAGE.md:11-23 mark definitions: `hook` "after the set-up a hook refuses a breach"; `loaded` "in the short rules every session gets at its start; nothing refuses a breach"; `command` "a procedure she runs"; `trial` "in the kit and switched on, never proven"; `design`, `result`, `owner's own`, `cannot`. The "today" column: `in` or `n/a` (COVERAGE.md:9-10).
- Table rows by program (mark hook/trial/command; "today" = in unless noted). Column "figure" and "record" are taken from the row's own text; blank where the row gives none.

| component | status (mark) | figure (row text) | record | path:line |
|---|---|---|---|---|
| kit-unit (S3) | trial; "in; run only in its tests" | 7 builders at once instead of 3, about 1 h saved at most | - | harness-kit/COVERAGE.md:34 |
| kit-check (S4) | trial; pytest defaults never run | 596 s down to 120.4 s | - | harness-kit/COVERAGE.md:35 |
| kit-queue (S5) | command; "off Windows ... written, not run there" | four at once ran at 92 % of perfect | - | harness-kit/COVERAGE.md:36 |
| kit-window-ceiling (S11) | hook | 247-273 K | - | harness-kit/COVERAGE.md:42 |
| kit-tier-hook (S12) | hook | - | - | harness-kit/COVERAGE.md:43 |
| kit-setup (S14) | command | about 8,000 tokens fewer per call (computed from characters) | - | harness-kit/COVERAGE.md:45 |
| kit-tokens (S16) | command | about 62 M a point, builder unit 32.3 M | - | harness-kit/COVERAGE.md:47 |
| kit-unit (S19) | trial | 25 landings, 20 landed, 3 undone, 2 conflicts | - | harness-kit/COVERAGE.md:50 |
| kit-tier-hook (S23) | hook | 17 self-tests, 6 of 6 live steps | r57-0120 (via text) | harness-kit/COVERAGE.md:54 |
| kit-tier-hook (E6, E17, E18, E40, E58, E74, E78, E79, E88) | hook | - | r57-0150, r57-0120, r57-0108, r57-0026, r57-0122, r57-0041 (in row text) | harness-kit/COVERAGE.md:80, 91, 92, 114, 132, 148, 152, 153, 162 |
| kit-fanout-gate (E7, E8, E16, E91) | hook (E7: meter rule off with `--no-usage-tool`) | - | r57-0002 (E16) | harness-kit/COVERAGE.md:81, 82, 90, 165 |
| kit-window-ceiling (E9, E37, E53, E61, E109, E113, E114) | hook | E114: "no fixed line for Fable; held by the compaction cap (about 897 K on the 1M window)" | r58-0001, r57-0008 | harness-kit/COVERAGE.md:83, 111, 127, 135, 183, 187, 188 |
| kit-count-gate + kit-queue (E19) | hook | at most 20; widths in `.harness/WIDTHS.md` | r57-0414, r57-0710, r57-0707 | harness-kit/COVERAGE.md:93 |
| kit-unit (E23, E25, D3, D31, D38) | trial | - | r57-0415, w1-0400 (E23) | harness-kit/COVERAGE.md:97, 99, 197, 225, 232 |
| kit-check (D26, D38, O59) | trial | O59: "596 s to 120.4 s" | - | harness-kit/COVERAGE.md:220, 232, 295 |
| kit-setup (E89) | command | - | ruling 0036 | harness-kit/COVERAGE.md:163 |
| kit-creep-gate (E110, O60, O61) | hook | - | ruling 0063 / r57-0063 | harness-kit/COVERAGE.md:184, 296, 297 |
| kit-tier-hook kinds O1-O15 (locate, extract, read, collect, run, build, build-invariant, analyse, refute, orchestrate, orchestrate-deep, design, test, never mythos) | hook | - | - | harness-kit/COVERAGE.md:237-251 |
| kit-count-gate (O23, O82) | hook | O82: 16 reviewers, 26 starts refused at 20 | - | harness-kit/COVERAGE.md:259, 318 |
| kit-queue (O24) | command | 4 files at once 1.06-1.15 times | - | harness-kit/COVERAGE.md:260 |
| kit-fanout-gate (O28, O37, O38, O76, O78, O81) | hook | O76: 32.3 M against 11.7 M planned, build 907.7 M | - | harness-kit/COVERAGE.md:264, 273, 274, 312, 314, 317 |
| kit-tokens (O40) | command | - | - | harness-kit/COVERAGE.md:276 |
| kit-window-ceiling (O52, O53, O79, O80) | hook | W* 247-273 K; checkpoint about 330 K; compaction 368 K | - | harness-kit/COVERAGE.md:288, 289, 315, 316 |
| kit-tier-hook effort (O72, O74) | trial, "in; kit mode only" | "(designed, never run)" | r57-0207 | harness-kit/COVERAGE.md:308, 310 |
| kit-tier-hook (O85) | hook | - | - | harness-kit/COVERAGE.md:321 |
| rules K11-K22 and K9/K12/K14 as `trial` (O19, O25, O43, O45, O64) | trial | "hypothesis (r57-0210)", "(r57-0418)", "(r57-0208)", "(r57-0421)", "written, never piloted (t9-0102, t7-0501)" | as listed | harness-kit/COVERAGE.md:255, 261, 279, 281, 300 |

- `loaded` rows (rule only, nothing refuses; 50 rows), id:line -> rule: S8:39 K11; S17:48 K16; S22:53 K20; E3:77 K18; E4:78 K18; E5:79 K18; E14:88 K16; E38:112 K20; E41:115 K16; E42:116 K16; E46:120 K19; E47:121 K20; E48:122 K20; E51:125 K21; E55:129 K19; E56:130 K19; E57:131 K16; E59:133 K11; E60:134 K16; E67:141 K20; E72:146 K21; E77:151 K22; E80:154 K20; E81:155 K19; E82:156 K20; E83:157 K20; E86:160 K16; E93:167 K20; O21:257 K11; O29:265 K15; O39:275 K15; O41:277 K15; O44:280 K14; O46:282 K14; O47:283 K18; O48:284 K18; O49:285 K14; O50:286 K13; O54:290 K17; O55:291 K17; O56:292 K16; O57:293 K16; O62:298 K16; O65:301 K9; O66:302 K9; O68:304 K17; O69:305 K17; O77:313 K15; O83:319 K9; O84:320 K14.
- `design` rows (50, each "n/a"): S13:44 S15:46 S25:56 S26:57 S31:62 S37:68 E24:98 E29:103 E32:106 E39:113 E65:139 E85:159 E94:168 D1:195 D2:196 D5:199 D6-D25:200-219 D27-D30:221-224 D32-D37:226-231 D39-D42:233-236. Example COVERAGE.md:113 (E39) "a hook mapping agent to unit, and a files list per unit in a plan file".
- No row's last column says `missing`; `cannot` count 0 (COVERAGE.md:26).
- Lean agents: COVERAGE.md:237 (O1) hook — "the types `.claude/agents/lean-*.md` (in her own project she copies them in, README "Set-up")"; README.md:231 "the lean helper types | five tools only; saving not measured".

## Part C: setup.cmd / setup.sh

Windows (harness-kit/setup.cmd):
- setup.cmd:2-3 — "the kit's set-up on Windows. It builds and runs the program kit-setup (harness-kit\rust\crates\kit-setup) with cargo; every argument goes to it"; :4-6 modes: dry run (default, "prints what it would do, changes nothing"), `--apply [--fetch] [--project <folder>] [--no-usage-tool]`, `--status` or `--remove [--project <folder>]`; :7 "Needs Rust (rustup) and git. Offline unless --fetch: nothing is downloaded and rustup installs no toolchain."
- :11-12 `where cargo` check; if missing :22 "setup: cargo was not found. Install Rust with rustup from https://rustup.rs, open a new terminal, and run this again." exit 1.
- :13 `set "CARGO_TARGET_DIR=%KIT%\rust\target"`; :14-16 `--offline` unless `--fetch` given; offline sets `RUSTUP_AUTO_INSTALL=0`.
- :17 `cargo run --release --locked %OFFLINE% --manifest-path "%KIT%\rust\Cargo.toml" -p kit-setup -- %*`.
- :19 if exit code 101 and offline: "setup: cargo could not build the set-up offline: a crate or the pinned Rust toolchain is not on this machine. Run again with --apply --fetch to let cargo download the crates harness-kit\rust\Cargo.lock names, from crates.io, and rustup the toolchain."
setup.sh (macOS/Linux) harness-kit/setup.sh:25-46 is the same logic with `sh`: `command -v cargo` (:32), `CARGO_TARGET_DIR="$KIT/rust/target"` (:36), same flags (:38-40), `cargo run --release --locked $OFFLINE --manifest-path "$KIT/rust/Cargo.toml" -p kit-setup -- "$@"` (:41), same exit-101 note (:43-45).

Steps of `--apply` (harness-kit/README.md:27-47, crates/kit-setup/src/main.rs:12-30):
1. Clone = `--clone=<folder>` else nearest folder above the program holding `.claude/hooks/tier-routes.json` (main.rs:12-13); NEEDS `.claude/hooks/tier-routes.json`, `harness-kit/rust/Cargo.toml`, `harness-kit/rust/Cargo.lock` (main.rs:48-52). Project = `--project` else the clone.
2. README.md:29 — "builds the programs: `cargo build --release --locked` in `harness-kit/rust`, into `harness-kit/rust/target/`" (every crate but kit-setup itself, main.rs:17); README.md:30 "refuses to wire a program that is not built".
3. README.md:31-32 — "writes six entries into `.claude/settings.local.json`, each marked `--harness-kit`, each of the form `"<clone>/harness-kit/rust/target/release/kit-<hook>" --harness-kit "--clone=<clone>" "--project=<project>"`" (kit-start SessionStart; kit-window-ceiling and kit-tier-hook PreToolUse `*`; kit-count-gate matcher `Agent|Task|SendMessage`; kit-fanout-gate and kit-creep-gate `Agent|Task`; check-clone.mjs:35-41). `--no-usage-tool` added to the fan-out gate when asked (main.rs:23).
4. README.md:33-34 — "makes `.harness/` with `kit.json` (a copy of `harness-kit/parallel/kit.example.json`), `WIDTHS.md` ... and `briefs/`, never overwriting a file there".
5. README.md:35-36 — "switches off the archived FixFlow skills and agents (13 and 12) in that settings file".
6. README.md:37-41 — "adds three settings there, each only where you have no value of your own ...: `env.CLAUDE_CODE_FORK_SUBAGENT = "0"` ...; `modelSettings` ... `{"claude-opus-5-5": {"autoCompactWindow": 400000}}` ...; and, in the clone only, `skillListingMaxDescChars = 1`".
7. README.md:42-45 — "It never writes `.claude/settings.json` or `.gitignore` and sets no git option. It prints the lines git should ignore (`.claude/settings.local.json`, `.claude/logs/`, `.harness/lane/`, `.harness/lane-measure/`)"; "A path holding `"`, `$`, a backquote, a backslash or a line break is refused".
8. README.md:46 — "Start a new Claude Code session. Hooks load when a session starts."
- `--status`: README.md:47-49 per-hook wired, built, newer than sources ("OLDER"), `.harness/` files; exit 0 only when all holds. `--remove`: README.md:50 "takes out exactly what `--apply` added; `.harness/` is left."
- For another repository: README.md:56-68 — `<clone>/harness-kit/setup.sh --apply --project <your repository>`; hooks read/write "state files, briefs and the widths file in `<your repository>/.harness/`, logs in `<your repository>/.claude/logs/`. Only `.claude/settings.local.json` is written under its `.claude/`"; `lean-<kind>` agents are copied by hand (README.md:69-72, "optional"); `.harness/kit.json` must be edited for the project's tests ("Its pytest defaults were never run", README.md:75-76).
- Needs: README.md:13 Rust via rustup, pinned 1.100.0 (`rust-toolchain.toml`); README.md:16 git; README.md:17-20 crates from crates.io on first build ("about 24 s on a 12-core machine" after that); Node not needed to use the kit (README.md:78-79 "A tool for whoever changes the kit, as are the test files ... they need Node 20 or later; using the kit needs neither."). Not run: README.md:222 "no live Claude Code session has run on the kit's settings"; README.md:224 "`--fetch` | run only with a stand-in for cargo; never against crates.io".
- Paths written (all by kit-setup): `harness-kit/rust/target/` (build, inside the HE clone); `<project>/.claude/settings.local.json`; `<project>/.harness/kit.json`, `<project>/.harness/WIDTHS.md`, `<project>/.harness/briefs/`; at run time `<project>/.claude/logs/*.jsonl`, `<project>/.harness/lane/`, `lane-measure/`, `check-measure.json`, `landings.jsonl`, `landings/`, `land.lock`, `basis.json` (by kit-tokens --basis), copies dir `../<project>-units` (kit-unit).
- Dependence on the HE clone: wired commands point to `<clone>/harness-kit/rust/target/release/kit-*` and `--clone=<clone>`; kit-tier-hook reads `<clone>/.claude/hooks/tier-routes.json`; kit-start reads `<clone>/harness-kit/RULES.md`; kit-fanout-gate reads `<clone>/harness-kit/basis.json`.
- Limits stated by HE: README.md:278-286 "What does not carry to another machine"; README.md:262-274 macOS list ("Nothing was built for or run on a Mac").

## Not read / not done
- Not read in full: kit-core source modules beyond headers; harness-kit/ORCHESTRATION.md, basis.json, parallel/SPEEDUPS.md, DECISION-RULE-v2.md, research/*, check-clone.mjs beyond line 45; HE `.claude/hooks/*.mjs` headers (existence only). Records t8-0110, r57-0038 beyond first lookup excerpt not extended. `cargo` test counts are `#[test]` grep counts, nothing was built or run.
- git was used read-only (`git log`, `git show --stat`) for commit 19d85582.

DONE Sat Dec  5 13:38:53 PST 2026
