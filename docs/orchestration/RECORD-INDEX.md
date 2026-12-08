# Record index: where each cited record id's claim is stated in this repo

Built mechanically by a node script, 2026-12-05 (session P40, helper h6). Not a judgement: every row is a line search.

## 1. Purpose

The harness-engineering (HE) record book (`library/`, `bash library/lookup.sh -f <id>`) is **not in this repository**. A record id (`r57-0108`, `t9-0102`, pattern `(r57|r58|t7|t8|t9|hc1|lb7|a1|b1|lf|wk1|fp1)-NNNN`) is therefore a citation only. This index says where in this repository each id cited by the operative files has its claim or figure stated, so that an implementer without HE can still find what a citation stands for. Where the table says "citation only", no claim text for that id exists in the repo.

Operative files searched (114 files): `docs\orchestration\ORCHESTRATION.md`, `CLAUDE.md`, `docs\harness\*.md`, `docs\plan\BUILD-PLAN.md`, `docs\plan\work\P09\decision-record.md`, `.harness\build-plan\*.json`, `docs\architecture\**\*.md` (including its `work\` folder), `docs\product\**\*.md` (without `work\` folders), `docs\plan\product-timeline.md`, `docs\plan\session-timeline.md`, `.claude\hooks\*.mjs`. They cite **117** distinct ids. (The longer list of 382 ids in `archive\docs\handoff\work\external-refs.md` §C1 covers more files.)

Classes: **B** the claim is in `.harness\journal\basis.jsonl`; **S** the id appears on a line of a source copy under `docs\orchestration\source\harness-engineering\` (HK = `harness-kit\ORCHESTRATION.md`, KR = `harness-kit\RULES.md`, RT = `research-tree\ORCHESTRATION.md`), which carries the claim or the rule it supports (the line is quoted; a source line may cite several ids together, and some say only that a rule rests on the record); **H** no source copy or basis line, but the harness inventory (`docs\scout\harness-inventory.md`, "HI") restates it; **N** no claim text anywhere in the repo. Order of precedence B, S, H, N. Counts: B 17, S 58, H 38, N 4.

## 2. How fanout-gate uses ids

`.claude\hooks\fanout-gate.mjs` reads the first `token limit L M (expected about E M, basis <record id>)` line of a start (prompt, or the first brief file it names). It refuses the start when the line has no expected figure, when L is not above E, when it cites no id, when a cited id is not found in a `.jsonl` under `.harness\journal\`, or when **none** of the cited ids has status `measured` or `observed` there. So a limit line's basis must be an id in `.harness\journal\basis.jsonl` (same 18 records as `docs\orchestration\source\harness-engineering\harness-kit\basis.json`). All 18 have status measured or observed, so every one passes the gate; whether it is a fair basis is decided by whether it measured similar work (last column). The claim text in the file is cut at 300 characters.

| Line | Id | Status | Claim (as in file, shortened) | Usable as gate basis (status) | Measured work (for choosing a similar-work basis) |
|---|---|---|---|---|---|
| 1 | hc1-0104 | measured | A fresh helper's fixed load: a haiku helper that used no tool took 56,120 tokens in all, a nested one 59,108, one with 10 shell calls 70,029 (the app… | yes | fixed load of a fresh helper (56-70 K tokens) |
| 2 | hc1-0110 | measured | Tokens per helper in this repository (all four usage fields added, median per transcript, 2026-11-17 to 19): collect on Sonnet 3.2 million (49 helper… | yes | tokens per helper by kind and model |
| 3 | r57-0115 | measured | Five Sonnet readers started together used 767,000 tokens in four minutes and less than one point of the week's usage (one trial, 2026-11-18). | yes | five Sonnet readers at once: 767 K tokens, 4 minutes |
| 4 | r57-0139 | measured | In round 3 an Opus orchestrator session stood at about 114,000 tokens before its first helper returned (about 64,000 of fixed load plus the board, th… | yes | Opus orchestrator context growth in a round |
| 5 | r57-0170 | measured | All tokens in the build's window (2026-11-19 16:19 to 2026-11-20 07:25 UTC), counted from every transcript of every project folder (input, cache crea… | yes | whole build window token total vs plan |
| 6 | r57-0171 | measured | The build ran under three root sessions in turn, each Opus, kind orchestrate, in the main checkout, writing research-tree/build/STATE.md at every wak… | yes | three Opus root sessions of the build, hand-over points |
| 7 | r57-0173 | measured | What the build measured against ORCHESTRATION.md's inputs, from its transcripts (once per message id): an Opus builder unit with all its helpers (the… | yes | build measured against the orchestration inputs (unit and role costs) |
| 8 | r57-0184 | measured | Top session 6's round (widening the research run, 2026-11-20 22:45 to 2026-11-21 about 05:45 UTC): 60.1 M tokens, the session 9.7 M and ten helpers 5… | yes | widening round: 60.1 M tokens, helpers hit limits |
| 9 | r57-0210 | measured | Rules of the orchestration design with no record of a run (25 by the table): Haiku effort levels; Haiku never for inference; Sonnet effort levels; So… | yes | rules of the design with no record of a run (25) |
| 10 | r57-0604 | observed | A coordinating session ran on to 404,000 and later past 800,000 tokens of context instead of handing over. | yes | coordinator ran past 404 K context |
| 11 | r57-0614 | observed | Top session 4 gave each helper of the four pieces a limit at its kind's fence (analyse 18.6 M, refute 18.5 M) under the owner's cap of 106 M, which w… | yes | helper limits at the fence under a cap, summed past it |
| 12 | r58-0102 | measured | Three lean Sonnet readers on 2026-11-25, each classing one area of the repository into a fixed table from a brief of about 90 lines (19 to 23 tool ca… | yes | three lean Sonnet readers classing an area (0.6-0.9 M) |
| 13 | r58-0104 | measured | Moves 5 and 6 of the repository tidy-up, 2026-11-25. PR 4 (branch bilal/promote-first, commit 9a8fff48) is open and not merged: it adds 37 files and… | yes | one small script builder (0.20 M); tidy-up moves 5 and 6 |
| 14 | t7-0111 | measured | Cache lapses rewrote 151.5 M of 927.4 M fresh tokens (16.3 %; 0.62 % of all tokens) in 703 of 121,284 calls over all 4,438 transcripts on this PC (Oc… | yes | cache lapses: 151.5 M of 927.4 M fresh tokens |
| 15 | t7-0602 | measured | replay-L6's plan gave building its cases no cost: three Sonnet case builders used 12.40 M tokens for 50 cases (about 248 K a case), the unit hit its… | yes | plan left out building test cases: 33.7 M vs 9.4 M |
| 16 | t7-0608 | observed | Top session 7 worked on to 337.6 K of context although its brief said to hand over before about 250 K (r57-0171), relayed each helper's return to the… | yes | session ran to 337.6 K against ~250 K |
| 17 | t8-0107 | observed | Window ceiling hook `.claude/hooks/window-ceiling.mjs` (PreToolUse, every tool, built 2026-11-24): reads the context of the session's last call from… | yes | window-ceiling hook, built 2026-11-24 |
| 18 | t9-0102 | measured | In the replay transcripts 296 helper cache lapses (5-10 min gaps) cost 46.2 M tokens; 195 of them (35.0 M, 76 %) followed a shell call, and 146 of 27… | yes | 296 cache lapses cost 46.2 M tokens |

`t7-0111` (line 14) is not cited by any operative file searched; it is in the file and usable.

## 3. Class B: claim in basis.jsonl

Basis records. Claim text ends at 300 characters in the file.

| Id | Cited in | Claim at | Claim |
|---|---|---|---|
| hc1-0104 | ORCHESTRATION, plan\product-timeline.md, plan\session-timeline.md, harness\PARALLEL-AUDIT.md | .harness\journal\basis.jsonl:1 | [measured] A fresh helper's fixed load: a haiku helper that used no tool took 56,120 tokens in all, a nested one 59,108, one with 10 shell calls 70,029 (the app's usage line at com… |
| hc1-0110 | ORCHESTRATION, plan\BUILD-PLAN.md, plan\work\P09\decision-record.md, plan\product-timeline.md (+5 more) | .harness\journal\basis.jsonl:2 | [measured] Tokens per helper in this repository (all four usage fields added, median per transcript, 2026-11-17 to 19): collect on Sonnet 3.2 million (49 helpers), read on Sonnet 1… |
| r57-0115 | ORCHESTRATION, harness\PARALLEL-AUDIT.md | .harness\journal\basis.jsonl:3 | [measured] Five Sonnet readers started together used 767,000 tokens in four minutes and less than one point of the week's usage (one trial, 2026-11-18). |
| r57-0139 | ORCHESTRATION, plan\product-timeline.md | .harness\journal\basis.jsonl:4 | [measured] In round 3 an Opus orchestrator session stood at about 114,000 tokens before its first helper returned (about 64,000 of fixed load plus the board, the README, the round'… |
| r57-0170 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md, hooks\fanout-gate.mjs | .harness\journal\basis.jsonl:5 | [measured] All tokens in the build's window (2026-11-19 16:19 to 2026-11-20 07:25 UTC), counted from every transcript of every project folder (input, cache creation, cache read and… |
| r57-0171 | ORCHESTRATION, plan\product-timeline.md, plan\session-timeline.md, harness\PARALLEL-AUDIT.md (+2 more) | .harness\journal\basis.jsonl:6 | [measured] The build ran under three root sessions in turn, each Opus, kind orchestrate, in the main checkout, writing research-tree/build/STATE.md at every wake and handing over t… |
| r57-0173 | ORCHESTRATION, plan\BUILD-PLAN.md, plan\work\P09\decision-record.md, plan\product-timeline.md (+52 more) | .harness\journal\basis.jsonl:7 | [measured] What the build measured against ORCHESTRATION.md's inputs, from its transcripts (once per message id): an Opus builder unit with all its helpers (the first, successors f… |
| r57-0184 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\PARALLEL-AUDIT.md | .harness\journal\basis.jsonl:8 | [measured] Top session 6's round (widening the research run, 2026-11-20 22:45 to 2026-11-21 about 05:45 UTC): 60.1 M tokens, the session 9.7 M and ten helpers 50.4 M (apply the lef… |
| r57-0210 | ORCHESTRATION | .harness\journal\basis.jsonl:9 | [measured] Rules of the orchestration design with no record of a run (25 by the table): Haiku effort levels; Haiku never for inference; Sonnet effort levels; Sonnet never for sign-… |
| r57-0604 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md | .harness\journal\basis.jsonl:10 | [observed] A coordinating session ran on to 404,000 and later past 800,000 tokens of context instead of handing over. |
| r57-0614 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\PARALLEL-AUDIT.md (+2 more) | .harness\journal\basis.jsonl:11 | [observed] Top session 4 gave each helper of the four pieces a limit at its kind's fence (analyse 18.6 M, refute 18.5 M) under the owner's cap of 106 M, which was set at their Q3s;… |
| r58-0102 | ORCHESTRATION, plan\session-timeline.md, harness\PARALLEL-AUDIT.md | .harness\journal\basis.jsonl:12 | [measured] Three lean Sonnet readers on 2026-11-25, each classing one area of the repository into a fixed table from a brief of about 90 lines (19 to 23 tool calls, 4 to 6 minutes… |
| r58-0104 | ORCHESTRATION, harness\LIVE-CHECK-BUILD-KIT.md, harness\PARALLEL-AUDIT.md, hooks\build-kit.test.mjs (+1 more) | .harness\journal\basis.jsonl:13 | [measured] Moves 5 and 6 of the repository tidy-up, 2026-11-25. PR 4 (branch bilal/promote-first, commit 9a8fff48) is open and not merged: it adds 37 files and PROVEN.md to main (t… |
| t7-0602 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, hooks\fanout-gate.mjs | .harness\journal\basis.jsonl:15 | [measured] replay-L6's plan gave building its cases no cost: three Sonnet case builders used 12.40 M tokens for 50 cases (about 248 K a case), the unit hit its 20 M limit after 10… |
| t7-0608 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md | .harness\journal\basis.jsonl:16 | [observed] Top session 7 worked on to 337.6 K of context although its brief said to hand over before about 250 K (r57-0171), relayed each helper's return to the owner as a block of… |
| t8-0107 | ORCHESTRATION, plan\product-timeline.md, plan\session-timeline.md | .harness\journal\basis.jsonl:17 | [observed] Window ceiling hook `.claude/hooks/window-ceiling.mjs` (PreToolUse, every tool, built 2026-11-24): reads the context of the session's last call from its transcript, give… |
| t9-0102 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\PARALLEL-AUDIT.md | .harness\journal\basis.jsonl:18 | [measured] In the replay transcripts 296 helper cache lapses (5-10 min gaps) cost 46.2 M tokens; 195 of them (35.0 M, 76 %) followed a shell call, and 146 of 274 foreground shell c… |

## 4. Class S: claim stated on a source-copy line

`src\` = `docs\orchestration\source\harness-engineering\`. Up to two lines shown (HK first, then KR, then RT); "(+n)" counts further source lines. The claim column quotes the first line.

| Id | Cited in | Claim at | Claim |
|---|---|---|---|
| a1-0327 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:69; src\harness-kit\ORCHESTRATION.md:113 | The five-hour and weekly windows reset in full; their sizes are not published [quoted, a1-0327]. |
| a1-0501 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:118 | Measuring effort is an open task that needs Bilal's word [a1-0501]. |
| b1-0125 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:107 | A wake re-reads the waiting session's window; after the cache has lapsed it pays cache writes [hypothesis, b1-0125]. |
| hc1-0103 | hooks\count-gate.mjs | src\research-tree\ORCHESTRATION.md:65; src\research-tree\ORCHESTRATION.md:403 | Nested helpers \| a helper started by a helper ran in the foreground: `requestShape` "foreground" in its `.meta.json` (`agent-a95f8e01c6046ab36`, depth 2, "test: inner e… |
| r57-0002 | ORCHESTRATION, hooks\count-gate.mjs, hooks\fanout-gate.mjs | src\harness-kit\RULES.md:33 | K19. Quality first, then time, memory and tokens, judged by throughput, efficiency, token count, token cost, time, quality, hallucinations; report tokens, not money (r57… |
| r57-0003 | ORCHESTRATION | src\harness-kit\RULES.md:33; src\research-tree\ORCHESTRATION.md:252 | K19. Quality first, then time, memory and tokens, judged by throughput, efficiency, token count, token cost, time, quality, hallucinations; report tokens, not money (r57… |
| r57-0004 | ORCHESTRATION, hooks\creep-gate.mjs | src\harness-kit\ORCHESTRATION.md:94; src\harness-kit\RULES.md:30 (+1) | Run a test or review only if its result can change what is done next; test at the end where that is cheaper [observed, r57-0004, r57-0033]. |
| r57-0005 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:31; src\harness-kit\ORCHESTRATION.md:34 (+3) | Never mythos. Source: `.claude/hooks/tier-routes.json` [observed, r57-0005, r57-0035, r57-0120]. |
| r57-0006 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:41; src\harness-kit\RULES.md:25 (+1) | Start together all work that can run together; serial helpers on independent parts were a recorded mistake [observed, r57-0006, r57-0603]. |
| r57-0007 | ORCHESTRATION, hooks\creep-gate.mjs | src\harness-kit\RULES.md:30 | K16. Run a test or review only if its result can change what is done next; test at the end where that is cheaper; no round of work nobody asked for (r57-0004, r57-0033,… |
| r57-0008 | ORCHESTRATION, harness\INSTALL-RECORD.md, hooks\window-ceiling.mjs, hooks\window-ceiling.test.mjs | src\harness-kit\ORCHESTRATION.md:83; src\harness-kit\RULES.md:27 | The coordinating session only coordinates; reading, building and checking go to helpers [observed, r57-0008]. |
| r57-0014 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0015 | ORCHESTRATION | src\harness-kit\RULES.md:33 | K19. Quality first, then time, memory and tokens, judged by throughput, efficiency, token count, token cost, time, quality, hallucinations; report tokens, not money (r57… |
| r57-0019 | ORCHESTRATION | src\harness-kit\RULES.md:35 | K21. A skill or file every session loads is added only at the quality of its source (r57-0019). |
| r57-0027 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0028 | ORCHESTRATION | src\harness-kit\RULES.md:33 | K19. Quality first, then time, memory and tokens, judged by throughput, efficiency, token count, token cost, time, quality, hallucinations; report tokens, not money (r57… |
| r57-0029 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0030 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0033 | ORCHESTRATION, hooks\creep-gate.mjs | src\harness-kit\ORCHESTRATION.md:94; src\harness-kit\RULES.md:30 (+1) | Run a test or review only if its result can change what is done next; test at the end where that is cheaper [observed, r57-0004, r57-0033]. |
| r57-0035 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:31; src\research-tree\ORCHESTRATION.md:5 (+5) | Never mythos. Source: `.claude/hooks/tier-routes.json` [observed, r57-0005, r57-0035, r57-0120]. |
| r57-0037 | hooks\fanout-gate.test.mjs | src\research-tree\ORCHESTRATION.md:371 | with the nesting probe, and a cap of 15 points; r57-0037's 69 % holds only for r57-0517. |
| r57-0038 | ORCHESTRATION, harness\LIVE-CHECK-BUILD-KIT.md, hooks\fanout-gate.mjs, hooks\fanout-gate.test.mjs | src\harness-kit\ORCHESTRATION.md:51; src\harness-kit\ORCHESTRATION.md:68 (+4) | Every helper brief carries the line `token limit N M (expected about E M, basis <record id>)`, N above E, the basis a measured or observed record of similar work [observ… |
| r57-0040 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0063 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, hooks\creep-gate.mjs (+1 more) | src\harness-kit\ORCHESTRATION.md:97; src\harness-kit\ORCHESTRATION.md:98 (+1) | State `Deliverable: <path>` at the start; build it, run one targeted check, stop [observed, r57-0063]. |
| r57-0103 | harness\PARALLEL-AUDIT.md | src\research-tree\ORCHESTRATION.md:50 | Suite one file at a time \| 596 s; per file: selftest 270 s, replace 81 s, fsck 59 s, admit 51 s, handover 44 s, the others measured 12-33 s; lib, status, watch, stop no… |
| r57-0108 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:13; src\harness-kit\RULES.md:9 | model beats the model in an agent file [quoted, r57-0108]. |
| r57-0109 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:87; src\research-tree\ORCHESTRATION.md:407 | A successor session starts only on a turn the person types; plan the hand-over for when they are there [observed, r57-0109, r57-0171]. |
| r57-0118 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, hooks\count-gate.mjs (+1 more) | src\harness-kit\ORCHESTRATION.md:108; src\research-tree\ORCHESTRATION.md:335 | An app restart kills helpers: have them write their files early [observed, r57-0118]. |
| r57-0120 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:31; src\harness-kit\ORCHESTRATION.md:117 | Never mythos. Source: `.claude/hooks/tier-routes.json` [observed, r57-0005, r57-0035, r57-0120]. |
| r57-0127 | harness\PARALLEL-AUDIT.md | src\research-tree\ORCHESTRATION.md:294 | r57-0127). **Re-measured after B0b:** the lane log holds each command's label, `waited_ms` and `ms` (C row 11); from |
| r57-0128 | harness\PARALLEL-AUDIT.md | src\research-tree\ORCHESTRATION.md:63; src\research-tree\ORCHESTRATION.md:282 | Collisions \| 7 units at once by function or block; 8 at statement level with 0b first \| [m] r57-0128 \| |
| r57-0154 | plan\session-timeline.md | src\research-tree\ORCHESTRATION.md:338 | Hooks and enforcement reach: G10, F-P2, F-P3, F-P6/O5, F-P9, F-P10c, F-P11, F-P12, W-H2, W-allow, W-helpers, U3 high, Junction no-op, FF extra c/FX-W1 flags \| The build… |
| r57-0155 | ORCHESTRATION, harness\PARALLEL-AUDIT.md | src\harness-kit\ORCHESTRATION.md:35 | The lean helper types (`.claude/agents/lean-*.md`) load five tools only; their saving is not measured [observed, r57-0155 for the archived load]. In a project of your ow… |
| r57-0159 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\PARALLEL-AUDIT.md | src\harness-kit\ORCHESTRATION.md:44; src\harness-kit\ORCHESTRATION.md:96 (+1) | Heavy test commands go through a queue of at most 4 slots; 4 test files at once each took 1.06-1.15 times their time alone; above 4 is not measured [measured, r57-0159]. |
| r57-0164 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:88; src\research-tree\ORCHESTRATION.md:428 | Helpers hand back through a file whose done line is written last [observed, r57-0164]. |
| r57-0165 | hooks\fanout-gate.mjs, hooks\fanout-gate.test.mjs | src\research-tree\ORCHESTRATION.md:428 | 11 \| Tokens of these steps \| Each transcript, once per message id [m]: probe 5.8 M (with its two children); P0 5.1 M; gate 8.6 M (with its live check); lane 2.1 M; doc… |
| r57-0175 | ORCHESTRATION, plan\product-timeline.md, hooks\fanout-gate.mjs | src\harness-kit\ORCHESTRATION.md:33 | Per fresh token on the weekly meter, against Opus: Sonnet 0.15-0.5, Haiku 0.15-0.8, Fable 2.7-5.6 [measured, r57-0175, one week]. |
| r57-0176 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:37; src\harness-kit\ORCHESTRATION.md:103 (+1) | A session cannot change its own model or effort [observed, r57-0176]. |
| r57-0182 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:79 | Do not name the output `report.md`: the app refuses a helper's write of it [observed, r57-0182]. |
| r57-0183 | ORCHESTRATION, hooks\fanout-gate.mjs, hooks\fanout-gate.test.mjs | src\harness-kit\ORCHESTRATION.md:65 | Read the usage meter in a message before the start, after the previous wave, no older than 26 minutes; never in the same message as the start [observed, r57-0615, r57-01… |
| r57-0207 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:115; src\harness-kit\ORCHESTRATION.md:116 | Designed, never run: raise effort on the current tier before moving up a tier; Haiku low or medium, Sonnet medium or high [hypothesis, r57-0207]. |
| r57-0208 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:34; src\harness-kit\ORCHESTRATION.md:73 | Whether Sonnet or Haiku gives the same output as Opus on a job here is not measured; the routes ran once and worked [hypothesis, r57-0005, r57-0208]. |
| r57-0305 | ORCHESTRATION | src\harness-kit\RULES.md:34 | K20. Use a proven algorithm whole before making one (r57-0040). Literature: work that mattered, read in full, an open copy found past a sign-in; quote a figure from the… |
| r57-0414 | ORCHESTRATION, plan\session-timeline.md, hooks\count-gate.mjs | src\harness-kit\ORCHESTRATION.md:46; src\harness-kit\ORCHESTRATION.md:47 (+1) | Width does not change total tokens, except redone work and re-reads at each wake [hypothesis, r57-0414]. |
| r57-0417 | harness\PARALLEL-AUDIT.md | src\research-tree\ORCHESTRATION.md:37; src\research-tree\ORCHESTRATION.md:134 (+3) | **Testing.** r57-0417's **5 full suites** stay: about **10 min at 120 s** each, the longest test file split |
| r57-0418 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, hooks\fanout-gate.test.mjs | src\harness-kit\ORCHESTRATION.md:45; src\harness-kit\RULES.md:26 | No middle helper between you and leaf helpers: it hears from its children only by polling, estimated at 1.5-3.5 M tokens against 0.42 M saved [hypothesis, r57-0418]. |
| r57-0421 | ORCHESTRATION, plan\session-timeline.md | src\harness-kit\ORCHESTRATION.md:75; src\harness-kit\ORCHESTRATION.md:113 (+1) | A return under 2 K tokens; the work goes in the output file [hypothesis, r57-0421]. |
| r57-0603 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md | src\harness-kit\ORCHESTRATION.md:41; src\harness-kit\ORCHESTRATION.md:131 | Start together all work that can run together; serial helpers on independent parts were a recorded mistake [observed, r57-0006, r57-0603]. |
| r57-0615 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\LIVE-CHECK-BUILD-KIT.md (+3 more) | src\harness-kit\ORCHESTRATION.md:65; src\harness-kit\ORCHESTRATION.md:127 (+1) | Read the usage meter in a message before the start, after the previous wave, no older than 26 minutes; never in the same message as the start [observed, r57-0615, r57-01… |
| r57-0618 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:77 | Times and meter readings copied from the clock or the reading, never estimated [observed, r57-0618]. |
| t7-0100 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md | src\harness-kit\ORCHESTRATION.md:90; src\harness-kit\RULES.md:30 | A done claim is not evidence: 7 of 20 build units were contradicted later [measured, t7-0100]; 84 of 183 helper DONE reports had no passing check after the last edit [me… |
| t7-0101 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:90 | A done claim is not evidence: 7 of 20 build units were contradicted later [measured, t7-0100]; 84 of 183 helper DONE reports had no passing check after the last edit [me… |
| t7-0102 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md | src\harness-kit\ORCHESTRATION.md:90 | A done claim is not evidence: 7 of 20 build units were contradicted later [measured, t7-0100]; 84 of 183 helper DONE reports had no passing check after the last edit [me… |
| t7-0103 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:90; src\harness-kit\RULES.md:30 | A done claim is not evidence: 7 of 20 build units were contradicted later [measured, t7-0100]; 84 of 183 helper DONE reports had no passing check after the last edit [me… |
| t7-0603 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md, hooks\count-gate.mjs | src\harness-kit\ORCHESTRATION.md:128 | 16 reviewers beside other units: 26 starts refused at 20 running [t7-0603, t8-0109]. |
| t7-0605 | ORCHESTRATION | src\harness-kit\ORCHESTRATION.md:109 | Tell a cache lapse from a prefix break by cache age from request to request [measured, t7-0605]. |
| t8-0109 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md, harness\PARALLEL-AUDIT.md | src\harness-kit\ORCHESTRATION.md:43; src\harness-kit\ORCHESTRATION.md:128 (+1) | Keep helpers running at once under 20, helpers of helpers counted: the app refuses the 21st [measured, t8-0109]; in the kit, `kit-count-gate` refuses it first. |
| t8-0110 | ORCHESTRATION, harness\PARALLEL-AUDIT.md | src\harness-kit\ORCHESTRATION.md:51; src\harness-kit\ORCHESTRATION.md:64 | Every helper brief carries the line `token limit N M (expected about E M, basis <record id>)`, N above E, the basis a measured or observed record of similar work [observ… |

## 5. Class H: restated only in the harness inventory

The HI line is its id registry entry (a truncated claim; the `library/journal/...` path in it is HE's, not in this repo); other HI lines citing the id are listed after "also".

| Id | Cited in | Claim at | Claim |
|---|---|---|---|
| fp1-0003 | ORCHESTRATION, plan\session-timeline.md | docs\scout\harness-inventory.md:1339 (also 330, 335, 688, 691, 693, 1172, 1344) | The design skills table (his word of 2026-11-24): drawing a ... |
| fp1-0013 | hooks\floor-gate.mjs, hooks\floor-gate.test.mjs, hooks\unit-gate.mjs, hooks\unit-gate.test.mjs | docs\scout\harness-inventory.md:1341 (also 394, 397) | For the session tool's first-page build the owner ordered: ... |
| hc1-0102 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md | docs\scout\harness-inventory.md:1347 (also 126, 931, 1120, 1165) | A helper started with isolation "worktree" ran in ... |
| lb7-0117 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1393 (also 10, 541, 616) | Wall-clock of the Rust move's units from first admitted start ... |
| lb7-0119 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1395 (also 521, 626, 628, 1145, 1272) | Cargo figures of the Rust move: at most 2 gated cargo ... |
| lf-0105 | ORCHESTRATION, plan\session-timeline.md, harness\ENFORCEMENT-MATRIX.md | docs\scout\harness-inventory.md:1449 (also 131, 267, 940, 1095, 1097, 1195) | In the first-page build's repair round of 2026-12-02 the ... |
| r57-0026 | hooks\tier-hook.mjs, hooks\tier-hook.test.mjs | docs\scout\harness-inventory.md:1473 (also 224, 228, 800, 1164) | Every folder a harness session starts in carries the tier ... |
| r57-0032 | ORCHESTRATION | docs\scout\harness-inventory.md:1474 (also 1206, 1300, 1356) | The fixed limit of three child sessions at a time is no ... |
| r57-0056 | ORCHESTRATION, harness\INSTALL-RECORD.md, hooks\count-gate.mjs, hooks\window-ceiling.mjs (+1 more) | docs\scout\harness-inventory.md:1482 (also 1155) | A session past its ceiling does not go on to the next work, ... |
| r57-0066 | hooks\creep-gate.mjs | docs\scout\harness-inventory.md:1484 (also 1130, 1457) | Round 3 of the session monitor spent most of its cap on ... |
| r57-0072 | hooks\creep-gate.test.mjs | docs\scout\harness-inventory.md:1459 | r57-0072, r58-0017, r58-0021, r58-0024, r58-0027, r58-0030, ... |
| r57-0098 | hooks\window-ceiling.mjs, hooks\window-ceiling.test.mjs | docs\scout\harness-inventory.md:1493 (also 123, 220, 1654) | In the window ceiling (.claude/hooks/window-ceiling.mjs) a ... |
| r57-0099 | hooks\creep-gate.test.mjs | docs\scout\harness-inventory.md:1653 | r57-0099 changes only the cap figure of the improvement round ... |
| r57-0126 | ORCHESTRATION | docs\scout\harness-inventory.md:1508 (also 1070, 1158) | The orchestrator o2 reached 132,000 tokens of context after ... |
| r57-0158 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1522 (also 157, 946, 1110, 1125, 1160) | Probe of 2026-11-19, once, Haiku helpers, Claude Code 2.1.325 ... |
| r57-0617 | harness\LIVE-CHECK-BUILD-KIT.md, hooks\fanout-gate.mjs, hooks\fanout-gate.test.mjs | docs\scout\harness-inventory.md:1570 (also 1095, 1196, 1457) | Apply helpers were given 3 M expected and 6 M limits by guess ... |
| r58-0001 | harness\INSTALL-RECORD.md, hooks\window-ceiling.mjs, hooks\window-ceiling.test.mjs | docs\scout\harness-inventory.md:1576 (also 123, 220, 1009, 1060, 1062, 1654) | The owner withdrew the 500 K compaction line for a Fable ... |
| r58-0038 | hooks\floor-gate.mjs, hooks\unit-gate.mjs, hooks\unit-gate.test.mjs | docs\scout\harness-inventory.md:1588 (also 375) | The owner asked that the run of the session tool's Rust move ... |
| r58-0044 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1591 (also 122, 356, 357, 1075, 1076, 1249, 1279) | The owner approved a fix to the migration gate's FM-06 loop ... |
| r58-0071 | hooks\floor-gate.mjs, hooks\floor-gate.test.mjs, hooks\unit-gate.mjs, hooks\unit-gate.test.mjs | docs\scout\harness-inventory.md:1612 (also 365, 387, 394, 397, 699, 1173) | The owner approved the change to the three gates for the ... |
| r58-0074 | harness\INSTALL-RECORD.md, hooks\window-ceiling.mjs, hooks\window-ceiling.test.mjs | docs\scout\harness-inventory.md:1615 (also 212, 217, 1009, 1060, 1080) | The owner raised the window ceiling for one session only ... |
| r58-0077 | ORCHESTRATION | docs\scout\harness-inventory.md:1618 (also 1182) | The owner ruled (2026-12-02), from now on: every session that ... |
| r58-0083 | plan\session-timeline.md | docs\scout\harness-inventory.md:1622 (also 9, 124, 217, 220, 229, 264, 277, 312, 345, 1062, 1075, 1076, 1211) | The owner asked for the gates to be loosened where they are ... |
| r58-0109 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1637 (also 217, 229, 450, 466, 474, 1264) | One passing hook call on this PC (Windows 11, Ryzen 9 7900X), ... |
| r58-0111 | ORCHESTRATION, harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1639 (also 255, 450, 482, 490, 498, 505, 552, 645, 1056, 1070, 1071, 1072, 1140, 1161, 1217) | The one adversarial review of the harness kit (2026-11-25, ... |
| r58-0119 | ORCHESTRATION, plan\session-timeline.md | docs\scout\harness-inventory.md:1644 (also 10, 56, 81, 113, 940, 942, 1095, 1096, 1196, 1197) | Library fix of 2026-12-04, counted from transcripts per ... |
| t7-0108 | ORCHESTRATION | docs\scout\harness-inventory.md:1664 (also 129, 962, 1221) | On 37 paired clinic cases (17 overstated, 20 accurate ... |
| t8-0100 | hooks\count-gate.mjs, hooks\unit-gate.mjs | docs\scout\harness-inventory.md:1692 (also 74, 252, 1313) | Count gate, helper silence: over the 314 helpers of this ... |
| t8-0101 | hooks\count-gate.mjs, hooks\count-gate.test.mjs | docs\scout\harness-inventory.md:1693 | A finished helper's transcript is last written at most 0.097 ... |
| t8-0102 | hooks\count-gate.mjs, hooks\unit-gate.mjs | docs\scout\harness-inventory.md:1694 (also 323) | From PreToolUse (the plan gate's allow) to the Agent call's ... |
| t8-0103 | hooks\count-gate.mjs | docs\scout\harness-inventory.md:1695 | count-gate.mjs's lock hold (one count of a 172-helper session ... |
| t8-0105 | hooks\fanout-gate.mjs, hooks\fanout-gate.test.mjs | docs\scout\harness-inventory.md:1697 (also 74, 264, 1076) | The app writes an api-request line each time it sends a ... |
| t8-0106 | hooks\window-ceiling.mjs | docs\scout\harness-inventory.md:1698 (also 217) | Context growth per call of this project's Opus helpers with ... |
| t8-0113 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1705 (also 289, 292, 425, 743, 816, 826, 1080, 1081, 1292) | Journal tool `tools/journal.mjs` with its rules ... |
| t8-0115 | ORCHESTRATION, harness\ENFORCEMENT-MATRIX.md | docs\scout\harness-inventory.md:1707 (also 75, 1085, 1086, 1162, 1299) | A hook added to `.claude/settings.json` in the same message ... |
| t9-0100 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1712 (also 10, 56, 81, 89, 166, 168, 1091, 1171) | The project setting skillListingMaxDescChars 1 (added to ... |
| t9-0101 | harness\PARALLEL-AUDIT.md | docs\scout\harness-inventory.md:1713 (also 10, 56, 81, 104, 655, 657, 663, 1091, 1169, 1291, 1292) | Lean helper definitions (.claude/agents/lean-<kind>.md, tools ... |
| wk1-0001 | ORCHESTRATION | docs\scout\harness-inventory.md:1716 (also 699, 1173) | The owner approved copying nine published skill texts for the ... |

## 6. Class N: no claim text in the repo

Four ids: three are made-up ids in hook tests or the live check (r57-0071, r57-0424, r57-9999), one (r57-0107) is cited as a basis without its claim; none is cited in `ORCHESTRATION.md`.

| Id | Cited in | Claim at | Claim |
|---|---|---|---|
| r57-0071 | hooks\creep-gate.test.mjs | none | citation only |
| r57-0107 | harness\PARALLEL-AUDIT.md | none | citation only |
| r57-0424 | hooks\fanout-gate.test.mjs | none | citation only |
| r57-9999 | harness\LIVE-CHECK-BUILD-KIT.md, hooks\build-kit.test.mjs, hooks\fanout-gate.test.mjs | none | citation only |

Context of the N ids: `r57-0071` and `r57-0424` are made-up records inside hook test fixtures; `r57-9999` is an invented unknown id used by tests and the live check; `r57-0107` is cited at `archive\docs\harness\PARALLEL-AUDIT.md:88` as the basis for the `autoCompactWindow` 400000 setting, with no claim stated.

## 7. Ids cited in ORCHESTRATION.md that rely on a figure stated nowhere in the repo

Checked: each of the 79 ids cited in `docs\orchestration\ORCHESTRATION.md` (class counts there: B 17, S 50, H 12, N 0), against the figure or observation in the sentence that cites it. In every case the figure the rule uses is stated in ORCHESTRATION's own sentence (for example line 102, "Five Sonnet readers at once took 4 minutes and 767,000 tokens", or the cost table at lines 117-125). **List: empty.**

Ids cited there that are only restated in HI (class H; the rule text is complete in ORCHESTRATION, the id adds no figure): fp1-0003, hc1-0102, lf-0105, r57-0032, r57-0056, r57-0126, r58-0077, r58-0111, r58-0119, t7-0108, t8-0115, wk1-0001. What would settle any wish to see an underlying record: the HE record book (not in this repo), or a line added to `.harness\journal\basis.jsonl` on the user's decision. Note: "no older than 26 minutes" (line 131) is stated inline and at HK line 65 and KR K4; the record r57-0615 itself is not in the repo.

DONE 2026-12-05 21:14 (shell clock)
