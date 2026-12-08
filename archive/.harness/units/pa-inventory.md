# pa-inventory: facts only, no verdict

Sources are in `C:\Users\User\OneDrive\Documents\My Driver`. `INV` = `docs\scout\harness-inventory.md`. Line numbers are file lines. "status line" = the `- status:` line of the block. ORCHESTRATION.md was read in full first (355 lines).

## Part A. INV rating of each component

INV's own rule for the words (INV:15-18): PROVEN = a record or results document shows it working in real live use; UNPROVEN = hypothesis, design only, on trial, never piloted, or passes its own tests/replays but never ran live; KNOWN-BAD = recorded null/negative, withdrawn, misfiring with no recorded fix, or open defect that breaks it; UNPROVEN-NO-EVIDENCE = library holds no record. INV:21: "`lc2-0501` ... says no gain on tokens, time or quality was ever measured for the hooks ... So almost every hook has `benefit: unmeasured`".

### A1. Hooks named in the brief

| Component | Rating | Reason it gives | Record ids cited | path:line |
|---|---|---|---|---|
| library-start | PROVEN | "status: PROVEN" / "benefit: unmeasured (no measurement that recall improved...)"; delivery observed live, content defect: "bad part: AUDIT-2 M05: installed v0 cuts the NEXT task and never says 'write records'" | r57-0154, r57-0151, ld5-0600, hc1-0502 (O8); AUDIT-2 M05 | INV:408 (block 401-410); conflict (c) INV:1289 |
| migration-gate (main) | PROVEN | "benefit: unmeasured (RUST-REVIEW-2026-12-01: 'no hand-back relayed shows a hook catching a fault the tests would have missed')"; "bad part: ... harmless text refused ... basis format refused all 20 starts once" | lb7-0103, lb7-0104, lb7-0122, r58-0037, r58-0040, r58-0041, r58-0054, r58-0083 | INV:346 (block 338-348) |
| migration-gate FM-06 repair-loop rule | KNOWN-BAD | "misfired on sound code repeatedly; fixed once (r58-0044), recurred (r58-0112), unrepaired in the kit per r58-0500" | r57-0191, r58-0044, r58-0110, r58-0112, r58-0500, r58-0056 | INV:357 (block 350-357); leave-behind row INV:122 |
| record-guard | PROVEN | "benefit: unmeasured (lc2-0501)"; bad part: open non-breaking items (merges, `git commit -n`, `-c core.hooksPath` pass unchecked; manifests unprotect 1,063 of 4,042 evidence files) | r57-0151, r57-0154, t8-0113, r57-0160, r57-0164, hc1-0107, r57-0518, t8-0500 N5 | INV:290 (block 282-292) |
| owner-guard | PROVEN | "benefit: unmeasured (lc2-0501)"; "bad part: the live refusal was of the owner's own check command (a misfire-class event, r58-0104)"; "to port: project-specific (a teammate on one repo); do not port unless several people share the repo" | r58-0104, lc6-0105 | INV:301 (block 294-303) |
| plan-gate | PROVEN | "benefit: unmeasured"; "bad part: ld6-0129 (reasoned, unfixed per the library): the lock goes stale after a >5 s pause"; "inert without a plan" | r57-0161, r57-0164, t8-0102, t8-0109, lc6-0105 | INV:324 (block 317-326) |
| fanout-gate | PROVEN | "benefit: unmeasured (382 raw denies and the owner's loosening ruling suggest high friction)"; "unproven part: the uncommitted loosening (tests changed, no live record)" | t8-0110, t8-0105, t8-0111, t8-0116, r58-0083, r58-0110, r57-0614, r57-0615, t8-0500 N10, lf-0105 | INV:265-268 (block 257-268) |
| owner-report | PROVEN | "benefit: unmeasured (lc2-0501)"; "bad part: t8-0500 N11 (open) ... ld5-0601: it scans data files"; "to port: project-specific" | t8-0112, r58-0083, lc6-0105, t8-0500 N11, ld5-0601 | INV:313 (block 305-315) |
| design-gate (+ design-skills.json) | UNPROVEN | "UNPROVEN (tested only: 58/58 tests + one replay; fp1g-0100 names no live refusal; resolves reader conflict (a), section 6)" | fp1g-0100, fp1-0003, fp1-0002, fp1-0004, fp1-0600 | INV:336 (block 328-336); conflict (a) INV:1287 |
| hypothesis-gate | UNPROVEN | "UNPROVEN (tests and Rust oracle only)"; "No live-refusal record found; the hook writes no log"; "to port: project-specific ... not applicable to a Rust app" | r58-0017, r58-0021, r58-0027, lb3-0120, r58-0071, lc6-0105 | INV:366 (block 359-366) |
| unit-gate | PROVEN | "PROVEN (live firing seen only in planted checks on the real hooks, lb7-0123; no record of a real fault caught)"; "benefit: unmeasured"; "bound to the Rust move's units/copies/landing run; rewrite or drop" | lb7-0122, lb7-0123, lb7-0120, fp1-0014, r58-0071, lb3-0120, lb8-0108, lc6-0105, lb7-0503 | INV:388 (block 380-390); also INV:10 "floor-gate and unit-gate were narrowed to 'planted checks only'" |
| got-reminder | UNPROVEN | "UNPROVEN (tests only; no record of a live firing)"; "no journal record names `got-reminder`" | r58-0027 | INV:418 (block 412-418) |
| floor-gate | PROVEN | "PROVEN (live firing seen only in planted checks on the real hooks, lb7-0123; no record of a real fault caught)"; "bad part: none as a defect; hard-coded to one build's state file and prefix (lb8-0108)" | lb7-0122, lb7-0123, lb7-0503, lb8-0108, r58-0038, r58-0053 | INV:376 (block 368-378) |
| journal-watch | UNPROVEN | "UNPROVEN (tests only; the report path never seen firing)"; "Not seen live: the watch's after-report" | t8-0113, ld5-0103, t8-0104 | INV:426 (block 420-426) |

### A1b. Installed hooks and related data (same section; rated in INV)

| Component | Rating | Reason it gives | Record ids | path:line |
|---|---|---|---|---|
| window-ceiling | PROVEN | "benefit: unmeasured (lc2-0501; no record measures a gain from refusing at the line)"; bad part: fixed 500 K Fable line withdrawn, strict coordinator hard line loosened | t8-0107, t8-0114, t8-0106, t8-0116, ld5-0102, r58-0083, r58-0074, r58-0109, r57-0098, r58-0001, t8-0500 N1-N13 | INV:218-220 (block 210-220) |
| tier-hook | PROVEN | "benefit: unmeasured"; "It cannot see a wrong kind, does not check effort, fails open on unreadable input" | r57-0120, r57-0105, hc1-0103, hc1-0106, x13-0108, lc1-0104, r58-0083, r58-0109 | INV:230-232 (block 222-232) |
| tier-routes.json | PROVEN | "benefit: unmeasured"; "unproven part: the `efforts` field (checked only in kit mode, never run live...)"; route choices are rulings | r57-0150, r57-0843, hc1-0106, r57-0201, lc1-0104, r57-0207 | INV:241-243 (block 234-243) |
| count-gate | PROVEN | "benefit: unmeasured (the app enforces its own limit of 20 anyway...)"; bad part: "t8-0500 N9: one malformed WIDTHS.md line refuses every start in every session (open)" | t8-0108, t8-0109, t8-0100..0103, t8-0116, ld5-0103, lc1-0102, r58-0111 F2 | INV:253-255 (block 245-255) |
| creep-gate | PROVEN | "benefit: unmeasured"; conflict (b) replay refused none, live refusals recorded in r57-0096 | r57-0096, r57-0190, r58-0083, lc1-0101 | INV:278-280 (block 270-280); INV:1288 |
| builds.json | PROVEN | "dead weight for a new project; an unreadable or missing list makes both gates refuse every start of a held session ... do NOT wire unit-gate or floor-gate without a valid list" | lb3-0120, lb3-0520, r58-0071, fp1-0013, fp1-0014 | INV:396-399 |
| hook-under-test.mjs | PROVEN | test-support module; "benefit: unmeasured (test tool)" | lc2-0104, lc1-0103, r58-0112, lc4-0104 | INV:435 |
| selftest.mjs | PROVEN | "benefit: unmeasured (test tool)" | lb7-0104, lb7-0122, hc1-0106, ld5-0600 | INV:445 |

### A2. Rust kit programs (INV section 2.3; INV:44 group count: 2 PROVEN, 13 UNPROVEN, 3 not counted)

Common evidence line, INV:450: "no live Claude Code session has run on the kit's wired programs, and nothing of the kit has run on macOS" (r58-0500 item 3, r58-0112). Also INV:76 (warning 5): "No live Claude Code session has ever run the kit's Rust programs as wired hooks".

| Component | Rating | Reason it gives | Record ids | path:line |
|---|---|---|---|---|
| kit-check | UNPROVEN | "UNPROVEN (tested only on toy repositories; pytest defaults never ran)"; "for Rust `test_files` globs and `{file}` fit poorly ... no cargo example exists (NO-EVIDENCE it works)" | r58-0112, r57-0103, hc1-0100, r57-0159 | INV:532 (block 526-532) |
| kit-count-gate | UNPROVEN | "UNPROVEN (tested only; `--end` never run live)" | lc1-0102, r58-0111 F2, r58-0112 | INV:491 (block 485-491) |
| kit-creep-gate | UNPROVEN | "UNPROVEN (tested only)"; differential on 41 real transcripts, 462 comparisons, 0 differ | lc1-0101, r58-0111 | INV:506 (block 501-506) |
| kit-fanout-gate | UNPROVEN | "UNPROVEN (tested only)"; "terminal Claude Code has no get_usage, so pass `--no-usage-tool`" | r58-0108, r58-0111, r58-0112 | INV:499 (block 493-499) |
| kit-queue | PROVEN | "benefit: measured for node tests at 4 slots (r57-0159, hc1-0101, one machine, one run); Rust cargo runs: unmeasured; above 4 not measured"; "bad part: the older JS lane had design faults ... whether kit-queue fixed them: no record" | lb7-0119, r57-0159, hc1-0101, r57-0127 | INV:522-524 (block 516-524); INV:99 |
| kit-setup (+ setup.sh/setup.cmd) | UNPROVEN | "UNPROVEN (tested only; no record shows it applied to a live working project)"; "the new-project path `C:\Users\User\OneDrive\Documents\My Driver` contains spaces" (INV:550) | r58-0112, r58-0111 | INV:553 (block 546-553) |
| kit-start | UNPROVEN | "UNPROVEN (tested only, not live)" | r58-0108, lc1-0103, r58-0109 | INV:467 (block 460-467) |
| kit-tier-hook | UNPROVEN | "UNPROVEN (tested only; effort check on trial, never run live)" | lc1-0104, lc2-0105, r58-0109, r58-0112 | INV:475 (block 469-475) |
| kit-tokens | UNPROVEN | "UNPROVEN (tested only; Rust version not shown used on a real build)" | lc1-0103, r58-0116, t8-0111, r58-0102, r58-0110 | INV:514 (block 508-514) |
| kit-unit | PROVEN | "benefit: unmeasured"; "RUST-REVIEW-2026-12-01 ... 'coordination and rules cost about as much as the building'"; "bad part: no verb removes landed copies (lc1-0501 open)" | r58-0037, lb7-0117, r57-0128, lc1-0501 | INV:542-544 (block 534-544) |
| kit-window-ceiling | UNPROVEN | "UNPROVEN (tested only; differential replay on real transcripts)" | lc1-0100, r58-0111, r58-0112 | INV:483 (block 477-483) |
| kit-core (library) | UNPROVEN | "UNPROVEN (tested only, through every ported hook's test file)" | lc2-0104, lc2-0105, r58-0110 | INV:458 |

### A3. The Rust kit as a whole

- No single status line. Group count, INV:44: "2.3 Rust kit `harness-kit/` [RUST] | 2 | 13 | 0 | 0 | 15 | 3" (PROVEN | UNPROVEN | KNOWN-BAD | NO-EVIDENCE | counted | not counted).
- INV:450: "Kit is Rust-only at run time by owner ruling r58-0019: 'There is no JavaScript hook behind the programs: without Rust nothing is wired'."
- INV:198: "the PC's own settings wire the JavaScript hooks, not the kit's Rust programs (r58-0500 item 5, r58-0112; no `kit-` program appears in REPO's settings)".
- Not counted: harness-kit documents INV:578; kit install procedure INV:581-593; runtime files INV:595-596.
- Other kit blocks and ratings: basis.json + basis.build.mjs UNPROVEN (INV:560); kit.json examples UNPROVEN, "node form tested only; pytest never ran; cargo form NO-EVIDENCE" (INV:568); check-clone.mjs UNPROVEN (INV:576).
- Install procedure facts: INV:583-593 (`setup.cmd --apply --fetch --project "<new folder>" --no-usage-tool`; "Optional: copy `.claude/agents/lean-*.md`"; "Edit `<new>\.harness\kit.json`"; hard-coded `<clone>` path, `claude-opus-5-5` and 400000).
- Rust guards in REPO (INV 2.3b): Cargo workspace lints + clippy `-D warnings` landing gate PROVEN, "benefit: measured (r57-0191, 1 trial: 24 lints invisible to `cargo check`)" (INV:606-607); Landing check `lander.mjs check` PROVEN, "to port: write a new project's own check ... do not reuse lander.mjs" (INV:617, 615); One cargo build folder per unit PROVEN (INV:627); Cargo `--offline --locked` rule UNPROVEN (INV:635); cargo fmt step UNPROVEN (INV:640); Skeleton-first + JS oracle port method UNPROVEN (INV:646).

### A4. harness-kit\parallel

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| SPEEDUPS (`harness-kit/parallel/SPEEDUPS.md`) | not rated as a component; listed as a document; its figures quoted as evidence for other blocks | INV:579 lists it under "harness-kit documents [NOT COUNTED: documents]"; INV:1315: "`harness-kit/parallel/SPEEDUPS.md` figures were taken as quoted by the kit docs and crate comments" | cited inside INV:157, 541, 908 | INV:579, 1315 |
| DECISION-RULE-v2 (+ BUILD-IN, width function) | UNPROVEN | "decided by the top session (r57-0515); still a hypothesis. Nothing in it was run, measured or tuned" | r57-0414, r57-0516, a1-0410, r57-0515 | INV:1024 (block 1020-1024); leave-behind INV:137 |
| kit.json (`kit.example.json`, `kit.node.example.json`) | UNPROVEN | "node form tested only; pytest never ran; cargo form NO-EVIDENCE"; "caveat in the file: 'These defaults are for pytest and were NOT run: Python is not on the PC the kit was built on'" | README; check-clone; parallel.test.mjs | INV:565, 568 |
| Parallel test files side by side with shards | PROVEN | "benefit: measured (hc1-0100, r57-0159; one run each, one repository, one machine)"; "to port: cargo test is per crate or binary ... re-measure with `kit-check --measure`" | r57-0103, hc1-0100, r57-0159, r57-0167 | INV:888-890 (block 882-890); INV:109 |

### A5. Lean agents

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| lean-read | PROVEN | "benefit: measured (t9-0101, n=1 first call, 76 %); whole-session saving unmeasured (lc2-0501...)" | t9-0101, r58-0102, lce-0100, lce-0600 | INV:656-657 (block 650-657); INV:104 |
| lean-locate, lean-extract, lean-collect, lean-run, lean-build, lean-analyse, lean-refute (one block, 7 files) | UNPROVEN | "UNPROVEN (definitions only; no record of their individual use or measurement)"; INV:1291: "lean-read PROVEN; the other seven definitions UNPROVEN" | t9-0101 (lean-read only), lc2-0501 | INV:664 (block 659-664); INV:1291; rule INV:1169 |
| fixflow-* agents (12) | KNOWN-BAD | "withdrawn from REPO's own sessions by owner ruling r57-0036; load cost measured r57-0155"; "DO NOT PORT" | r57-0036, hc1-0105, r57-0155 | INV:672 |

### A6. Lane / queue

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| lane.mjs (JS queue) + recorder.ps1 governor | KNOWN-BAD | "superseded by kit-queue; design faults and an inert governor recorded; it did run 780 commands, r57-0127" | c1-0103..0106, b1-0102..0107, bp-0101, r57-0127, r57-0134, r57-0518 | INV:903 (block 899-903); leave-behind INV:125 |
| land.mjs (`research-tree/tools/land.mjs`) | not rated as its own block; named as "JS original" of kit-unit | INV:535 "JS original `research-tree/tools/land.mjs`"; INV:906; method block "Several writers" PROVEN INV:909 ("benefit: unmeasured") | r57-0128, r57-0167 | INV:535, 906-911 |
| coordinator (as a lane/queue component) | not rated as a component in INV | no block of that name; the coordinator-related rated items are window-ceiling coordinator form (INV:212, PROVEN hook; strict hard line loosened, INV:124) and rule "The coordinating session only coordinates", UNPROVEN (ruling) INV:1187 | r57-0008, r57-0056, K13, r58-0105, r58-0110 | INV:124, 212, 1187 |
| 4-slot queue (two suites in two slots; slots 2 -> 4) | PROVEN | "benefit: measured (hc1-0101 one run: 1.58x; r57-0159)" | hc1-0101, r57-0159, r57-0127 | INV:895-896 (block 892-897); rule INV:1208 "PROVEN (one machine; above 4 not measured)" |
| Declared widths WIDTHS.md | PROVEN | "benefit: unmeasured"; "ld5-0103 (WIDTHS.md declared no width; only the app's 20 was ever enforced)" | t8-0108, ld5-0103, t8-0500 N9 | INV:916-917 |
| App limit of 20 concurrent helpers + `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` | PROVEN | "benefit: unmeasured (platform fact, not a gain)" | t8-0109, t7-0603, r57-0157 | INV:922-923 |
| Several writers: unit copies + one-at-a-time landing + skeleton-first | PROVEN | "benefit: unmeasured (width counted, time gain only estimated; RUST-REVIEW-2026-12-01 says coordination cost about equals building)" | r57-0128, r57-0167, w1-0100 | INV:909-911 |
| Five parallel Sonnet readers | PROVEN | "benefit: measured (r57-0115, n=1; t7-0115 cache sharing)" | r57-0115, t7-0115, r57-0603 | INV:927-928 |
| Helper `isolation: "worktree"` default | KNOWN-BAD | "KNOWN-BAD (as default for hook coverage)" | hc1-0102, r57-0156 | INV:932 |

### A7. journal.mjs and library

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| journal.mjs + journal-rules.mjs | PROVEN | "benefit: unmeasured"; "to port: only with the whole library"; bad part AUDIT-2 M06, M11, M12, M14 | t8-0113, t8-0104, lb4-0133, lb4-0700, lf-0600, t7-0607 | INV:827-829 (block 821-829) |
| Journal store and rules | PROVEN | "benefit: unmeasured (only findability measured: recall test 5, 9/10, 2026-12-04)" | t8-0113, r57-0151, r57-0152, lf-0800..0807, r58-0800..0803, t7-0800/0801 | INV:817-819 |
| board.mjs + INDEX.md + board pages | PROVEN | "benefit: unmeasured"; bad part AUDIT-2 M04, M07 | recall tests, fill-1-report | INV:837-839 |
| library/lookup.sh | PROVEN | "benefit: unmeasured (findability only)"; bad part AUDIT-2 M08, recall-test-5 Q7 | recall tests 1-5 | INV:848-850 |
| doc-catalogue.mjs | PROVEN | "benefit: unmeasured" | AUDIT-2 | INV:857-858 |
| reader-prefixes.txt | PROVEN | "benefit: unmeasured" | r57-0130, AUDIT-2 M10 | INV:864-865 |
| Library backfill by Haiku extractors | PROVEN | "benefit: measured (fill-1-report: 0 wrong figures in 733 hand-read; one fill...); token plan KNOWN-BAD (lce-0600)" | fill-1-report, r57-0130, lce-0700, lce-0600 | INV:871-872 |
| Library transplant advice (shortlist row) | n/a | "needs edits (adopt whole or nothing) | node scripts, not Rust; new prefix; do not copy the 5,979 records" and leave-behind "only if the new project wants a record library" | AUDIT-2 | INV:108, 134 |
| library-coverage.mjs | PROVEN | "its headline figure is KNOWN-BAD as a depth measure (AUDIT-2 M01)" | lb4-0700, AUDIT-2 | INV:786-788 |
| record-gaps.mjs, footprint-check.mjs | UNPROVEN-NO-EVIDENCE | "neither name appears in any record" | ld1-0110 | INV:793 |
| check-record.mjs | UNPROVEN | "UNPROVEN (tests only; effect on ordinary work untested)" | lb4-0136, AUDIT-2 M02/M03 | INV:763 |
| check-commit.mjs | PROVEN | "benefit: unmeasured"; bad part r57-0518 | t8-0113, r57-0152, r57-0164, r57-0160 | INV:744-746 |
| tools/git-hooks/pre-commit, commit-msg | PROVEN | "benefit: unmeasured" | r57-0151, hc1-0108, r57-0842 | INV:753-755 |
| promote.mjs | PROVEN | "benefit: unmeasured" | r58-0104 | INV:779-780 |
| check-got.mjs, check-hypothesis.mjs | UNPROVEN | "UNPROVEN (self-tests only)" | r58-0027, lb1-0700 | INV:771 |
| ensure-tier-hook.sh | UNPROVEN | "UNPROVEN (described; no run record)" | r57-0026, r57-0122 | INV:801 |
| restore_artifacts.py, verify_extraction.py | UNPROVEN-NO-EVIDENCE | | | INV:805 |
| `.claude/commands/monitor.md`, `launch.json` | UNPROVEN-NO-EVIDENCE | "no library record names either file" | | INV:732 |

### A8. harness-kit-v2 and other designs

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| harness-kit-v2 | UNPROVEN | "README 'Nothing in this folder is built. Nothing was run or tested.'" | r58-0200, lc3-0501, lc2-0410, kd1-0400 | INV:1018 (block 1014-1018) |
| Router v2 | UNPROVEN | "pass rates by model and effort are not measured" | r57-0421, r57-0041, r57-0422 | INV:1030 |
| Context / B+ tree / session-tree designs, research tree | UNPROVEN | | r58-0200, r58-0603, r57-0172, r57-0185, r57-0188, r58-0600 | INV:1035 |
| Enforcement table (seven checks ranked, unbuilt) | UNPROVEN | | t8-0501 | INV:1039 |
| Unbuilt small mechanisms | UNPROVEN | | lf-0600, r58-0500 item 4, lb7-0600, r57-0417, r57-0178 | INV:1043 |

### A9. Env / settings items and other mechanisms

| Component | Rating | Reason | Record ids | path:line |
|---|---|---|---|---|
| env `CLAUDE_CODE_FORK_SUBAGENT = "0"` | UNPROVEN | "UNPROVEN (documented and probed once; no gain recorded; no later record of effect)"; "SPEEDUPS: 'probed once, no gain'" | r57-0157, r57-0158, hc1-0112 | INV:157-158 |
| `skillListingMaxDescChars = 1` | PROVEN | "benefit: measured (t9-0100, n=1 start)": first call 57,133 -> 50,846; "plugin skills only disappear by switching plugins off" (INV:165) | t9-0100, t7-0118 | INV:165-168 |
| `skillOverrides` 13 FixFlow skills "off" | PROVEN | "benefit: measured (hc1-0105, n=1 session)"; "unproven part: whether a new session starts ~8,000 tokens lighter (hc1-0502 open)"; "to port: technique only" | hc1-0105, r57-0155, r57-0036, hc1-0502 | INV:177-179 |
| `permissions.deny` 12 `Agent(fixflow-*)` | PROVEN | "benefit: measured (hc1-0105, n=1)"; "to port: technique only" | hc1-0105 | INV:188-189 |
| `autoCompactWindow` (`modelSettings.<model>.autoCompactWindow`) | not rated as its own block | In window-ceiling "to port": "add `modelSettings.<opus id>.autoCompactWindow` (kit's setup writes 400000 for `claude-opus-5-5`) or the Opus ceiling is never applied" (INV:216); "none in REPO settings: relies on family default; Opus has none, so no cap for Opus unless set" (INV:214); failure-mode mitigation "kit setup writes `autoCompactWindow` 400000 for Opus only where absent ... (r58-0112)", "status of mitigation: PROVEN-level only in tests (clean-clone passed; macOS/Linux not run)" (INV:1141-1142); REPO settings: "It has no `model`, no `permissions.allow`, no `statusLine`, no `modelSettings`" (INV:148) | r58-0112 | INV:148, 214, 216, 1141-1142 |
| Plugin/skill pruning (enabledPlugins, deniedMcpServers, disableClaudeAiConnectors) | not rated in INV | INV:148 lists REPO's top-level keys as `env`, `skillListingMaxDescChars`, `skillOverrides`, `permissions` (only `deny`), `hooks`; no plugin keys named. Skill-overload failure mode INV:1089-1091 lists mitigation "skillListingMaxDescChars 1, skillOverrides off + deny, lean-* agents, a short start text" | t9-0100, t9-0101, hc1-0105 | INV:148, 1091 |
| Test sharding | PROVEN | see A4 "Parallel test files side by side, with shards": "benefit: measured (hc1-0100, r57-0159...)" | hc1-0100, r57-0159 | INV:888-889 |
| `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` | PROVEN (inside the 20-helper block) | "env raises it" | t8-0109 | INV:921-923 |
| Counting script after each step | PROVEN | "benefit: measured (r58-0119, 1 wave)" | r58-0119, lf-0105 | INV:941-942 |
| Helper-wait / shell-call rule | UNPROVEN | "UNPROVEN (problem measured; fix never piloted)" | t9-0102, t7-0501, r57-0176 | INV:947 |
| Cache keep-alive; lean prefix | UNPROVEN | | t7-0114, t7-0400, r57-0421 | INV:951 |
| Drop stale reads (L5) | KNOWN-BAD | "net loss on the meter in every project" | t7-0120..0124 | INV:955 |
| Shared library of earlier helper results | KNOWN-BAD | "0 conclusions worked out again" | t7-0125, t7-0126 | INV:959 |
| "Done" checks tried and null | KNOWN-BAD | | t7-0101, t7-0105, t7-0108 | INV:963 |
| Other tried and null (graph store, embeddings, card run, snapshot-before-compaction) | KNOWN-BAD | | RESULTS section 4, t7-0104 | INV:967 |
| Split reading over five small-window readers | UNPROVEN (computed) | | lce-0600 | INV:971 |
| Effort levels per kind | UNPROVEN | "designed only" | r57-0207, r57-0206, r58-0105 | INV:1002 |
| Agent-definition `model` pin | UNPROVEN | "documentation only ... never tried here" | r57-0108, r57-0609 | INV:1006 |
| Fable for orchestrators of orchestrators | UNPROVEN | rulings | r57-0035, r57-0021, t7-0130, r58-0001, r58-0074 | INV:1010 |
| FixFlow skills (13) | KNOWN-BAD | | r57-0036, hc1-0105, r57-0155, t7-0118 | INV:683 |
| Design skills table fp1-0003 | UNPROVEN | "ruling; enforcement tested only" | fp1-0003, fp1-0002, fp1-0004, fp1-0600 | INV:694 |
| Worker skills (nine) | UNPROVEN | "ruling; no record of an effect" | wk1-0001, r58-0071 | INV:700 |
| rust-best-practices, ms-rust-guidelines, 5 Tauri/Wasm skills, RSK1/RSK2 candidates | UNPROVEN (each) | "no measured benefit" | lb7-0134..0137 | INV:707, 712, 717, 722 |

INV cross-cutting statements usable as context: shortlist INV:87-115 ("PROVEN here means 'worked in real use in REPO', not 'saved tokens or time'", INV:81); leave-behind INV:119-140 (names design-gate, got-reminder, hypothesis-gate, journal-watch "UNPROVEN and owner-method-specific" INV:132; owner-guard, owner-report, plan-gate, floor-gate, unit-gate, builds.json, migration-gate, hypothesis-gate "REPO / owner / Rust-move specific" INV:133; harness-kit-v2, DECISION-RULE-v2, router v2 "not built" INV:137); rule counts INV:60-66; installer warnings INV:72-77 (hard-coded absolute REPO path in every hook command; hooks read the app transcript layout; binds from next message).
Records about each hook's benefit: INV:21 and INV:56 ("Every hook is `benefit: unmeasured` (lc2-0501)"). Rating of the Rust-kit-wiring rules: "Hook added in the same message..." INV:1162 PROVEN; "Tier hook in every folder" INV:1164 UNPROVEN.

## Part B. INSTALL-RECORD.md (`docs\harness\INSTALL-RECORD.md`)

Status, INSTALL-RECORD.md:3: "Session 03 harness-install. Status: complete, placed and live. The orchestrator placed the staged files at 2026-12-05 00:07 UTC".

### B1. Installed (INSTALL-RECORD.md:13-26 items table; source root `C:\Users\User\Documents\projects\harness-engineering\.claude`, INSTALL-RECORD.md:11)

| Item | Installed | Condition recorded | line |
|---|---|---|---|
| I-1 | `skillListingMaxDescChars = 1` | "in the live settings; kept in the staged file" | 15 |
| I-2 | `hooks\window-ceiling.mjs` + test | edited copy (staged hash `CD0D...C609`) | 16-17 |
| I-3 | `hooks\tier-hook.mjs` + test | "installed unedited (refusal text naming `bash tools/ensure-tier-hook.sh` stays)" | 18-19 |
| I-4 | `hooks\tier-routes.json` | "n/a (data rewritten)" | 20 |
| I-5 | `hooks\count-gate.mjs` + test | edited copy (staged `25A0...4F44`) | 21-22 |
| I-6 | `hooks\creep-gate.mjs` + test | "installed unedited ('CLAUDE.md rule 8' text stays; owner escape unavailable, `library/journal` absent)" | 23-24 |
| I-7 | `agents\lean-read.md` | "installed as is (final)" | 25 |
| (skills) | 18 files of six Rust skills | "all 18 identical" to source | 90-113 |
| (settings) | `hooks.PreToolUse` only: window-ceiling `*`, tier-hook `*`, count-gate `Agent|Task|SendMessage`, creep-gate `Agent|Task` | line 84 | 84 |

### B2. Left out, with the reason given

- I-8 record-guard: INSTALL-RECORD.md:26 "left behind under C7, below"; :65-67 "Condition (b) fails. Source `record-guard.mjs` L25-27 and L1071 (`if (tool === 'AskUserQuestion') checkQuestions();`...): clause (3), refuse any AskUserQuestion not starting `approve:`, `cap:` or `fact:`, is code that depends on no file and would be active here. Not copied; no `protected-sources.json` written."
- INSTALL-RECORD.md:117 "Not copied": "`fanout-gate.mjs` (C6), `library-start.mjs` (C8), `record-guard.mjs` (I-8), every other hook, `selftest.mjs`, `hook-under-test.mjs` (only in a scratch folder for the test round), `builds.json`, `design-skills.json`, all other agent files, all skills, everything under `harness-kit\`."
- Reasons recorded elsewhere (ORCHESTRATION.md section 16, read in full): C6 "not installed; the limit line, cap and meter reading stay written rules" (ORCHESTRATION.md:337); C7 "installed only if the protected list is a data file alone and REPO-only clauses are inert; likely left behind" (:338); C8 "not installed; `CLAUDE.md` (session 06) points every session at this document" (:339); C13 "`env.CLAUDE_CODE_FORK_SUBAGENT = "0"` (UNPROVEN) | left behind" (:344); C14 "only `lean-read` installed" (:345).
- Hooks with no record of install or reason in INSTALL-RECORD.md (only the blanket "every other hook", line 117): owner-guard, owner-report, plan-gate, design-gate, hypothesis-gate, migration-gate, floor-gate, unit-gate, got-reminder, journal-watch; the kit programs ("everything under `harness-kit\`", line 117); the other seven lean agents ("all other agent files", line 117).

### B3. Path/logic changes recorded

- Heading, INSTALL-RECORD.md:28: "Hook edits, before/after (path constants and data only; logic unchanged)".
- window-ceiling.mjs (:30-34): L98 `resolve(root, 'research-tree', 'build')` -> `resolve(root, '.harness')`; L103-107 deleted `OWN_ID = 'r58-0074'`, the comment line and the entry `'9337d7a9-2c82-42d3-ad4f-f5f907964c6e': Object.freeze({ hard: 750_000, ruling: OWN_ID })`, leaving `export const SESSION_LINES = Object.freeze({\n});`; L274-276 regexes `research-tree/build/...` -> `/^\.harness\/[a-z0-9-]*state\.md$/`, `/^\.harness\/briefs\/[^/]+\.md$/`, `/^\.harness\/units\/.+/`; "Kept: `side-session-notes` path (L271); `WINDOW_CEILING_STRICT` not set."
- count-gate.mjs (:36): "L47 before `resolve(root, 'research-tree', 'build', 'WIDTHS.md')` after `resolve(root, '.harness', 'WIDTHS.md')`. No WIDTHS file written. Left as is: the refusal text at L147 still names `research-tree/build/WIDTHS.md`".
- tier-routes.json (:38): `version` "my-driver-1", 12 kinds (`orchestrate`, `analyse`, `refute`, `build`, `build-invariant`, `read`, `collect`, `locate`, `extract`, `run`, `test`, `large-context`), `never: ["mythos"]`; "no `design`, no `orchestrate-deep`". (Later staged v2 per ENFORCEMENT-MATRIX.md:272-284: adds `orchestrate-deep` opus; `test` haiku/low only.)
- Test edits (:40-63): window-ceiling.test.mjs 14 fixture path lines changed and 9 assertions removed (:44-55), two restored (:56); count-gate.test.mjs 4 lines changed (:58-63).
- Tests (:69-80): "Every test file imports `./hook-under-test.mjs`, a REPO file the brief forbids copying: in `My Driver` all four tests fail to start ... before and after placement." Results with the file in a scratch tree: creep-gate 36 ok; window-ceiling 122 passed 0 failed; count-gate 23 passed 0 failed 7 skipped; tier-hook 19 passed, "**1 failed**, 11 skipped (kit): `build-invariant on opus passes`".
- Refusal (:7): the app refused `Edit` on `.claude\hooks\window-ceiling.mjs` and `count-gate.mjs`; "What worked: PowerShell `Copy-Item` into `.claude\hooks\` and `.claude\agents\`."
- Settings (:84): "C9: the user's settings already has `modelSettings.claude-opus-5-5.autoCompactWindow = 400000`, so none is added." Pre-install keys: "`enabledPlugins`, `disableClaudeAiConnectors`, `deniedMcpServers`, `skillListingMaxDescChars`, `permissions.deny`" (:84).
- Open items not fixed (:129-142): N1 hook-under-test import; N2 tier-hook test failure "planner-confirmed routing departure (timeline A3)"; N4 comments naming deleted entry remain at window-ceiling.mjs L73, L102, L211; N5 refusal text naming REPO files left. DONE line :143 "DONE 2026-12-05 05:13 (audit repair applied)".

## Part C. ENFORCEMENT-MATRIX.md: rows typed U (unenforced)

Counts, ENFORCEMENT-MATRIX.md:7-18: 227 rows; U 103; C 20; T 28; A 8; H 36; R 32; "**151 are enforced by no hook** (48 text-only rows in `CLAUDE.md` or the template, 103 unenforced)". The U list: ENFORCEMENT-MATRIX.md:20. Installed hooks and what is not installed: ENFORCEMENT-MATRIX.md:26 "Not installed: fanout-gate (C6), record-guard (C7), library-start (C8), the journal, `kit-*`." Mechanical gaps the matrix names: ENFORCEMENT-MATRIX.md:18. Column 3 below = the HE hook the row's own enforcement cell names (matrix text), else "none named"; rows whose cell says "as §x" point to another row.

| Id | Rule (cut at 90 chars) | HE hook named | line and enforcement cell |
|---|---|---|---|
| §0.2 | Source copies under `docs\orchestration\source\` are never edited | record-guard (C7) | ENFORCEMENT-MATRIX.md:43 enforcement cell: none (record-guard not installed, C7) |
| §1.C1 | git in place, one initial commit, no remote, no push | none named | ENFORCEMENT-MATRIX.md:55 enforcement cell: none; the one commit is a past act (session 02) |
| §1.C2 | No session commits anything else until the user says so | none named | ENFORCEMENT-MATRIX.md:56 enforcement cell: none |
| §1.C11 | Job cap 77 M for sessions 01-10; spent + unused limits + new limit under the cap | fanout-gate (C6) | ENFORCEMENT-MATRIX.md:59 enforcement cell: none; fanout-gate not installed (C6); counting is done by a run session (`docs\h... |
| §2.3 | The coordinating session only coordinates | none named | ENFORCEMENT-MATRIX.md:63 enforcement cell: none |
| §2.4 | Sessions gather, analyse, build, verify; decisions belong to the user | none named | ENFORCEMENT-MATRIX.md:64 enforcement cell: none |
| §2.5 | A cheaper helper's verdict narrows an Opus brief, never removes the Opus work | none named | ENFORCEMENT-MATRIX.md:65 enforcement cell: none |
| §3.3 | Helpers of an Opus session run on Sonnet whatever their kind (A4) | none named | ENFORCEMENT-MATRIX.md:70 enforcement cell: none |
| §3.9 | Haiku only extracts into a fixed schema or locates; never inference or across files | none named | ENFORCEMENT-MATRIX.md:76 enforcement cell: routes allow Haiku only for `locate`, `extract`, `run`, `test` (TH:84-87) |
| §3.10 | Smaller model or lower effort wherever the output is the same | none named | ENFORCEMENT-MATRIX.md:77 enforcement cell: none |
| §3.11 | Use the lean helper type of the kind (`lean-read` only) | none named | ENFORCEMENT-MATRIX.md:78 enforcement cell: `lean-read.md` installed; nothing requires its use |
| §3.12 | A one-command job is done in the session, not a helper | none named | ENFORCEMENT-MATRIX.md:79 enforcement cell: none |
| §4.1 | Start together all work that can run together | none named | ENFORCEMENT-MATRIX.md:82 enforcement cell: none |
| §4.4 | Heavy test commands through a queue of at most 4 slots | none named | ENFORCEMENT-MATRIX.md:85 enforcement cell: none (no queue installed; a `width` line counts helper descriptions, not shell c... |
| §4.5 | No middle helper between a session and its leaf helpers | none named | ENFORCEMENT-MATRIX.md:86 enforcement cell: none |
| §4.8 | A unit is started once by one parent; agent id into the state file | none named | ENFORCEMENT-MATRIX.md:89 enforcement cell: none |
| §4.9 | Never start a helper with `isolation: "worktree"` | none named | ENFORCEMENT-MATRIX.md:90 enforcement cell: none |
| §4.10 | No Workflow-script fan-out; absent result is not "nothing found"; nothing capped silently;... | none named | ENFORCEMENT-MATRIX.md:91 enforcement cell: none; `Workflow` is not in `permissions.deny` |
| §5.4 | A limit is Q3 + 1.5 IQR of the same kind | none named | ENFORCEMENT-MATRIX.md:95 enforcement cell: none |
| §5.5 | Cap agreed first; spent + unused limits + new limit under the cap; `Cap <n> M tokens` line | fanout-gate (C6) | ENFORCEMENT-MATRIX.md:96 enforcement cell: none (fanout-gate not installed, C6) |
| §5.6 | Reserves pooled at the deciding session | none named | ENFORCEMENT-MATRIX.md:97 enforcement cell: none |
| §5.7 | Read the usage meter in an earlier message, at most 26 minutes old | fanout-gate (C6) | ENFORCEMENT-MATRIX.md:98 enforcement cell: none (fanout-gate not installed, C6) |
| §5.8 | Count tokens as input + cache creation + cache read + output; until C20 the orchestrator r... | none named | ENFORCEMENT-MATRIX.md:99 enforcement cell: none; `docs\harness\TOKEN-COUNT.md` is a run session's output, not a hook |
| §5.9 | A helper at its limit stops and reports; the parent decides | none named | ENFORCEMENT-MATRIX.md:100 enforcement cell: none (limits are not enforced while a helper runs, lf-0105) |
| §6.11 | A reviewer's brief is written by the planner side, never by the author | none named | ENFORCEMENT-MATRIX.md:113 enforcement cell: none |
| §6.13 | Start from named files; one hop; list every extra file read | none named | ENFORCEMENT-MATRIX.md:115 enforcement cell: none |
| §6.14 | Never read a file over 300 lines whole for one claim | none named | ENFORCEMENT-MATRIX.md:116 enforcement cell: none |
| §6.15 | A fact from another helper's map is context; the evidence is read by the claimant | none named | ENFORCEMENT-MATRIX.md:117 enforcement cell: none |
| §6.16 | Settled facts taken as given, may be challenged | none named | ENFORCEMENT-MATRIX.md:118 enforcement cell: none |
| §6.17 | Cite `path:line - quote`; mark each fact verified/inferred | none named | ENFORCEMENT-MATRIX.md:119 enforcement cell: none |
| §6.18 | Discovery is judgement-free | none named | ENFORCEMENT-MATRIX.md:120 enforcement cell: none |
| §6.19 | Code yields candidates; device evidence yields conclusions | none named | ENFORCEMENT-MATRIX.md:121 enforcement cell: none |
| §6.20 | Web research: record what was tried; no project name in a query; stop after two denials | none named | ENFORCEMENT-MATRIX.md:122 enforcement cell: none; `deniedMcpServers` and `permissions.deny` (settings.json:10-76) block brow... |
| §6.21 | A sentence about what code does is ruled only from code that was read | none named | ENFORCEMENT-MATRIX.md:123 enforcement cell: none |
| §7.2 | Keep or destroy: kept until the review passed and any repair landed | none named | ENFORCEMENT-MATRIX.md:125 enforcement cell: none |
| §7.5 | The state file has fixed fields; a coordinator names itself `Session <8>, kind orchestrate... | none named | ENFORCEMENT-MATRIX.md:128 enforcement cell: WC reads only the naming line (WC:237) |
| §7.7 | A successor session starts only on a user-typed turn or after one of the starter's session... | none named | ENFORCEMENT-MATRIX.md:130 enforcement cell: none (WC passes `start_session` as "successor", WC:315) |
| §7.9 | A parent never ends while its children run | none named | ENFORCEMENT-MATRIX.md:132 enforcement cell: none |
| §7.11 | A done claim is not evidence: a stronger check on the merged result | none named | ENFORCEMENT-MATRIX.md:134 enforcement cell: none |
| §7.12 | Resume: step table and journal in the output file at once | none named | ENFORCEMENT-MATRIX.md:135 enforcement cell: none |
| §7.13 | Phase close: six questions in the closing message | none named | ENFORCEMENT-MATRIX.md:136 enforcement cell: the template closing format is the brief's (outcome, path, blockers), not the si... |
| §8.3 | Split long test files and run them side by side | none named | ENFORCEMENT-MATRIX.md:139 enforcement cell: none |
| §8.7 | Reviews report only breaking faults | none named | ENFORCEMENT-MATRIX.md:143 enforcement cell: none |
| §8.8 | What a review names: version read, fail-before/pass-after, changed expectations | none named | ENFORCEMENT-MATRIX.md:144 enforcement cell: none |
| §8.9 | Verdict rules: CONFIRMED / REFUTED / UNVERIFIABLE | none named | ENFORCEMENT-MATRIX.md:145 enforcement cell: none |
| §8.10 | Three buckets: verified, open risks, refuted | none named | ENFORCEMENT-MATRIX.md:146 enforcement cell: none |
| §8.11 | Severity set by the judge, adjudications written with reasons | none named | ENFORCEMENT-MATRIX.md:147 enforcement cell: none |
| §8.12 | Analysts report every evidenced claim; the rest in a backlog | none named | ENFORCEMENT-MATRIX.md:148 enforcement cell: none |
| §8.13 | A check is shown failing once before its result is trusted | none named | ENFORCEMENT-MATRIX.md:149 enforcement cell: none |
| §8.14 | A source-reading test is a tripwire and lists what slips past | none named | ENFORCEMENT-MATRIX.md:150 enforcement cell: none |
| §8.15 | Check on the merged result | none named | ENFORCEMENT-MATRIX.md:151 enforcement cell: none |
| §8.16 | A test that fails under load is rerun alone once | none named | ENFORCEMENT-MATRIX.md:152 enforcement cell: none |
| §8.17 | Full suite only before a new dependency and at the end; undo a faulty merge | none named | ENFORCEMENT-MATRIX.md:153 enforcement cell: none |
| §8.18 | Never re-issue a mutating command after a timeout; re-check state | none named | ENFORCEMENT-MATRIX.md:154 enforcement cell: none |
| §9.1 | Two writers never edit the same file at once; landing in order through the check | kit-unit | ENFORCEMENT-MATRIX.md:155 enforcement cell: none (`kit-unit` not installed) |
| §9.3 | Contracts between parallel lines fixed in advance | none named | ENFORCEMENT-MATRIX.md:157 enforcement cell: none |
| §9.4 | Build-ahead classes (code, value, operations, evidence) | none named | ENFORCEMENT-MATRIX.md:158 enforcement cell: none |
| §9.5 | No undeclared splits | none named | ENFORCEMENT-MATRIX.md:159 enforcement cell: none |
| §9.6 | Ready to land; landing is the user's (C2) | none named | ENFORCEMENT-MATRIX.md:160 enforcement cell: none |
| §9.7 | A ruling that puts a file into a copied change is checked against that line | none named | ENFORCEMENT-MATRIX.md:161 enforcement cell: none |
| §10.6 | An app restart kills helpers and processes; long services outside a session | none named | ENFORCEMENT-MATRIX.md:167 enforcement cell: none |
| §10.7 | After a restart or outage: restart services, tell each session, check last messages | none named | ENFORCEMENT-MATRIX.md:168 enforcement cell: none |
| §10.9 | End every process you started; report memory and processor use | none named | ENFORCEMENT-MATRIX.md:170 enforcement cell: none |
| §10.10 | A parent reads a silent child's transcript tail; three times Q3 minutes means stuck | none named | ENFORCEMENT-MATRIX.md:171 enforcement cell: none |
| §10.11 | The PC must not sleep during a wave; keep-awake before each wave | none named | ENFORCEMENT-MATRIX.md:172 enforcement cell: none |
| §10.13 | Hooks bind from the next message; add one message early; new session after wiring | none named | ENFORCEMENT-MATRIX.md:174 enforcement cell: none; session 08 starts as a new session |
| §10.14 | Never start, install or reconfigure infrastructure the user owns; remove only what you cre... | none named | ENFORCEMENT-MATRIX.md:175 enforcement cell: none |
| §11.3 | Raise effort on the current tier before moving up a tier | none named | ENFORCEMENT-MATRIX.md:178 enforcement cell: none |
| §11.5 | Effort is unenforced (A9) | none named | ENFORCEMENT-MATRIX.md:180 enforcement cell: `efforts` stay in the routes file as data only |
| §12.1 | No install, download or experiment without the user's word; no project name or path in a w... | none named | ENFORCEMENT-MATRIX.md:182 enforcement cell: D1 is in `CLAUDE.md` ("no experimentation"); `deniedMcpServers` blocks listed se... |
| §12.2 | Quality first; report tokens not money; limits from measurements | none named | ENFORCEMENT-MATRIX.md:183 enforcement cell: none |
| §12.3 | Use a proven algorithm whole; literature in full; figures with their denominator | none named | ENFORCEMENT-MATRIX.md:184 enforcement cell: none |
| §12.4 | A skill or file every session loads is added only at the quality of its source (K21) | none named | ENFORCEMENT-MATRIX.md:185 enforcement cell: none; `CLAUDE.md` is kept short for this reason |
| §12.6 | User decisions gate the design work that depends on them | none named | ENFORCEMENT-MATRIX.md:187 enforcement cell: none |
| §12.8 | Questions to the user gathered by the orchestrator on one form | record-guard (C7) | ENFORCEMENT-MATRIX.md:189 enforcement cell: none (record-guard's `approve:`/`cap:`/`fact:` clause not installed, C7) |
| §13.7 | Design skills by case in the brief; parked with UI work | none named | ENFORCEMENT-MATRIX.md:196 enforcement cell: no `design` route (TH:69-72 refuses `design:`) |
| §14.1 | Limits guessed (r57-0173, r57-0170) | none named | ENFORCEMENT-MATRIX.md:198 enforcement cell: none; see §5.4 |
| §14.3 | Helper limits summed past the cap (r57-0614) | fanout-gate (C6) | ENFORCEMENT-MATRIX.md:200 enforcement cell: none (fanout-gate not installed, C6); see §5.5 |
| §14.5 | Review started in the same message as the meter reading (r57-0615) | fanout-gate (C6) | ENFORCEMENT-MATRIX.md:202 enforcement cell: none (fanout-gate not installed, C6) |
| §14.10 | False "done" claims (t7-0100, t7-0102) | none named | ENFORCEMENT-MATRIX.md:207 enforcement cell: none; see §7.11 |
| §14.11 | Unsupported figures and attributions (HI L1049) | none named | ENFORCEMENT-MATRIX.md:208 enforcement cell: none; see §6.17 |
| §14.13 | Hook misfires: retry once in the next message; loosen by refusal counts only on the user's... | none named | ENFORCEMENT-MATRIX.md:210 enforcement cell: hooks log refusals to `.claude\logs\*.jsonl` |
| §14.14 | Fail-open hooks, guard blind spots: smoke test checks each hook refuses live | none named | ENFORCEMENT-MATRIX.md:211 enforcement cell: session 08 is a test, not an enforcer |
| §14.15 | Hook added in the same message as the action (t8-0115) | none named | ENFORCEMENT-MATRIX.md:212 enforcement cell: none; see §10.13 |
| §14.18 | Flaky tests (r57-0159) | none named | ENFORCEMENT-MATRIX.md:215 enforcement cell: none; see §8.16 |
| §14.20 | Worktree helper without hooks/settings (hc1-0102) | none named | ENFORCEMENT-MATRIX.md:217 enforcement cell: none; see §4.9 |
| §14.21 | Nested helpers poll (r57-0418) | none named | ENFORCEMENT-MATRIX.md:218 enforcement cell: none; see §4.5 |
| §14.24 | Rust: clippy loops, disk, cargo lock, unapproved downloads | none named | ENFORCEMENT-MATRIX.md:221 enforcement cell: none; Phase 4 |
| §14.25 | A cut-off session does not report (API outage, SP L2077) | none named | ENFORCEMENT-MATRIX.md:222 enforcement cell: none |
| §16.A4 | Helpers of Opus sessions on Sonnet whatever the kind | none named | ENFORCEMENT-MATRIX.md:227 enforcement cell: none |
| §16.A9 | Effort levels per model; unenforced | none named | ENFORCEMENT-MATRIX.md:232 enforcement cell: efforts in the routes file as data |
| §16.B4 | EMS crossing token warnings superseded: cap first | none named | ENFORCEMENT-MATRIX.md:238 enforcement cell: none |
| §16.B7 | EMS Opus lane lead under Fable superseded: no middle helper | none named | ENFORCEMENT-MATRIX.md:241 enforcement cell: none |
| §16.B8 | EMS lane lead implements, superseded | none named | ENFORCEMENT-MATRIX.md:242 enforcement cell: none |
| §16.B9 | EMS Workflow fan-out superseded | none named | ENFORCEMENT-MATRIX.md:243 enforcement cell: none |
| §16.C1 | git in place (settled) | see as §1.C1 | ENFORCEMENT-MATRIX.md:248 enforcement cell: as §1.C1 |
| §16.C2 | No commit (settled) | see as §1.C2 | ENFORCEMENT-MATRIX.md:249 enforcement cell: as §1.C2 |
| §16.C6 | fanout-gate not installed | none named | ENFORCEMENT-MATRIX.md:253 enforcement cell: none |
| §16.C7 | record-guard not installed | none named | ENFORCEMENT-MATRIX.md:254 enforcement cell: none |
| §16.C11 | Job cap 77 M (settled) | see as §1.C11 | ENFORCEMENT-MATRIX.md:258 enforcement cell: as §1.C11 |
| §16.C14 | Only `lean-read` installed; paste the lean type's body where one is missing | none named | ENFORCEMENT-MATRIX.md:261 enforcement cell: none |
| §16.C18 | Hand-over feed fallback identity: none; the feed refuses loudly | none named | ENFORCEMENT-MATRIX.md:265 enforcement cell: none (feed built by session 09) |
| §16.C20 | How tokens are measured against the cap | none named | ENFORCEMENT-MATRIX.md:267 enforcement cell: none |

Rows of the other types that name an HE component (for context, not U): §3.11 and §16.C14 lean helper types (U rows above); §16.C13 `CLAUDE_CODE_FORK_SUBAGENT` left behind, type R (ENFORCEMENT-MATRIX.md:260); §14.23 and §16.C9 `autoCompactWindow`, type A (:220, :256); §1.C10 hand-over, type R (:58).

## Part D. My Driver `.claude\settings.json` (127 lines)

Top-level keys (file order): `enabledPlugins` (2), `disableClaudeAiConnectors` (9), `deniedMcpServers` (10), `skillListingMaxDescChars` (53), `permissions` (54), `hooks` (83). No `env`, no `modelSettings`, no `skillOverrides`, no `model`, no `permissions.allow`.

### D1. Hooks wired

| Event | Matcher | Command | line |
|---|---|---|---|
| PreToolUse | `*` | `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/window-ceiling.mjs"` | settings.json:86, 88 |
| PreToolUse | `*` | `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/tier-hook.mjs"` | 92, 94 |
| PreToolUse | `Agent|Task|SendMessage` | `node ".../.claude/hooks/count-gate.mjs"` | 98, 100 |
| PreToolUse | `Agent|Task` | `node ".../.claude/hooks/creep-gate.mjs"` | 104, 106 |
| SessionStart | `*` | `node ".../.claude/hooks/handover-feed.mjs"` | 112, 114 |
| PostToolUse | `Write|Edit` | `node ".../.claude/hooks/handover-feed.mjs"` | 120, 122 |

(INSTALL-RECORD.md:84 records only the four PreToolUse entries as installed by session 03; the SessionStart and PostToolUse `handover-feed.mjs` entries are not in INSTALL-RECORD.md. `handover-feed.mjs` is not an HE hook name in INV's list; it is in `.claude\hooks\`. HANDOVER-FEED.md exists in `docs\harness\`, 223 lines, not read.)

### D2. Env variables

None. No `env` key in settings.json (checked lines 1-127). (INV:157: HE's REPO sets `env.CLAUDE_CODE_FORK_SUBAGENT = "0"`; INSTALL-RECORD/ORCHESTRATION C13 "left behind".)

### D3. Token / context / skill / plugin keys

- settings.json:53 `"skillListingMaxDescChars": 1,`
- settings.json:2-8 `enabledPlugins`: `"plugin_0155zZVATbJU3jHUmPP9NvMC@claude_ai": false` (3), `"plugin_01AYHYqVLaZRH2Vi6aHgDwEw@claude_ai": false` (4), `"plugin_01FTLa86dhbVJ3HB1LdHdhN7@claude_ai": false` (5), `"plugin_01VTbvGZYaCVU2CNSvhDCnkg@claude_ai": false` (6), `"onrecord@skills-dir": false` (7).
- settings.json:9 `"disableClaudeAiConnectors": true,`
- settings.json:10-52 `deniedMcpServers`: 41 `serverName` entries: claude-in-chrome, computer-use, scheduled-tasks, mcp-registry, visualize, claude-artifacts, Claude_Browser (11-17); `plugin:data:` bigquery, databricks, definite, hex, snowflake (18-22); `plugin:engineering:` datadog, github, gmail, google calendar, pagerduty (23-27); `plugin:product-management:` amplitude, amplitude-eu, asana, atlassian, clickup, figma, fireflies, gmail, google calendar, intercom, linear, monday, notion, pendo, similarweb, slack (28-43); `plugin:engineering:` asana, atlassian, linear, notion, slack (44-48); `plugin:data:` amplitude, amplitude-eu, atlassian (49-51).
- settings.json:54-82 `permissions.deny` (25 entries): `mcp__113b1719-e6d5-4a5b-8fb2-5fa3ff110abe`, `mcp__697b328d-dc3d-4d7c-a908-3d1d5f24d9c2`, `mcp__1a59c906-04da-521d-bda7-7f71b9f9e01c` (56-58); `mcp__claude-artifacts`, `mcp__claude-in-chrome`, `mcp__computer-use`, `mcp__mcp-registry`, `mcp__scheduled-tasks`, `mcp__visualize`, `mcp__Claude_Browser` (59-65); `NotebookEdit`, `DesignSync`, `CronCreate`, `CronDelete`, `CronList`, `RemoteTrigger`, `PushNotification`, `ScheduleWakeup`, `McpTaskCheck` (66-74); `ListPlugins`, `SearchPlugins`, `SuggestPluginInstall`, `SuggestSkills`, `ListSkills`, `SearchSkills` (75-80).
- No `Agent(...)` deny, no `skillOverrides`, no `modelSettings`/`autoCompactWindow` in this file (the user-level setting is cited at INSTALL-RECORD.md:84).

### D4. Pruning docs: which settings they apply (context-pruning.md; context-pruning-verification.md)

- context-pruning.md:7-8: "v1 ... verified in a fresh session ...: 28 of 39 items gone, but the four account plugins (skills and MCP servers) and the computer-use instruction block were still present"; v2 staged `docs\plan\staged\settings.pruning-v2.json`.
- :89 "Only pruning keys are present: no hooks, no `model`, no `env`, no permission mode or `allow` rules."
- :168 v2 "Replaces the eight wrong plugin keys with the four `@claude_ai` ids, keeps `onrecord@skills-dir`, adds the 26 exact `plugin:*` server names to `deniedMcpServers`" (SHA-256 `F2B1195B...DA1B`); :190 "This proves `deniedMcpServers` works on plugin servers in the desktop app. It does not prove the plugin ids: the skills remain."
- :193 v3 SHA-256 `4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E` = v2 plus 8 `deniedMcpServers`; this hash equals the pre-install file hash in INSTALL-RECORD.md:84.
- :196 "Not confirmed: that the `plugin_...@claude_ai` ids are correct ... the plugins still load, so they are either wrong or ignored."
- Keys the docs say do not reach the target: :66 `disableClaudeAiConnectors` "Docs state it does not reach the desktop app's local sessions"; :67 "`skillOverrides` does **not** apply to plugin skills"; :162 "`syncClaudeAiPlugins: false` and `syncClaudeAiSkills: false` are honoured only in user, local or managed settings; a `false` in `.claude/settings.json` is ignored".
- Applied-to-session verification: context-pruning-verification.md:253 "a brand-new session started after the corrected `My Driver\.claude\settings.json` was placed (SHA-256 F2B1195B...)"; saving estimate context-pruning.md:~"about 22,000 tokens per session (range 19-25K)" (an estimate, chars/4, :9 "All token figures are estimates").
- `.claude\hooks\` list: count-gate.mjs, count-gate.test.mjs, creep-gate.mjs, creep-gate.test.mjs, handover-feed.mjs, handover-feed.test.mjs, tier-hook.mjs, tier-hook.test.mjs, tier-routes.json, window-ceiling.mjs, window-ceiling.test.mjs. `.claude\agents\`: lean-read.md.

## Not read or not complete

- INV sections 3 (failure modes, L1045-1148 only titles and L1139-1145 via grep), 5 (Rust rules, L1237-1282), 7 (evidence index, L1319-1725) not read; INV 2.7-2.8 partly read.
- context-pruning-verification.md (334 lines) read only by grep for verdict lines; context-pruning.md sections 1-8 read by grep only.
- docs\harness\HANDOVER-FEED.md and the other docs\harness files not read (not in the source list).
- Record ids were not looked up (HE record book is not in this project).

DONE Sat Dec  5 13:37:39 PST 2026
