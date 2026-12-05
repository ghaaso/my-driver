# pa-parallel: HE parallelisation and token-saving facts (no verdict)

HE = C:\Users\User\Documents\projects\harness-engineering. SP = harness-kit\parallel\SPEEDUPS.md. DR = harness-kit\parallel\DECISION-RULE-v2.md. PT = harness-kit\parallel\parallel.test.mjs. Note: kit.example.json and kit.node.example.json are NOT at the HE root; they are at harness-kit\parallel\ (HE root read returned "File does not exist"). Lookups run: 20 (r57-0128, 0103, 0127, 0159, 0115, 0168, 0173, 0155, 0417, 0414, 0415, 0841, 0170, t1-0108, r57-0171, 0158, 0150, 0813, 0838, 0032). Records not looked up (in SP sources list or cited) are marked "not looked up". Applicability line: ORCHESTRATION.md (My Driver) is read; it says at its §3 "Every HE figure comes from one repository on one Windows PC in November 2026" (ORCHESTRATION.md:21).

Global source statements on scope
- SP:3 — "Every figure carries a mark: measured (a log, a run or a count shows it), computed (arithmetic from measured figures, shown), estimate (a judgement, shown, not run) or designed (written down, not built or not run)."
- SP:385-387 — "Parallel work saves time, not tokens. In turn or side by side costs about the same; tokens are saved by small windows." / "Several writers do not help research. Every reader writes its own file, so the method saves nothing there; it would shorten only the pilot's fix round, 3 h to 1.2 h (computed, not built)." / "Nothing has run for real. The pilot is the first real run of the tree."
- SP:389 — "Only designed: the router, the chosen research plan, the unattended run, the testing policy and the decision rule's numbers. Probed once, no gain: helpers started in the background (r57-0158)."
- SP:390 — "One test is flaky under full load (stop.test FX-CLOSE)."
- SP:384 — "The build's tokens. 908 M used against 397 M planned, 2.3 times (measured, r57-0170)."
- The source is silent on Rust builds as such; the measured work is the research-tree (node `--test`) suite, not Rust (cargo) builds. Quoted where relevant below. "Document/research sessions": see items 1, 7, 18.

## Summary table SP:14-47 (the source's own groups; items below numbered by the order SP names them)

---
## SPEED-UP 1. Several writers on one file (own worktree copies + skeleton + land.mjs)
- Source lines: SP:18, SP:49-86.
- Says: SP:59 "Give each builder its own copy of the repository (a git worktree, about 20 of them). Each fills in only its own steps." SP:61 "one script, `land.mjs`, lands every finished unit in one fixed order. It merges the unit, runs the tests of the files that unit touches, and undoes the merge if they fail." SP:63 "The classical name is optimistic concurrency".
- Saves: SP:18 table "3 units at once -> 7 builders at once; 2.3 times as many; about 1 h of the build; width measured, time estimate". SP:53 "only 3 of the 14 units could be built at once. With one writer per function or block, 7. Only by statement, and only with the change 0b built first, 8 (measured count from the change list, r57-0128)". SP:84 "at most about 1 hour to the 6.5 hours of the fixes ... The gain is small because after the first batch only two units were ready at once." Denominator: 14 units, 20 shared places. 25 landings tried (SP:78): 20 landed, 2 merge conflicts (1.03 M and 3.4 M tokens to repair), 3 undone by failing tests (one fix 6.1 M tokens).
- Record: r57-0128 status measured; "3 can be built at once if each file has one writer ... 7 if each function or block has one ... 8 ... only when places are split down to statements and 0b is built first"; "20 places (9 separate entries or keys, 7 ordered sequences, 4 the same statements); counted from the change list, not from diffs." Other ids in text: r57-0415 (below), landings.jsonl (file).
- Status in source: SP:86 "What is not proven. The method came from the literature and worked once, on one repository. The papers disagree about copies against one writer (59.1 against 53.1 % in one, 63.8 against 66.4 % in another, r57-0415)." SP:47 / DR table: designed for the rule; SP:18 "width measured, time estimate".
- Needs: git worktrees (copies), a skeleton change, "land.mjs" (SP:61, node script, in the research-tree build); the kit equivalent is Rust programs `kit-unit` (PT:1-2) reading `.harness/kit.json` (see config section). `kit-unit` is "on trial, run only in its tests" (ORCHESTRATION.md:200 quoting KR K8; not re-verified in HE).
- Applies to: code builds (SP:59 "builder", "tests of the files that unit touches"). Research/documents: SP:387 "Every reader writes its own file, so the method saves nothing there". Rust builds: source silent (test runner in SP is node --test).

## SPEED-UP 2. The test suite (files side by side, queue 4 slots, self-test sharded)
- Source lines: SP:19-21, SP:88-96.
- Says: SP:92 "Run 8 test files at once; set the queue to 4 slots after 4 files at once each took only 1.06 to 1.15 times their time alone; cut the slowest file, the self-test (31 tests, 221 s alone), into 4 shards by test name and run them together."
- Saves: SP:19 "596 s -> 264 s, 2.3 times, measured"; SP:20 "221 s -> 67-70 s, 3.2 times"; SP:21 "596 s -> 120.4 s, 5.0 times". SP:96 "processor 59 % average, 93 % peak, free memory above 11.8 GB, all tests passed"; "Two whole suites at once took 334 s each, 1.58 times the throughput of one"; "Not measured: above 4 at once, repeat runs." Denominator: the tree's suite of 1,018 tests (965 pass, 53 skipped).
- Records: r57-0103 measured: "1,018 tests: 965 pass, 53 skipped because they need the real app) took 596 s with one test file at a time (--test-concurrency=1), peaking at 494 MB working set ... 3 of 24 threads busy on average; one run only, side-by-side files untested". r57-0159 measured: "4 test files ... each took 1.06-1.15 times their time alone (c_eff 3.67 of 4; processor mean 25.9 %, peak 48.6 %; at least 13.1 GB free), so the lane's capacity was set to 4 ... selftest.test.mjs (31 tests, 221 s alone) splits into 4 --test-name-pattern shards that run at once in 67-70 s ... full suite as 25 files at --test-concurrency=8 beside the 4 shards took 120.4 s ... against 264 s and 596 s before. Once, status T1 failed at 4 at once and passed alone twice. Above 4 at once not measured."
- Status: measured (SP:19-21; r57-0103/0159). SP:96 flaky test listed.
- Needs: node `--test` with `--test-concurrency`, a queue script (tree: research-tree/tools/lane.mjs, per r57-0127); kit equivalent `kit-check` + `kit-queue` crate, config keys test_files, check_one, check_one_timeout_s, check_all, queue_slots, shards (below). Test runner required: yes ("--test-name-pattern shards").
- Applies to: code builds with a test suite. Documents/research: source silent. Rust (cargo) builds: source silent; kit.example.json defaults are for pytest "and were NOT run" (kit.example.json:2).

## SPEED-UP 3. The heavy-command queue (2 then 4 slots)
- Source lines: SP:22, SP:98-106.
- Says: SP:100 "Every heavy command goes through one queue script. Its log of 780 commands shows 365 minutes of running and about 177 minutes of waiting. Two ran at once for only 41 of 324 minutes". SP:102 "Raised the slots from 2 to 4, the script's maximum".
- Saves: SP:22 "177 min waiting in 780 commands -> 4 at once at 3.67 of 4; 92 % of perfect; measured; waiting after not measured". SP:106 "Whether the waiting fell was not measured after the change."
- Records: r57-0127 measured: "queue script, research-tree/tools/lane.mjs, whose number of slots is read from research-tree/lane/capacity.txt (default 1, at most 4); the file holds 2. Over the 780 commands ... they ran 365 minutes and waited about 177 minutes ... two ran at once for 41 of the 324 minutes ... never three; the log holds times only, no memory or tokens." r57-0159 (above).
- Status: measured; waiting-after not measured (SP:22,106).
- Needs: queue script / `kit-queue`; kit.json key queue_slots; "Never above the processor count" (kit.example.json:28).
- Applies: heavy test commands in code builds; ORCHESTRATION.md:102 uses it as the 4-slot rule. Research/document sessions and Rust: source silent.

## SPEED-UP 4. Build helpers side by side
- Source lines: SP:23, SP:108-116.
- Says: SP:112 "The root session started each unit as soon as it was ready, in its own copy, and its blind reviewer without waiting for the rest."
- Saves: SP:23 "about 990 helper-min in turn -> 547 min by the clock; 1.8 times; computed". SP:116 "1.81 helpers running on average, 8 at most ... Helper-minutes are 1.81 x 547 = about 990 ... computed; assumes helpers take as long alone as together". Denominator: 14 units, 65 helper runs, 547 min. SP:110 "In turn they would have taken about 16.5 hours."
- Records: none given for this item in SP (gate log, STATE.md). r57-0170 (build tokens) measured: "All tokens in the build's window ... 997.1 M ... The build 907.7 M ... the roots 154.1 M of it (17 %)... The parts the plan priced at 397 M ... used 907.7 M, 2.3 times".
- Status: computed (SP:23).
- Needs: root session starting helpers; width gate log; no program named (count-gate in HE per ORCHESTRATION.md:101, not in SP).
- Applies: code builds with units. Source silent on documents and Rust.

## SPEED-UP 5. Model-check runs in parallel
- Source lines: SP:24, SP:118-126.
- Says: SP:122 "Ran them through the queue, at most three at once."
- Saves: SP:24 "4,989 s of run time -> 2,820 s; 1.8 times; computed". SP:126 "4,989 s of run time finished in 47 minutes (2,820 s): 1.77 times (computed from measured figures, r57-0168)". Denominator: 28 runs and 3 reruns.
- Record r57-0168 measured: "28 runs and 3 reruns ... each through the lane under 1,450 s, 4,989 s of run time in 47 min, at most three at once, free memory 12.7 to 14.3 GB, none waited for memory ... Helpers used 87.4 M tokens against 34.8 M planned (2.5 times)".
- Status: computed from measured figures.
- Needs: queue; a model-checking program (not named here). Applies: tree-specific model check; source silent for others.

## SPEED-UP 6. Readers side by side
- Source lines: SP:25, SP:128-136.
- Says: SP:132 "Started several Sonnet readers at once, each on its own source and its own file."
- Saves: SP:25 "not run in turn -> 5 readers, 4 min, 767 K tokens; none to state; measured, no baseline". SP:136 "Five readers used 767 K tokens in 4 minutes, under one point of the week (measured, one trial, r57-0115). There is no one-at-a-time run beside it, so it shows cost, not saving. For the planned research run the analysis computes it: a field's readers 22-37 minutes at once against 48-110 in turn; seven fields at three at once 2.8-6.0 h against 13.7-21.1 h (computed, not run). Splitting the reading over five readers also costs fewer tokens, 13.9 M against 33.2 M for one reader (computed); that comes from the split, not from running at once."
- Record r57-0115 measured: "Five Sonnet readers started together used 767,000 tokens in four minutes and less than one point of the week's usage (one trial, 2026-11-18)."
- Status: measured (cost, one trial); time saving computed, not run.
- Needs: no program; separate output file per reader (SP:134 "Readers write different files"). Applies: research/document sessions (SP:132 "first literature wave and in round 3 (four lanes)"). Code/Rust: source silent.

## SPEED-UP 7. The testbed's parallel check (earlier project)
- Source lines: SP:26, SP:138-146.
- Says/saves: SP:146 "855 s to 284 s, 3.0 times (measured, HARNESS-BOTTLENECKS-2026-11.md) ... This is another repository; it is evidence, not a tool." Also "Linux container run took 230 s against 367 s on Windows, 1.6 times, but is not the gate".
- Record id: none (file). Status: measured. Needs: not stated. Applies: code (clinic testbed); source silent otherwise.

## TOKEN-SAVING 8. Finding the sink: the re-read window
- Source lines: SP:27, SP:150-158.
- Says: SP:158 "97 % of tokens are re-reads; output is 0.75 %. In FixFlow 47 % was the fixed prefix of many small windows; in the clinic project 74 % sat in one big main window. The guide's answer: small windows, fresh helpers, hand-over. Measured."
- Figure denominator: SP:154 "35,834 calls of two other projects, once per message id (t1-0108); an independent re-measurement agreed within 0.3 %."
- Record t1-0108 status observed: "97 % of all tokens re-read a window already there, and token use is calls times window size (transcripts of two other repositories, 35,834 API calls)."
- Status: measured (SP) / observed (record). Needs: token counting from transcripts (tools/tokens-self.mjs, SP:214). Applies to all sessions (source: window size generally).

## TOKEN-SAVING 9. Hand-over through files, three roots in turn
- Source lines: SP:28, SP:160-168.
- Says: SP:164 "at its ceiling the work passes to a fresh session through files (r57-0008). The build ran as three roots in turn through STATE.md."
- Saves: SP:28 "coordinator ran on to 404-527 K -> hand-over at 247-273 K; roots 17 % of tokens; window kept smaller; measured". SP:168 "Measured hand-over point 247-273 K of context, not the planned 129 K; one root call cost about 0.24 M tokens. The three roots used 154.1 M of the build's 907.7 M, 17 % ... Gain against the old way not measured."
- Records: r57-0171 measured: "three root sessions in turn ... hand-over ... W* 247 to 273 K (220 to 245 K after a compaction), not the 129 K planned."; r57-0170 (above); r57-0008 not looked up.
- Needs: state file (`.harness\<NAME>-STATE.md` per ORCHESTRATION.md:166), window-ceiling hook where installed. Applies: coordinating sessions of any kind; source silent on Rust specifically.

## TOKEN-SAVING 10. Models by kind of job
- SP:29, SP:170-178. Says SP:174 "Haiku locates and extracts, Sonnet reads, collects, runs and builds ordinary code, Opus builds invariant-sensitive code, analyses, refutes and orchestrates. A hook enforces them." Saves: SP:29 "not measured in tokens; rule in force; saving not measured". SP:176 "meter weighs a fresh Sonnet token 0.15-0.5 of an Opus one (range, 132 readings)". SP:178 "In the build 956 M of 997 M tokens were Opus".
- Record r57-0150 quoted: tier routes listing (locate/extract haiku; read/collect/run/build sonnet; build-invariant/analyse/refute/orchestrate opus; test haiku or sonnet; "never fable or mythos"); note "the kind is named by the caller, so a job named with the wrong kind passes."
- Status: in force, enforced; saving unmeasured. Needs: tier hook + `.claude/hooks/tier-routes.json` (r57-0150 footprint). Applies: all kinds.

## TOKEN-SAVING 11. Router design (a model per operation inside a session)
- SP:30, SP:180-188. Says SP:184 "`ROUTER.md`: a design that lowers a step's effort first, then moves it to a helper or script on a cheaper model (a session cannot switch its own model)." Saves SP:30 "13-49 M of 986 M; 1-5 %; designed, computed range"; SP:188 "Designed only ... Worth it but small." Status: designed. Needs: not built. Applies: source silent.

## TOKEN-SAVING 12. FixFlow skills switched off
- SP:31, SP:190-198. Saves: "about 8,000 tokens in every session -> 0; about 9 % of a first window; computed from characters". SP:192 "32,317 characters, about 8,000 tokens (characters / 4)"; SP:198 "about 9 % of a main session's first window of 86,000 tokens (computed). Whether the switch-off takes effect in each session was observed, not measured on tokens."
- Record r57-0155 measured: "32,317 characters, about 8,000 tokens at 4 characters a token (13 skill packages 20,982, 12 agents 11,335), read again on every call". r57-0036, hc1-0105 not looked up.
- Needs: settings (skills off, agents denied: SP:194 "Set the 13 skills off and denied the 12 agents in settings"). Applies: HE repository root only (FixFlow content); My Driver relevance: source silent.

## TOKEN-SAVING 13. The testing policy
- SP:32, SP:200-208. Says SP:204 "Builders run only their own tests; the full suite runs only before a unit that depends on landed work, and at the end; a review runs beside the next build; a pass on unchanged files is never rerun (keyed by file hash)." Saves: "17 suite runs, 2 h 49 min -> 5 runs, 50 min; 3.4 times fewer; designed". SP:208 "Designed: 5 suite runs instead of 17, about 50 minutes instead of 2 h 49 min at 596 s (computed, r57-0417). Measured since: builders spent 4 to 10 % of their time in tests, not the 30-40 % assumed; reviews took 23.6 minutes each (r57-0173). With the suite at 120 s the saving shrinks."
- Record r57-0417 hypothesis/reasoned: "Untested testing policy ... 5 runs instead of 17 ... about 50 min instead of 2 h 49 min at 596 s ... 13 reviews instead of 17, about 1 million tokens fewer at 0.25 million each ... How often a landing fails and how long a review takes are not measured". r57-0173 measured (see item 14).
- Status: designed, untested. Needs: landing script keying passes by file hash. Applies: code builds with a suite.

## TOKEN-SAVING 14. Counting tokens per unit and per meter point
- SP:33, SP:210-218. Saves: "40 M a point (guess) -> 62 M a point; a truer plan; measured". SP:218 "About 62 M a point (59-66 M); a builder unit 32.3 M median (18.5-38.0); a refuter 10.6 M against 5.4 M planned ... (measured; one build, one week)".
- Record r57-0173 measured: "Opus builder unit ... median 32.3 M tokens (quartiles 18.5 and 38.0 M, n = 16...) against 11.7 M planned ... blind Opus refuter used a median 10.6 M ... Sonnet and Haiku readers, runners and extractors 0.4 to 1.1 M each. Builders spent 4 to 10 % of their time in test runs ... A root's call cost about 0.24 M ... The meter took about 62 M tokens a point, not 40 M. One build, one repository, one week's meter: a basis for the next estimate, not a law." r57-0170 (above).
- Needs: `tokens-self.mjs`, `usage.jsonl` (SP:214); ORCHESTRATION.md:130 says nothing installed here counts tokens. Applies: any.

## QUALITY 15-20 (named in SP groups 3-4; no speed or token saving claimed; listed for completeness)
- 15 Blind reviews fresh context, SP:34,222-230: "10 breaking faults caught; measured"; "A review cost a median 10.6 M tokens."
- 16 Model check of the tree, SP:35,232-240: "1 fault found, fixed; measured" (r57-0168).
- 17 Every landing through the tests, SP:36,242-250: "25 tries: 20 landed, 3 undone, 2 conflicts held; no merge without its tests; measured"; "1,037 pass, 0 fail on the final build".
- 18 Faults audit SP:37,252-260 ("56 faults sorted by cause; direction only"); Library of records SP:38,262-270 ("4,131 records"); Figures quoted from the paper SP:39,272-280 ("43 corrections to the first pass").
- 19 Tier hook SP:40,284-292: "17 self-tests pass; a real session gave the expected result on 6 of 6 steps ... about 37 ms a start. It cannot see a wrong kind or the effort level (observed)."
- 20 Record guard, commit check, plan gate, start hook SP:41,294-302: "record guard 202 of 202 tests ..., commit check 19 of 19, plan gate 37 of 37; about 43 ms a shell call."

## 21. Chosen plan for the research run (Group 5)
- SP:42, SP:306-314. Says SP:310 "path e2: a Fable coordinator starts one Opus helper per field, which runs the field's readers, gate and fresh refuter." Saves: "75-140 turns, about two weeks -> 3 acts, 5-8 h; computed, not run"; SP:314 "about 1.0 B tokens (0.80-1.22), 16 points ... In tokens it saves only a little." Status: computed, not run (SP:388 "Nothing has run for real"). Needs: a Fable coordinator (conflicts with My Driver decision 6 / A1; ORCHESTRATION.md:308). Applies: research runs (SP:310).
- 22 Running without typed go (UNATTENDED.md): SP:324 "Designed. Three turns ... It drops checks the protocol had (fencing a replaced helper, a restart limit, hang detection)." Needs: "Auto mode, optional Remote Control, Windows set not to sleep" (SP:320).
- 23 No design questions to the owner SP:43,326-334: "In force and enforced. The saving in his time is not measured." (record-guard hook.)
- 24 PC freezes SP:44,336-346: limit of three child sessions withdrawn. Record r57-0032 ruling/owner: "The fixed limit of three child sessions at a time is no longer a memory rule ... that the antivirus caused the blocked starts is not proven". r57-0414 cited.
- 25 Graph test SP:45,350-358 and embeddings test SP:46,360-368: "Typed store 0.700 recall against 0.625 ... No agent was run"; embeddings "Null".
- 26 Round 3 / decision rule v2 SP:47,372-380: "145 statements: 86 confirmed, 53 narrowed, 1 refuted, 5 searched only. Designed and untested: every number in it is a hypothesis."
- SP:387 notes "Probed once, no gain: helpers started in the background (r57-0158)": record r57-0158 observed: "with fork mode off and run_in_background true, a helper's two helpers started in the background ... the parent waited by polling, 21 calls in 6.4 min, 1.30 M tokens".

## DECISION RULE v2 (DR) — rules named, numbered as DR numbers them
- Status line DR:3 — "Status: decided by the top session (task r57-0515); still a hypothesis. Nothing in it was run, measured or tuned here. No number is set; each is a measurement (section 4)."
- Records: r57-0841 adjudication/reasoned: "Version 2 of the decision rule is decided: the folded draft stands (145 statements: 86 confirmed, 53 narrowed, 1 refuted and replaced, 5 searched only) with five decisions". r57-0414 hypothesis/reasoned ("Untested decision rule, version 2 (frame and windows)"); r57-0415 hypothesis/reasoned ("Untested decision rule, version 2 (several writers)"); r57-0813 adjudication/reasoned; r57-0838 adjudication/reasoned; r57-0416 not looked up.
- Needs (all decisions): no program built; a design only. Applies: DR:109-135 is about "units", "token windows", "the check", "several writers"; source silent on document sessions and on Rust specifically.

D1 (DR:25-51) Token window paced only to protect later demand. DR:41 "Position. Per window: keep the reserve for running units (V2-008). Protect the expected later demand until the reset. If the queued units' expected usage fits ... the window's price is zero and units start as fast as the other widths allow." DR:49-50 "Mark. Bid-price control proven in the literature for revenue management ...; its use for our windows hypothesis; the stand-in hypothesis." DR:43-44 stand-in "re-planning rule" until Q37. Saves: no figure.
D2 (DR:53-64) Value order and the reservation, composed. DR:64 "Mark. hypothesis on quoted forms".
D3 (DR:66-79) The floor's evidence corrected. DR:72 "CAID put own worktrees above one agent (w1-0356, quoted): 59.1 against 53.1 % on Commit0-Lite, at 1,583.2 s against 692.6 s and a cost of 8.1 against 1.9 ...; STORM's rerun ... 63.8 against 66.4 % for one agent. One run per arm in both." DR:75 "It is a safety floor ... and not a claim that copies beat one agent ... the one with figures paid about 2.3 times the time and 4.3 times the cost for its gain." DR:78-79 "Mark. proven in the literature for engines and one mainline (self-reported); the two agent figures preprints, one run each; hypothesis for our sessions."
D4 (DR:81-90) Five unchecked statements V2-108..112: "all 29 searched items stand in their reports"; DR:89 "items present in the reports; search terms not checked".
D5 (DR:92-100) Second stop = checkpoint + successor. DR:100 "Mark. Designed only, in our own record; no literature source; untested."
Rule in one page (DR:109-135): Step 0 (per-class measurements, predict length as the mean of last two units); Step 1 widths (memory, processor, bandwidth, ready work, the check "binds when N·S/c reaches a worker's cycle", each token window, the parent's window "children per epoch b ≤ (g·k* − own growth)/s_summary"); Step 2 smallest width; Step 3 gate and two stops; Step 4 next unit; Steps 5-6 standing queue signal; Step 7 check levers "in no order until Q21, Q05 and Q07"; Step 8 several writers "The floor (decision 3); a fixed order only for what a plan declares; then, ranked: reshape shared places, version-checked writes, claims below the file, wait for a known hot pair per pair, checkpoints, every landing through the check, structured merge last."; Step 9 the tree.
Measurements DR:137-146: "Q37 | Later demand per window ... | count over transcripts, with readings"; DR:145 "Order: counts over files that exist first (Q01, Q02, ...), then simulations ..., then runs, each with the owner's word (rule 3)."

## PT: parallel.test.mjs (247 lines; not run)
- Test count: 6 `test(` cases (P1-P6), PT:82,127,161,178,201,232. Header PT:1-12.
- PT:1-2 — "Tests of the kit's parallel commands: the programs kit-unit (start, land, list, report) and kit-check, in toy git repositories made in the OS temp folder, with node --test as the project's check (kit.node.example.json)."
- PT:4-5 — "The programs are taken from KIT_HOOK_BIN_DIR when it is set, else from harness-kit/rust/target/release (build them with: cargo build --release --locked -p kit-unit -p kit-check in harness-kit/rust)." PT:26 throws if a program is missing.
- P1 (PT:82-125) "two units changing different files both land, in the order asked; list, report; the notice is shown once"; checks two --no-ff merges, project checkout never switched, `land` again exit 6, `list --json`, `report`.
- P2 (PT:127-159) "a unit whose change fails the check is undone: the tip is what it was; the line names what failed"; exit 1; timeout (check_all_timeout_s 5) gives exit 5, result 'none', undone.
- P3 (PT:161-176) "two units changing the same lines: the second landing exits 2 and nothing changes" (textual conflict, merge aborted).
- P4 (PT:178-199) "a second land while one runs is refused and never interleaves": exit 64, lock `.harness/land.lock`.
- P5 (PT:201-230) "kit-check runs files side by side; a failing file is exit 1; shards replace their file": 3 files with `--at 3` overlap ("3 passed, 0 failed, 0 no result; 3 file(s) in 3 run(s), 3 at once"); shards `#1`, `#2`.
- P6 (PT:232-247) "kit-check --measure prints the seconds at 1, 2, 4, 8 at once (never above the processor count) and writes them"; writes `.harness/check-measure.json`; kit.json unchanged; own queue folder `.harness/lane-measure`.
- Needs: built Rust binaries kit-unit and kit-check (cargo, Rust code in HE), node `--test`, git, OS temp folder; it uses kit.node.example.json (PT:59). Tests only: kit.example.json:2 "The commands were run only in their tests".
- Applies: toy node projects only; source silent on real documents/research or Rust projects.

## kit.*.json keys (files at harness-kit\parallel\; HE root copy absent. Also copies exist at HE .harness\kit.json and handover\...\06-kit-v1\ , not read.)
Reader: Rust crate kit-queue `kit.rs` parses them: harness-kit\rust\crates\kit-queue\src\kit.rs:382-398 (struct fields), 483-552 (parsing and validation). Users: kit-check main.rs:79 (check_one_timeout_s), :130,153 (test_files), :178-186,283,305 (queue_slots); kit.rs:719 (check_one), :734 (shards), :760 (check_all); kit-unit main.rs:86-88 (copies_dir/_landing, unit_prefix, landing_branch), :166,178 (copies_dir), :353,545 (check_all_timeout_s). Nothing else searched.
kit.example.json (pytest, kit.example.json:2 "These defaults are for pytest and were NOT run: Python is not on the PC the kit was built on (2026-11-25) ... macOS was not run."; "The set-up copies this file to <project>/.harness/kit.json when none is there"):
- test_files ["**/test_*.py","**/*_test.py"] (:5)
- check_one ["python3","-m","pytest","-q","-p","no:cacheprovider","{args}","{file}"] (:8)
- check_one_timeout_s 600 (:11); check_all ["python3","-m","pytest","-q","-p","no:cacheprovider"] (:14); check_all_timeout_s 1800 (:17)
- landing_branch "build" (:21); unit_prefix "u/" (:23); copies_dir "../{project}-units" (:26); queue_slots 4 (:29); shards {} (:32)
kit.node.example.json (node --test; kit.node.example.json:2 "This is the form the tests of harness-kit/parallel run with"):
- test_files ["**/*.test.mjs","**/*.test.js"] (:3); check_one ["node","--test","--test-reporter=tap","{args}","{file}"] (:4); check_one_timeout_s 300 (:5); check_all ["node","--test","--test-reporter=tap"] (:6); check_all_timeout_s 900 (:7); landing_branch "build" (:8); unit_prefix "u/" (:9); copies_dir "../{project}-units" (:10); queue_slots 4 (:11); shards {} (:13).
Key notes quoted from kit.example.json: queue_slots (:28) "Never above the processor count. check.mjs --measure prints the time at 1, 2, 4 and 8 at once ... The harness project measured 4 at once costing each run only 6 to 15 % more than alone"; copies_dir (:25) "It must lie outside the project and never inside a .claude folder"; landing_branch (:19) "must not be checked out anywhere else: not your main checkout ... nothing is pushed"; shards (:31) "The harness project cut its slowest file into 4 shards: 221 s alone became 67 to 70 s". Comment keys start with "//" and are ignored (:2).
Observation: kit.example.json:7-19 names "check.mjs", "unit.mjs" (node-script names), PT names Rust programs "kit-unit", "kit-check"; both appear in the same files.

## Not read / not done
- Records in SP source list not looked up (20-lookup cap): r57-0001, 0008, 0012, 0033, 0036, 0110, 0120, 0121, 0124, 0130, 0132, 0140, 0151, 0152, 0157, 0160, 0164-0167, 0169, 0172, 0401, 0403, 0414's see-list, 0420, 0603, 0604, 0606, hc1-0100/0101/0104/0105, r57-0416.
- Did not read: research files (parallel/research), speedups.html/pdf, kit-unit/kit-check sources beyond the grep lines, HE root `.harness/kit.json`.
- Did not run PT or any HE program other than lookup.sh.

DONE Sat Dec  5 13:35:32 PST 2026
