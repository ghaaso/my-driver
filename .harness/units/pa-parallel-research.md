# pa-parallel-research: facts from HE harness-kit/parallel/research (no verdict)

Root: C:\Users\User\Documents\projects\harness-engineering\harness-kit\parallel\research\ (abbreviated `R/`). Line counts: BUILD-IN 518, a1 263, c1 387, o1 129, o2 106, t1 223, w1 407. All read in full. ORCHESTRATION.md of My Driver read first (355 lines).
Status words are quoted as the reports write them. "Needs" = what the report names; where it names nothing, "no program named".

## General fact on all seven files
- R/BUILD-IN.md:3 — "**Status: design only.** Nothing here was built, run or measured."
- R/o2-report.md:4 — "Nothing here was run."; R/o1-report.md:94 — "Nothing in this file was run on this PC."; R/t1-report.md:6 — "Nothing was measured here."; R/c1-report.md:41 — "Arithmetic on a model, not a measurement."; R/a1-report.md:107 — "The ranking is reasoned, not measured."; R/w1-report.md:81 — "So every "survives" below is a hypothesis about direction, never about size."
- Programs/files named across reports exist only as design or in HE research-tree (not in My Driver): lane.mjs, tier-hook.mjs, recorder.ps1, width.mjs, cost.mjs, admit.mjs, watch.mjs, merge.mjs (all HE research-tree; BUILD-IN.md:19, 56-62, 303).

## PART A

### A1. a1-report.md (token allowance that refills, a few long units)
Scope: R/a1-report.md:1 — "# a1 report (final, step 4): a token allowance that refills, and a few long units". R/a1-report.md:9 — "No number is guessed: a missing one is a measurement (M1 to M11, in 3(e))."

| # | Proposes | Figure (as written) | Status word | Needs |
|---|---|---|---|---|
| 1 | Re-planning per window: spend rest at (1-u)/(1-s) of even rate | a1:13 "(A11, self-reported, confirmed)"; LinkedIn "median budget life +44 % / +149 % and impressions per spend +7.74 % / +10.52 % (A16, LinkedIn, self-reported, daily budgets...)" (a1:26) | a1:13 "We propose re-planning (hypothesis)"; a1:53 "Proposed (hypothesis)" | u per window (the meter), s (clock), usage per unit by class and model (M1, M2) (a1:57) |
| 2 | Window limits starts from the moment u runs ahead of s | none | a1:14 "(A82, confirmed inference)" | meter reading |
| 3 | Several windows: unit fits in every window; price = sum | "None measured. The sum is asymptotically optimal at large volume and "not optimal in general" (A22)" (a1:27) | A21-A23,A25,A29,A30 "confirmed" (published); assembly "hypothesis" (a1:117) | sizes of windows, k (M2), whether one-model unit draws on all-models week (M3) |
| 4 | Pick model by value minus summed price x window usage, redo counted | FrugalGPT "98.3 / 73.3 / 59.2 % lower cost in dollars" (A46); "mixture-of-thought 0.929 against 0.931 at 40 % of the cost" (A48); "RouteLLM 3.66x fewer GPT-4 calls than random routing" (A45); "none in tokens on code" (a1:28) | a1:67 "(hypothesis; A74, holds in part)" | pass rate, usage, redo cost by kind and model (M8) |
| 5 | Value order while a window limits | "Cost per click -72 / -67 / -79 %... Yahoo, self-reported, 3 campaigns, 24 h" (a1:29) | a1:114 "hypothesis (A12, self-reported; the split is only suggestive, A77)" | value measure per unit (M9) |
| 6 | Reserve = expected remaining usage of running units; no fixed fast finish | "Over-delivery 4.12 to 2.39 % and 3.8 to 3.4 % (A16, self-reported)" (a1:30) | A76 "refuted" (a1:203); reserve "self-reported; documentation" (a1:56) | usage of running units and meter lag (M11); M5, M6 |
| 7 | Provider facts (fetched 2026-11-19): 5-hour from first message, weekly fixed per account | a1:77 "The period starts when you send your first message, and your limit resets in full five hours later." | "confirmed" (a1:31), "documentation" | sizes unknown (M2); a1:84 "about 3.4 million subagent tokens in one 5-hour window, on the Pro plan in October, with a Workflow script (x09-0113...) It is not today's plan or setup and gives no k." |
| 8 | EASY++ backfilling: reservation for oldest unit that does not fit, shortest first | a1:88 "wait -23 %, bounded slowdown -37 %" vs EASY, four real logs, "100-1,152 processors, 28,490-223,407 jobs, mean run 73-188 minutes", simulator replay | A55 "confirmed"; applies to us A79 "holds in part" (a1:99): "If a unit needs one worker and nothing else... first come, first served." | enforced upper limit per unit (kill at cap), per class/model lengths (M10) |
| 9 | Error direction: caps are upper limit not prediction | a1:96 "Predicted, not corrected \| +49 % over users' \| +454 % \| +515 %" | confirmed (A57, A58) | none named |
| 10 | Speculative copy only when time saved is worth summed price x tokens | a1:34 "LATE 27 % faster (58 % with stragglers induced)... Dolly 34-46 % within 5 % of capacity; MapReduce 44 % and Mantri 32 %, both self-reported" | a1:118 "hypothesis (A64-A67; A80 in part)"; a1:101 "With 3 to 16 workers a 5 % cap is no worker" | M10 |
| 11 | Fixed batch: any order within 2 - 1/m; longest first 4/3 - 1/(3m) only with exact lengths | a1:35 "1.67-1.94 ... with 3-16 workers" | A68 "confirmed", analytic | lengths known |
| 12 | Budget in prompt vs gate | a1:71 "36.8 to 55.4 % at 50 calls (A52)"; "An agent told its costs still broke a hard budget in 32.8 % of tasks (A53, confirmed). So the limit belongs at the gate, not in the prompt." | A52 "holds in part", A53 "confirmed" | gate |
- Scale caveat: a1:121-133 "Every number of the token and scheduling steps is a measurement (M1-M11)"; a1:132 "What carries is the shape."
- Needs overall (a1:135-146): M1 "A count over transcripts on disk; no run."; others "each needs the owner's word, rule 3". No program, settings key, env var or Rust build named for the proposals themselves.
- Verdict tally a1:155-158: "48 CONFIRMED, 33 PARTIALLY, 1 REFUTED, 0 UNVERIFIABLE."
- Ranking (a1:111-119): ranks 1-7; a1:107 "The ranking is reasoned, not measured."

### A2. c1-report.md (one serial check shared by many workers)
Scope: R/c1-report.md:1 — "# c1 report (final, step 4): one serial check shared by many workers". Symbols a1... c1:4-5 "S = time of one check run, Z = a worker's own time between checks, c = check slots, N = workers".

| # | Proposes | Figure | Status word | Needs |
|---|---|---|---|---|
| 1 | Saturation N* = c(S+Z)/S | c1:12 "For c slots no source read states it: it is c (S + Z)/S, computed on the exact model" ; c1:14 "check is 79-92 % busy" at N* | c1:26 "(proven)" for c=1; c1:27 "C07 (computed)" for c>1 | c1:60 "assumes c runs side by side at full speed on one PC (C66), not measured" |
| 2 | Shorten the run (rank 1): side-by-side test files; selection in builder pre-check; full suite at gate until a dependency map | c1:15 "Shorter runs: 32 % on average, 54 % on long suites"; c1:112 "towards the longest file, about 270 s from 596 s, if the files are independent"; Facebook "half the cost, 99.9 % of faulty changes still caught (self-reported)"; Google "42-55 % with no miss (self-reported...)" (c1:30) | c1:117 "principle proven (C14, C15 in part; C38 in part); our numbers hypothesis" | independent test files; dependency map; "suite time with files side by side (rule measurement 4)" |
| 3 | Batch what waits at gate (rank 2) | c1:31 "72 % fewer runs at 2.8 % culprits, batch 9 (Ericsson, simulated; maximum 74 %), 41 % with flaky tests; 44-50 % on nine projects under 25 % failing"; c1:71 "99 % less median feedback time ... large projects with many concurrent builds (C26, in part)" | c1:127 "mechanism proven (C19, C20, C27); CI figures hold in part (C23-C26); fit to model sessions hypothesis" | p per change at the gate; flaky share |
| 4 | Test ahead on success path (rank 3) | c1:32 "P50 2.98x an oracle against 80x for one queue... (Uber, self-reported)"; "3.39-5.43 builds per change before a rollout, 1.85-2.57 after" | c1:140 "Mark: hypothesis." | gate design; p; window |
| 5 | Waiting worker starts next unit, with cap (rank 4) | c1:33 "68 % on one TATP transaction... does not carry" | c1:147 "Mark: hypothesis." | second unit ready; cap on changes in flight |
| 6 | Make queue visible/fair (rank 5): log slot count and waiters; shortest expected check then oldest; timeout above longest check | c1:34 "177 minutes waited against 365 run (780 commands)" | c1:151 "Mark: hypothesis." | lane log changes (HE lane.mjs) |
| 7 | Worker cap: keep case B | c1:153 | "c = 1 proven, c > 1 computed" | |
- Table by check length c1:82-86: "Minutes (ours: 596 s, C46) \| Reaches the cap with 2 slots only if Z/S < 0.5..."
- Lane today (c1:93-96): "One queue for every heavy command, 2 slots (C47)... Over 780 commands: 365 minutes of runs, about 177 minutes of waiting"; c1:101 "The coordinator cannot use the lane (C53)."
- Verdicts c1:206-207: "66 claims: 41 confirmed, 23 hold in part, 2 refuted, 0 cannot be checked."
- Addendum c1:269-373: A1-A16 production queues (GitHub, Shopify batch size 8, Rust ~10 PRs/day, Chromium, Tide, Mozilla); c1:270-272 "were not refuted, and are checked only for their quotes"; all "Self-reported".

### A3. o1-report.md (bottleneck detection and switching method)
Scope: R/o1-report.md:1 — "# o1: how a system finds its bottleneck and switches method (analysis, 2026-11-18)"; o1:6 "Tokens are out of scope here."
- o1:9 "Work out how many workers each resource can carry and run the smallest of those numbers." Status: o1:58 "Derived decision rule (HYPOTHESIS, untested; every step names its source)".
- Rows (table o1:31-54; marks o1:56 "Rows: 22. QUOTED 20, SUMMARY 1, REASONED 1."). Representative with figures:
  - Wait not CPU: o1:34 "Ousterhout: CPU near 100 %, disk at most 25 % busy; removing disk waits gains at most 19 % (median)." QUOTED. Needs lane `waited_ms` (logged).
  - Processor (Johnson): o1:35 "kept 85 % of peak at 200 % load; plain spinning past 100 % wastes up to 85 % of CPU"; needs `\System\Processor Queue Length` (not logged yet); "Running agent commands cannot be thrown away like spinners, so only the gate half carries".
  - Schroeder: o1:36 "MPL under 20 near-optimal in all 17 setups"; needs per-unit thread use, "one measured run is not enough".
  - Denning memory: o1:37 "analytic only, no measured gain"; needs `Available MBytes`, per-unit private-memory peak (suite "332 MB private, 494 MB working set: r57-0103").
  - Suleman serial step: o1:39 "within 1 % of the best thread count on 4 programs; up to 66 % less time"; o1:47 "17 % less time on average over 12 programs, against "as many threads as available cores", not against the best fixed count"; o1:10 "(no program it tested had both; refutation C2)... within 1 % (serial step) and 3 % (bandwidth) of the best fixed count, in a simulator."
  - Check by changes (QSP): o1:40 "none measured here" REASONED.
  - Breakwater/DAGOR/CoDel: o1:41 "about 5 % overhead at capacity, 5.7 % more goodput than SEDA at twice capacity; DAGOR: about 50 % higher success under chained overload"; "the lane saw 778 starts in two days".
  - MOCC: o1:43 "8 and 23 times faster than optimistic and locking at high conflict"; o1:43 "H = 10 means about 2^10 aborts, and agents' conflicts come in ones".
  - Moenkeberg-Weikum: o1:44 "1.5 times better mean and 1.8 times better 90th percentile than the best fixed level; threshold 1.3".
  - Throughput search: o1:52 "about 100 finished units per step: about 45 min at 27 s per lane command, many hours for agent pieces. Too slow as the main rule."
  - Switching cost: o1:54 CormCC "keeps at least 93 % ... drops at most about 20 %".
- Derived rule steps 1-7 o1:59-69; o1:19 "Act at the gate: hold new work back. Never stop running work, except at the memory floor."
- Carry-over: o1:72 "A signal that needs many completions does not carry over"; o1:73 "Only admission carries over, not pre-emption"; o1:74 "The papers' numbers do not carry over."; o1:75 "Few workers make the steps coarse. With 3 to 16 workers, one worker is 6 to 33 % of the level."
- Not tested o1:93-102: "the processor queue length; per-unit private memory over time; conflict counts between agents; T_work per piece or change; whether the suite slows on a loaded PC; the lane's queue wait under capacity 2."
- Refutation o1:108-117: C1-C8 all "PARTIALLY"; o1:106 "None of the eight claims was confirmed in full; none was refuted outright."
- Needs named: recorder.ps1 (every 2 s), lane log, `research-tree/tools/recorder.ps1` (o1:29).

### A4. o2-report.md (which scheduling method fits which scarce resource)
Scope: R/o2-report.md:1 — "# o2: which scheduling method fits which scarce resource. After refutation, 2026-11-18". o2:5 "Nothing here was run."
Table rows o2:39-52 (Mark column quoted):
- Processor alone: "Borg: +0.3 % cycles per instruction (CPI) per added task, mean CPI 1.58 shared against 1.53 dedicated (about 3 %)... one fit predicted 12,000 threads where 2,000 was measured" — quoted.
- Memory capacity: "Denning: one job past full memory gives "a complete collapse of service" (analytic...)... Autopilot: slack 23-31 % against 46-60 % by hand; OOM kills 0.002-0.013 per task-day against 0.069" — quoted. Needs per-job resident size history.
- Memory bandwidth: o2:41 "Four memory-bound copies 3.9 times slower (Core2), 2.7 (Opteron)... All figures are from 4- to 8-core chips of 2007-2011; the 7900X is not measured" — quoted.
- Serial check: o2:42 "Group commit preprint: flush-when-free within 0.1-1.3 % of the best tuned timer (one preprint, not peer reviewed)... Our own: 177 min waited against 355 min run over 778 commands (r57-0104)" — "quoted (group commit: one preprint)"; "side-by-side test files are untested (r57-0403)".
- Token allowance alone: o2:43 "Lottery 2:1 gave 2.01:1, but 10:1 gave 13.42:1 over 60 s. No paper measures a weekly or 5-hour window." — "quoted (mechanisms); reasoned (mapping to the window)". "Our own: 14 usage-limit episodes in October, 91 of 104 limit errors from subagents (own-data row 22)".
- Processor+memory: o2:44 "Dot product: up to 10 % fewer bins... DRF... large jobs up to 66 % faster in a trace simulation (synthetic)" — quoted.
- Processor/memory + check: o2:45 "Carbyne: 1.26 times efficiency and 1.59 times lower average job time than DRF" — "quoted (bounds, Carbyne); summary (Graphene's gain figures)".
- Tokens+processor, tokens+memory, tokens+check: o2:46-48 "No paper." — "reasoned".
- Workers of different speed: o2:49 LPT bounds — quoted (restated).
- Cheaper model: o2:50 "Hybrid LLM: ... large gap, 10.3 % loss at 40 %. RouteLLM 3.66 times cheaper on MT Bench, 1.41-1.49 times on MMLU and GSM8K... FrugalGPT 59-98 % cheaper (dollars)" — "quoted (money, calls); reasoned (tokens)". o2:26-27 "No paper tested coding agents, and all savings are counted in money or calls, not tokens."
- Several at once: o2:51 "list scheduling is within d + 1" — quoted (restated).
- Scarce resource changes: o2:52 "Bottleneck fairness: 75 Mbps against 160 under DRFQ (one run, two TCP flows...)"; o2:24 "that rule oscillated and lost more than half the throughput in one run" — quoted.
- Summary lines: o2:10-13 "Never kill a job for processor time"; "Kill the least important job first (Borg)"; o2:14-16 "Four memory-heavy copies ran 2.7 to 3.9 times slower".
- Gaps o2:73-89: "No paper schedules under a cumulative allowance that refills in windows of hours or days"; "No paper studies AI agents sharing one desktop."
- Not tested o2:91-95: "per-agent token, processor and memory use; whether the 5-hour window is fixed or rolling, and how cache reads count against it."
- Verdicts o2:6-7: "of the 8 claims... 4 are confirmed and 4 hold in part... None was refuted outright."
- Correction o2:29-30, 101-106: x05-0317 vs Graham bound.

### A5. t1-report.md (B-tree kind for a tree of sessions)
Scope: R/t1-report.md:1 — "# t1 report (final, step 4): which kind of B-tree fits a tree whose nodes are sessions". t1:6 "Marks: proven in the literature (P), observed in our files (O), hypothesis (H). Nothing was measured here."
- t1:8-19 answer: small job = "the bulk-loaded two-level tree we have" (H on P); growing job = "a split in the B-link form for unstarted keys only"; very large (L > b) = "more coordinator epochs or an inner level". Largest expected gain "Largest expected gain, unmeasured: fewer parent wakes (O: C09)".
- Verdict counts t1:23-28: "confirmed 65; holds in part 42; refuted 5; cannot be checked 3."
- Table rows t1:46-61 (figures): "Dremel: two levels "off the chart" for Q3 at 1:2900, three ran it, a fourth halved Q3"; "Astrolabe 8 x 5 = 40 summaries at 390,625 members (simulation)"; "RAO: 196K against 1,029K tokens and 1.8-2.5x faster with 83.9 % of delegations concurrent; 18x slower with 1.6 % concurrent (trained agents)" (t1:55); "B-epsilon: inserts 16x faster... BetrFS worked model 14.3x" (t1:53, an argument); "Bw-tree 18.7x BerkeleyDB (8 threads, the designers' benchmark)... but 1.5-4.5x slower than lock-based indexes when rebuilt" (t1:51); "Discord p99 reads 40-125 ms to 15 ms ... self-reported, uncontrolled" (t1:59).
- Session-cost figures: t1:76 "child P = 60,000 (a guess from about 60k per agent today) plus S0 = 10,000 (a guess); 79,000 is a main session's median first call in other repositories... five Sonnet readers used 767,000 tokens in four minutes (one trial)"; t1:79 "H0 = 432.4k, W* = 133.2k tokens, both from estimates; not measured on a tree run".
- Marks on proposed architecture t1:151-159: rank 1 "Mechanism P (C37-C42); transfer H, narrowed"; ranks 2-5 H; rank 6 "O (C16) and P"; rank 7 "P self-reported (C104)".
- Needs: t1:98 "From transcripts on disk (countable without a run: C91)"; t1:128-134 "Ten fixes edit `lib.mjs`, nine `status.mjs`, eight `watch.mjs` (C14): the fixes come first in every case"; `tree-plan.json`, `cost.mjs --from-transcripts`, "one script step under the run lock".
- t1:161-165 "Not proposed, and why: lock coupling...; Bw-tree help-along...; "merge once at the top" (C51 refuted)".
- t1:215-216 "Nothing was measured; every transfer to sessions is a hypothesis".

### A6. w1-report.md (several writers on one object)
Scope: R/w1-report.md:1 — "# w1 report (final, 2026-11-19): several writers on one object, as engines solve it, and what carries to sessions"
- w1:27-29 "Every engine figure is for units of seconds or less... On model sessions, one preprint, 4 writers, no repeated runs: version-checked writes 82.5 %, one agent 66.4 %, own worktrees 63.8 % (W62, W65 in part)." Status word: w1:188 "proven on model sessions at file grain, at most 4 writers, Sonnet 4.6, one preprint, no repeated runs (W62)"; w1:293-294 "W62's 82.5 against 63.8 % rests on one run per arm and is marked so."
- w1:30-33 "Nothing per file is enforced for harness builds today (W85, W88)." Needs: w1:116-118 "the tier hook sees only helper and session starts (W85), so no per-file owner, claim or version check exists for harness builds; the modes table, the merge script, the Write/Edit branch and the build plan are unbuilt (W88, record w1-0100). The Edit tool, shell writes and a hook that times out were never tested (W86)."
- Ranked architecture (w1:123-262), each part:
  - Part 1 Reshape shared places so writes commute (largest expected gain): "Doppel 38x OCC and 19x 2PL with every transaction on one hot key, 20 cores; 3x on a larger application (W40)" (w1:45); Mark w1:169-172 "mechanism proven in engines... for our edits a hypothesis"; needs M1, M5.
  - Part 2 Version-checked writes + diff + reservation + notice: Mark w1:188-191 "proven on model sessions at file grain...; region grain, the notice and the serious-only rule are hypotheses"; "writes through bash bypass it (W63)"; needs M2, M4, M7 (Edit-hook test).
  - Part 3 Claims below the file: "1 to 10 granules: useful I/O 7041.957 to 9437.987 in a 1977 simulation" (w1:44); "our count 3 (3 to 5) at once at file grain, 7 (5 to 7) at function grain" (w1:44), mark w1:208-209 "behaviour for sessions a hypothesis; enforcement depends on M7".
  - Part 4 Wait for known hot pair: w1:220 "Mark: hypothesis. No published direction"; W92 refuted (w1:224, 356).
  - Part 5 Checkpoints: w1:237 "Mark: hypothesis (W94, holds in part)"; "none was ever measured (W71)".
  - Part 6 Serial check: w1:248 "proven as practice (W80, self-reported)"; w1:250-251 "at 596 s per run here (W84) one check per landing allows about 6 landings an hour; ... the check binds when T < 10N minutes... (computed, hypothesis...)".
  - Part 7 Structured merge last: "About 24 % fewer reported conflicts on 34,030 scenarios (W49)"; "5 times faster on average than pure tree merge (W50)"; w1:258 "proven for human merges...; a hypothesis for session edits".
- Agent conflict rates w1:51: "19.8 % of same-agent and 41.7 % of cross-agent co-active pairs, textual, a lower bound (W58); 27.67 % of unmerged agent PRs against their base (W60); STORM's overlap 21.7 % at 4 writers, 35.1 % at 8 (W64)".
- Dropped w1:264-268: "deterministic order...; transforms...; a CRDT of a whole file...; escrow on text...; one owner per file as the default".
- Ratio w1:138-144 "(W90, hypothesis, holds in part)". Measurements M1-M9 w1:146-162 ("count needs no run, run needs the owner's word under rule 3").
- Verdicts w1:309-314: "confirmed 57; holds in part 39; refuted 1; cannot be checked 1."
- Variance w1:291-294 "STORM, CAID and Co-Coder report no repeated runs in the lines read".

## PART B. BUILD-IN.md
- Title R/BUILD-IN.md:1 — "# Building the decision rule into the harness and the tree (2026-11-18, gated, refuted and folded)".
- BUILD-IN:3 — "**Status: design only.** Nothing here was built, run or measured. Task r57-0504."
- BUILD-IN:12 — "*Harness* = a coordinating session, its helpers and child sessions, heavy commands through the lane. *Tree* = the research tree's scripts in `research-tree/tcb/`, where a node is a session."
- What is proposed to be built (BUILD-IN:19-20): "One pure function, `widths(facts)` in a new `research-tree/tcb/width.mjs`..."; "Gates: lane.mjs (heavy commands), the tier hook (helpers, child sessions), admit `decide` and the watcher's start test (tree)."
- Defaults until measured (BUILD-IN:25-26): "Until a measurement exists each gate keeps today's numbers, mostly guesses or null; the first build steps change no behaviour... and today nothing acts at the memory floor (the governor matches nothing)."
- Left out / limits, with reasons (quotes):
  - BUILD-IN:140-141 "an N_max above N_ceiling or 3 stays a refusal ('ceiling'), not a clamp".
  - BUILD-IN:189-193 (D7) "The hook logs, and does not refuse, a Bash or PowerShell call that starts Node outside lane.mjs. A refusal would block the model ladder run, which "loads every core for an hour or more"... Lane use stays a convention (C14, C15): a named limit, now with an audit."
  - BUILD-IN:174-180 no lock: "The case against a lock is its release: a helper that crashes never releases what it took".
  - BUILD-IN:154-156 Retry: "A refused start leaves no ticket, so the retry is a step the coordinator must remember: a named limit."
  - BUILD-IN:161-165 "So the width part is wired in the user settings, where every folder's sessions load it, while routes stay project-only (hyp; B10 tests it in another folder and on a workflow helper)."
  - BUILD-IN:113 "the 5-hour window gives no width until it is read".
  - BUILD-IN:229-231 "the routes file stays the routing (C168); no move below it until a quality gap is measured on our work (C154)".
  - BUILD-IN:301-302 "Named limits: the Edit hook is untested (C48, C114) and writes through Bash or PowerShell are not seen".
  - BUILD-IN:365-366 "No automatic stop at the floor. No script stops a session (C72)".
- Section 3 (BUILD-IN:341-371) "What the tree needs that the harness does not" (7 items), incl. item 4 "Handover and starts are bound to turns."
- Section 6 "Not known" BUILD-IN:440-461: e.g. "Whether a hook in the user settings fires in sessions of other folders, in a tree run that loads its own settings, and for helpers a workflow script starts."; "Whether the 5-hour window is fixed or rolling; how cached reads count"; "The cost of a process query every 2 s, of loading `width.mjs` in each hook and lane call, of a ticket folder poll."
- Order / plan (BUILD-IN:373-392, section 4 "Build order"): BUILD-IN:375 "First the pieces that need no measurement; none changes behaviour until its inputs exist. Checks are named, not run." Table rows B1-B14 with "Depends on":
  - B1 corrections (nothing); B2 `width.mjs` with today's numbers, no caller (nothing); B3 `lane-stats.mjs` (nothing); B4 `unit-costs.mjs` for helpers (nothing); B5 `lane.mjs` repairs (nothing); B6 `tier-hook.mjs` fail-closed wrapper and log lines (nothing); B7 audit of Node outside lane (B6); B8 usage reader, "first the session tool `get_usage`; failing it, a usage file...; then a status-line logger" (a test of each in that order (C32)); B9 `recorder.ps1` (B5; "the owner's word: running it is measurement 1"); B10 width gate in tier hook "wired in the user settings" (B2, B4, B6, B8); B11 lane count from width (B2, B3, B5, B9); B12 tree `width.mjs` in admit/watcher (FX-CLAIM, FX-CLOSE, FX-PLAN, FX-CGATE built (r57-0507); B2); B13 tree `planAct` order (FX-PLAN; B12); B14 several writers modes table/merge script (the Edit-hook test (C114); measurement 5; B6).
  - BUILD-IN:337 "so it is built after them (B12)".
- Installing the kit into another repository: grep of BUILD-IN.md for "another repo|other repo|install|portab|kit-" returned no match. The only order or plan in the file is the B1-B14 build order inside HE (above). The file names HE-specific paths: research-tree/tcb/, research-tree/tools/, research-tree/lane/, research-tree/build/, `.claude/settings.json`, user settings.
- Verdicts BUILD-IN:465-474 — "Gate: 174 PASS of 174. It checked only that each quote stands at its cited place, not that the claim follows from it."; "168 confirmed, 22 hold in part, 0 refuted, 5 cannot be checked... After the fold: 172 confirmed, 22 hold in part, 0 refuted, 1 cannot be checked."
- Measurements named as eight: BUILD-IN:5-6 "the eight measurements are its section "Numbers to compute here" (r57-0511)".
- Figures cited in BUILD-IN: "596 s per suite run (C13, C115)" (BUILD-IN:80); "780 (C12), 28 s per command on average (364.6 min over 780)" (BUILD-IN:269); "Hook: about 37 ms per call already paid (C46)" (BUILD-IN:106); "b1 stopped at 135,000 tokens, 64,000 of them fixed load (C36...)" (BUILD-IN:349); "The lowest free memory on record is 7,306 MB (C118)" (BUILD-IN:214); "Two readings (C28, C29) put Sonnet near or above 600,000 tokens per point" (BUILD-IN:452); "the five readers of b1's session sum to the 584,000 tokens of its state file (C28...)" (BUILD-IN:382); "four helpers... 11 of 404 meta files" (BUILD-IN:171).

## PART C. Lookups (bash library/lookup.sh -f <id> from HE root; 20 ids)
- r57-0115 — measured — "Five Sonnet readers started together used 767,000 tokens in four minutes and less than one point of the week's usage (one trial, 2026-11-18)."
- r57-0159 — measured — "4 test files... at once each took 1.06-1.15 times their time alone (c_eff 3.67 of 4; processor mean 25.9 %, peak 48.6 %; at least 13.1 GB free)... lane's capacity was set to 4... selftest.test.mjs (31 tests, 221 s alone) splits into 4 shards that run at once in 67-70 s... full suite as 25 files at --test-concurrency=8 beside the 4 shards took 120.4 s... against 264 s and 596 s before. Once, status T1 failed at 4 at once and passed alone twice. Above 4 at once not measured." (2026-11-19)
- r57-0103 — measured — "One run of the tree's test suite (1,018 tests: 965 pass, 53 skipped...) took 596 s with one test file at a time (--test-concurrency=1), peaking at 494 MB working set (private memory 332 MB) and 12 processes... about 3 of 24 threads busy on average; one run only, side-by-side files untested."
- r57-0104 — measured (superseded by r57-0127) — "over 778 logged commands... ran 355 minutes and waited about 177 minutes in that queue; capacity 1".
- r57-0127 — measured — "780 commands... ran 365 minutes and waited about 177 minutes; two ran at once for 41 of the 324 minutes... first at 03:50 on 2026-11-17... never three; the log holds times only, no memory or tokens." capacity.txt holds 2.
- r57-0123 — measured — "Over 25 recorded episodes... serial queue in 8, blocked program starts in 6, memory in 4, the token allowance in 4, the processor in 3... five episodes had two limits at once. The processor share of a single job, the memory peak of a model run and the tokens of any run were never measured."
- r57-0418 — status reasoned (kind hypothesis) — "helper orchestrator hears from them only by polling... about 20-35 polls of 60-110 K over B1-1, 1.5-3.5 M tokens, against the 0.42 M a batch orchestrator would save"; note "The polls are computed from one probe's cost per call; no helper orchestrator has run a real batch here."
- r57-0184 — measured — "60.1 M tokens, the session 9.7 M and ten helpers 50.4 M... four of nine helpers stopped at or past their window or token limits; the apply helpers' limits (3 M expected, 6 M) were a guess... three overran." windows 103-271 K.
- r58-0102 — measured — "Three lean Sonnet readers... 0.60 M, 0.80 M and 0.90 M tokens... 14, 19 and 18 messages, about 45 K a message... limit was 4 M each on an expected 2 M (basis r57-0115). The top session stood at 7.25 M over 36 messages... about 200 K a message."
- r57-0173 — measured — "Opus builder unit with all its helpers... median 32.3 M tokens (quartiles 18.5 and 38.0 M, n = 16, 5.5 to 48.0 M) against 11.7 M planned; blind Opus refuter median 10.6 M (n = 16) against 5.4 M; Sonnet and Haiku readers, runners and extractors 0.4 to 1.1 M each. Builders spent 4 to 10 % of their time in test runs... A root's call cost about 0.24 M... The meter took about 62 M tokens a point, not 40 M. One build, one repository, one week's meter: a basis for the next estimate, not a law."
- r57-0006 — status owner (kind ruling) — "Work that can run at the same time is started at the same time". No figure; quote "drop that 20 minutes down to 5 minutes".
- r57-0603 — observed (mistake) — "Helpers were put on the most expensive model for reading and writing-up, and were run one after another where they could run together." No figure.
- t8-0109 — measured — "26 of 26 refusals ("Concurrent subagent limit reached") came with 20 running and 178 successful starts came at 19 or fewer; the variable `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` raises it". Env var named.
- t9-0102 — measured — "296 helper cache lapses (5-10 min gaps) cost 46.2 M tokens; 195 of them (35.0 M, 76 %) followed a shell call, and 146 of 274 foreground shell calls set a 300,000 ms timeout... about 154 K tokens per lapse... a check is proposed, not built."
- hc1-0104 — measured — "a haiku helper that used no tool took 56,120 tokens in all, a nested one 59,108, one with 10 shell calls 70,029... median of 59,000 tokens for helpers and 86,000 for main sessions here".
- hc1-0110 — measured — "collect on Sonnet 3.2 million (49 helpers), read on Sonnet 1.8 million, run on Sonnet 1.4 million, extract on Haiku 0.83 million (26), analyse on Opus 8.1 million (19), refute on Opus 8.7 million (8); Opus main sessions that orchestrated: median 4.4 million, 34 calls, peak context 155,000 (14 sessions); research helpers read many sources, so these are not the cost of building a unit."
- t7-0602 — measured (kind mistake) — "three Sonnet case builders used 12.40 M tokens for 50 cases (about 248 K a case), the unit hit its 20 M limit after 10 of 74 reviewer calls, and the whole replay cost about 33.7 M against 9.4 M expected."
- r57-0175 — measured — "weekly all-models meter follows fresh tokens... a cached re-read weighs about 1 % of an Opus fresh token; per fresh token, relative to Opus, Sonnet 0.15-0.5, Haiku 0.15-0.8, Fable 2.7-5.6 (ranges over fits..., one week, whole-percent readings)... Counting every token equally (about 62 M a point, r57-0170) fits worst."
- r57-0171 — measured — "hand-over point: orientation 17 calls, 2.33 M tokens and 169 K of context at the first work call, so ORCHESTRATION.md section 5's formula gives W* 247 to 273 K (220 to 245 K after a compaction), not the 129 K planned."
- r57-0414 — status reasoned (kind hypothesis) — "Untested decision rule, version 2"; note "Bid-price control is analytic and asymptotically optimal only at large volume; at tens of units no usable number exists (r57-0413)." (output was cut at 1600 characters).
Record ids met but not looked up (cap 20): r57-0029..r57-0035, r57-0405 etc., hc1-0102, r57-0008, b1-01xx, o1-0101, o1-0102, x09-0113 (a1:84, "about 3.4 million subagent tokens in one 5-hour window"), r57-0614, r57-0615, r57-0170 (62 M a point), r57-0210, r57-0176, r57-0155, r57-0208, t7-0100..0103, r57-0401, r57-0403, c1-0403, a1-0500, hc1-0100, hc1-0101.

## PART D. Code/test builds vs documents/research; Rust
Searched the seven files for Rust, cargo, clippy, "document", "research session", "code".
- Rust: grep of the seven files (matching lines: c1-report 8, all others 0) finds "Rust" only as the Rust compiler project's own CI, an example of a serial gate: R/c1-report.md:86 "(Rust rolls up by hand with a CI run of about 3 hours, C37)"; R/c1-report.md:324 "**A9.** Rust's serial gate: "at most a single auto build is being executed"... "The maximum number of PRs we can merge in a day is around ~10." Self-reported"; R/c1-report.md:333 "**A10.** Rust's rollups". No cargo or clippy match; no statement about Rust builds of a product. The kit pieces named are Node (`.mjs`) and PowerShell: BUILD-IN:19 "`research-tree/tcb/width.mjs`"; BUILD-IN:56 "`research-tree/tools/unit-costs.mjs`"; BUILD-IN:58 "`recorder.ps1` main loop".
- Code/test-build scope statements:
  - R/c1-report.md:30 — "Rank 1: side-by-side files; selection in the pre-check; full suite at the gate until a dependency map exists".
  - R/c1-report.md:112-113 — "Run the suite's test files side by side (C58: towards the longest file, about 270 s from 596 s, if the files are independent)".
  - R/c1-report.md:83-84 — "Seconds... No method pays; selection made short suites slower (C38)".
  - R/c1-report.md:71 — "A test-to-file or build-target map; months of history for prediction; flaky labels; a suite over a minute".
  - R/w1-report.md:116-118 — "no per-file owner, claim or version check exists for harness builds".
  - R/w1-report.md:66 — "the test suite states only the invariants it tests (W43)".
  - R/w1-report.md:275-276 — "Dirty reads by the judge: a test run in one working copy sees another unit's half-done edits".
  - R/w1-report.md:113-114 — "in the tree, writers already have own copies (staging)".
  - R/w1-report.md:40 — "For builds, own copies are the floor, not the method that gains".
  - R/BUILD-IN.md:282-283 — "*Harness:* building the 13 fixes and 0b, several builders on `lib.mjs`, `status.mjs`, `watch.mjs`, `thresholds.json`: 20 shared places, 9 separate entries, 7 ordered sequences, 4 same statements".
  - R/BUILD-IN.md:290 — "*Tree at run time:* no shared work file by construction".
  - R/o1-report.md:36 — "Processor or any... busy threads per unit from runs (suite 3.1 average, 12 peak of 24: r57-0103; one run)".
  - R/o1-report.md:35 — "The processor load comes from builds, tests and model checks" (o2:39 form: "The processor load comes from builds, tests and model checks, not from waiting on the model.").
  - R/o1-report.md:21 — "Suleman's square root sets the number of workers only if each worker's piece passes the check once. If the check runs once per change, it caps output at its capacity per check time".
- Document/research session scope statements:
  - R/t1-report.md:1,6 — about "a tree whose nodes are sessions" (research tree); R/t1-report.md:64 — "the transfer to sessions is reasoned from what a session is (minutes per unit, tokens to redo, a bounded window, no pause, 3 to 16 at once, a rerun differs)".
  - R/t1-report.md:189-192 — "any study with 3 to 16 writers whose units last minutes (all six collect files)... coding or research sessions".
  - R/t1-report.md:75-76 — "There is no stream of new questions during a run today (keys frozen, R46)" (research-tree keys; C110 in t1:52).
  - R/a1-report.md:28 — "none in tokens on code"; R/a1-report.md:71 "Budgets on code (not model choice)... 500 SWE-bench Verified tasks".
  - R/a1-report.md:84 — "about 3.4 million subagent tokens in one 5-hour window, on the Pro plan in October, with a Workflow script".
  - R/o2-report.md:79-81 — "All model-routing savings are in money or share of calls, never tokens, and none tested code or tool use."; o2:26-27 "No paper tested coding agents".
  - R/o2-report.md:50 — "The cheap model's gap on coding work is small and measured; a check (tests, type check) can act as the scorer (untested)." (as written in the "Must be true here" column; o2:5 labels that column "my own reasoning (`reasoned`)", o2:35).
  - R/w1-report.md:166 — "Part 1... a number that must be "the next free one" (a migration number, an id)"; w1:99 "not for free text".
  - R/w1-report.md:228 — "a hot edit such as a registry line is a small, late part of a unit" (w1:172-173); w1:43 "Co-Coder... generation from a specification".
- Sentences on one-resource-binding / token-only applicability:
  - R/o2-report.md:46 — "Tokens and processor rarely bind at once: an agent waiting on the model uses little processor. Holds only for runs that both call the model and build or test".
  - R/a1-report.md:99 — "only where a unit needs a share of something that is not free now (a window, memory, the check)".
  - R/a1-report.md:113-116 — table column "Small project (demand under the windows)": rank 1 "Prices zero: the better model; usage breaks ties"; ranks 2 and 5 "Inactive"/"No effect".
  - R/BUILD-IN.md:116 — "a limit hit early... holds every start and is reported, never waited on".
- Nothing in the seven files divides findings by Rust vs non-Rust or by "document session" vs "code session" in those words; the lines above are the nearest statements.

## Unreadable / not done
- All seven files read in full. r57-0414 lookup output cut by head -c 1600 (kind hypothesis, status reasoned). No HE program run other than lookup.sh. No helpers started.

DONE Sat Dec  5 13:37:16 PST 2026
