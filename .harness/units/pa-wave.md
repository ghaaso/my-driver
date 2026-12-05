# pa-wave: facts from docs\plan\product-timeline.md sections 4-7 (PT = that file). No verdict.
ORCHESTRATION.md read in full first (355 lines). Sections 4-7 = PT:118-366 read in full. Sections 1-3 only grepped (PT:61, 116).

## Part A: sessions
All rows: documents only unless noted; no session in the wave writes Rust or code (deliverables are .md files, PT:169-184). Helper column = PT:142, 6.1. "Parallel with" = same wave per PT:148-155.

| id | title/kind | model | effort | limit M | expected M (basis) | depends on | parallel with | helpers | code or docs | path:line |
|---|---|---|---|---|---|---|---|---|---|---|
| P01 | `build: ems-port-ledger` / build | Sonnet | high | 6.0 | 3.5 (TOKEN-COUNT row 04) | wave 1: U-1,U-4,U-5,U-6 answered; meter, keep-awake | P06, P21-P36 step 1 | none stated | docs (ledger) | PT:323, 140 |
| P06 | `build: ems-gap-scan` / build | Sonnet | high | 7.0 | 4.5 (RT §3 S2.1; TOKEN-COUNT rows 03,04,06) | wave 1 | P01, P21-P36 step 1 | none stated | docs | PT:324 |
| P21-P36 step 1 (16 sessions, one each) | `analyse: Pnn learn-<slug>` / analyse step 1 | Opus | high | 6.0 | 3.2 (hc1-0110 collect; "not a measurement of learning, 6.3") | wave 1 | all other wave-1 starts (18 sessions) | none: "The learning step has no helper" | docs; web learning; writes `docs\learning\Pnn-learning-record.md` | PT:325-340, 142, 133 |
| P21 step 2-3 | message to same session / analyse | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1 + 1.8; hc1-0110 analyse, read) | its LEARNING DONE (wave 2) | P22-P28 step 2, P11 | 1 Sonnet `read:` helper (lean-read) | docs; deliverable LOCATION-PRESENCE.md | PT:341, 169 |
| P22 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs INTEGRITY.md | PT:342, 170 |
| P23 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs FUEL-MILEAGE.md | PT:343, 171 |
| P24 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs FACE-CHECKS.md | PT:344, 172 |
| P25 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs WORKFLOW.md | PT:345, 173 |
| P26 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs PAY-LEDGER.md | PT:346, 174 |
| P27 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs REWARDS.md | PT:347, 175 |
| P28 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE (wave 2) | wave 2 | 1 Sonnet read | docs PRIVACY.md | PT:348, 176 |
| P29 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE; P12 and P13 passed (wave 4) | P30-P35 step 2, P08 | 1 Sonnet read | docs ADR-001 client technology | PT:349, 177 |
| P30 step 2-3 | same | Opus | high | 15.0 | 9.9 | same as P29 | wave 4 | 1 Sonnet read | docs ADR-002 | PT:350, 178 |
| P31 step 2-3 | same | Opus | high | 15.0 | 9.9 | same | wave 4 | 1 Sonnet read | docs ADR-003 | PT:351, 179 |
| P32 step 2-3 | same | Opus | high | 15.0 | 9.9 | same | wave 4 | 1 Sonnet read | docs ADR-004 | PT:352, 180 |
| P33 step 2-3 | same | Opus | high | 15.0 | 9.9 | same | wave 4 | 1 Sonnet read | docs ADR-005 | PT:353, 181 |
| P34 step 2-3 | same | Opus | high | 15.0 | 9.9 | same | wave 4 | 1 Sonnet read | docs ADR-006 | PT:354, 182 |
| P35 step 2-3 | same | Opus | high | 15.0 | 9.9 | same | wave 4 | 1 Sonnet read | docs ADR-007 | PT:355, 183 |
| P36 step 2-3 | same | Opus | high | 15.0 | 9.9 | its LEARNING DONE; ADR-001-007 DONE (wave 5) | P14, P15 | 1 Sonnet read; loads rust-type-design SKILL.md | docs ARCHITECTURE.md, MODULE-MAP.md, ADR-008, ADR-009 | PT:356, 184, 144 |
| P11 | `refute: ledger-gap-review` | Opus | high | 15.6 | 10.6 (r57-0173; RT refuter fence) | P01, P06 DONE (wave 2) | P21-P28 step 2 | none ("Reviewers have no helper", PT:142) | docs | PT:357 |
| P12 | `refute: design-review-movement` (P21-P24) | Opus | high | 15.6 | 10.6 | P21-P24 DONE (wave 3) | P13 | none | docs | PT:358 |
| P13 | `refute: design-review-work-privacy` (P25-P28) | Opus | high | 15.6 | 10.6 | P25-P28 DONE (wave 3) | P12 | none | docs | PT:359 |
| P14 | `refute: adr-review-core` (P29-P32) | Opus | high | 15.6 | 10.6 | P29-P32 DONE (wave 5) | P15, P36 step 2 | none | docs | PT:360 |
| P15 | `refute: adr-review-edge` (P33-P35) | Opus | high | 15.6 | 10.6 | P33-P35 DONE (wave 5) | P14, P36 step 2 | none | docs | PT:361 |
| P08 | `analyse: product-definition` (not learn-first) | Opus | high | 15.0 (12.0 + helper 3.0) | 9.9 (8.1+1.8) | P11, P12, P13 passed (wave 4) | P29-P35 step 2 | 1 Sonnet `build:` helper | docs | PT:362, 142, 153, 192 |
| P19 | `refute: final-review` (P08, P36) | Opus | high | 15.6 | 10.6 | P08, P36 DONE (wave 6) | none stated | none | docs | PT:363 |
| S1 | counter run | Haiku | low | 1.5 each, 6 runs | 0.4 each (TOKEN-COUNT S1 rows) | before each wave | n/a | n/a | tool/script | PT:364, 208 |

Brief files existing (names only), `docs\plan\briefs\P*.md` (46): P01-ems-port-ledger, P02-design-movement-integrity, P03-design-work-pay-rewards, P04-design-privacy, P05-architecture-options, P06-ems-gap-scan, P08-product-definition, P09-architecture, P11-design-review, P11-ledger-gap-review, P12-design-review-movement, P13-design-review-work-privacy, P14-adr-review-core, P15-adr-review-edge, P19-final-review, P21..P36 each as Pnn-learn-<slug> and Pnn-step2 (P21 location-presence, P22 location-device-integrity, P23 fuel-mileage, P24 face-checks, P25 workflow-sop, P26 pay-ledger, P27 rewards-competition, P28 privacy-law, P29 client-technology, P30 local-first-data, P31 offline-maps, P32 small-server, P33 notifications, P34 money-movement, P35 identity-keys, P36 rust-architecture). P02-P05, P09 are "SUPERSEDED, do not start" (PT:186). P11-design-review.md also exists (not in PT table). S1-token-counter.md is in briefs (not matched by P*).

## Part B: totals as written
- PT:125 "16 sessions, P21-P36"; PT:224 "Phase ... 301.5" M expected. 6.2 rows: P01,P06 8.0; learning 16 x 3.2 = 51.2; decision steps 16 x 9.9 = 158.4; P08 9.9; reviews 6 x 10.6 = 63.6; counter 6 x 0.4 = 2.4; repair reserve 8.0 (PT:217-224).
- PT:238 "90 M does not fit. Wave 1 alone holds 109.4 M of limits"; "The smallest cap that fits the full plan is about 307 M"; "if that repeats, spend is about 413 M and the cap that fits about 420 M" (setup phase "sessions 01-07: 45.3 M estimated, 62.11 M measured").
- Cap-rule table PT:228-236: wave 1 total 109.4; wave 2 195.6; wave 3 189.4; wave 4 299.8; wave 5 305.6; wave 6 306.5; end 301.5; all "no" under 90 M.
- PT:366 "Cap: full plan 301.5 M expected, largest start total 306.5 M, so about 307 M is the smallest cap that fits (about 420 M at the setup phase's 1.37 overrun); 90 M fits only the cut version of 6.4 (87.5 M expected, final start 88.9 M)."
- 6.4 cut version PT:246-257: 16 learn-first -> 4 merged Opus sessions, no step-3 helper, two reviews, 5 counter runs; "at the setup phase's 1.37 overrun it is about 120 M".
- Width: PT:312 "Wave 1 starts eighteen sessions, sixteen of them Opus. The app may refuse some starts (its session cap is not recorded here)". Wave 4: 7 architects + P08 = 8 starts (PT:153, 233). Wave 2: 8 step-2 + P11 (PT:151).
- Wall-clock/duration estimates: none found in 4-7 (grep for time terms found none beyond "idle for hours", PT:313). Meter readings: none quoted; PT:146 "the meter is read in an earlier message". Per-wave "Spent so far" figures are expected-figure arithmetic (PT:226).
- Cost cross-check PT:211: learning step "re-reads about 3.4-4.7 M"; decision step "about 6.3-8.1 M". PT:270 Fable alternative "about 40 M tokens per domain instead of 13.1 M".
- 7.1 context budget PT:266-268: fixed load "about 80 K"; step 3 "about 60-80 K"; study "about 100-110 K tokens"; without helper "about 170 K"; stop at "190 K window; 170 K for P36" (PT:136).
- U-2(b) "drop the step-3 helpers ... -28.8 M"; U-5(b) "-25.6 M"; U-7(b) "about 13.1 M expected each" (PT:302-307).

## Part C: scheduling lines
- PT:120 user words: "helper sessions for each domain ... Once it is done learning ... then we will provide it the problem and the decision ... Not before the learning, not during the learning, after it has done the learning."
- PT:126-128 Step 1 learning; "Step 2: only after it reports the learning done"; Step 3 plans and architects.
- PT:131 "Step 2 goes to the same session as a message from the orchestrator ... The session is kept idle between the steps, never ended or handed over."
- PT:132 two files per session; orchestrator sends step-2 "by path after the learning record ends in `LEARNING DONE`".
- PT:135 "Each step carries its own limit ... The orchestrator applies the cap rule before the start and again before sending the step-2 message".
- PT:136 learner stops at about 190 K window (170 K P36).
- PT:146 "Every wave starts together (DOC §4 L99). A wave of step-2 messages is a wave of starts: the meter is read in an earlier message, keep-awake is asked, and the counter runs first."
- Wave table PT:148-155 (quoted in Part A "depends on"). Wave 1 waits "the user's answers to the gating decisions of 7.4 (U-1, U-4, U-5, U-6 at least); meter and keep-awake". Wave 2: "the orchestrator may send earlier batches, each a wave with its own meter reading". Wave 4: "the architects have been idle since wave 1". Wave 5: "P36 is told by the orchestrator when a repair to an ADR lands".
- PT:157 "The phase ends when P19 has passed and any repair has landed. Development planning starts after that and is not priced here (decision U-8)."
- PT:159 idle sessions: "The seven architects learn in wave 1 and wait idle until wave 4 ... first step-3 call pays a cache write of the whole window, about 0.2 M each".
- PT:301-308 U-1..U-8 gate wave 1 / wave 2 limits / next phase. U-3(b) "count the first learners to finish with the counter and re-price waves 2-6 before wave 2".
- PT:312 "the orchestrator then starts the rest as slots free, P26, P28, P30 and P34 first".
- PT:313-314 idle architects must be checked after restart; "The orchestrator reads each record's 'Window' line before sending step 2."
- Hand-overs: none planned; 7.1 PT:263 "either way the learned state is lost" on handover/compaction; PT:136 stop line so step 3 "fits under the hand-over line".
- PT:193 reviewers "never read the learning records".

## Part D: harness components named in 4-7
- PT:136/266 "hand-over line" (247-273 K coordinator; 330 K checkpoint; 368 K compaction; C9 400 K) PT:263.
- PT:142 "agent type `lean-read`"; "`web-fetch` stand-in when WebFetch is not loaded".
- PT:146 "meter ... keep-awake ... the counter runs first" ; PT:208 "Counter run before each wave (S1), Haiku 1.5 / 0.4"; PT:364 S1 rows; PT:238 `docs\harness\TOKEN-COUNT.md`.
- PT:135 cap rule (DOC §5 L127, L131); PT:209 "Repair reserve ... pooled at the orchestrator (DOC §5 L128)".
- PT:159 "A session's prompt cache lives 1 hour (DOC §10 L210)" (caching).
- PT:282 "a new PreToolUse guard that refuses Read, Grep, Glob and shell reads of `docs\plan\` ... (a new hook: needs the user's word, C12 ...)"; PT:279 "no hook enforces it".
- PT:144 skills: rust-type-design for P36 step 3 only.
- PT:312 "The app may refuse some starts (its session cap is not recorded here)".
- Not named in 4-7: count-gate, fanout-gate, queue, lanes, worktrees, journal, pruning (grep of whole PT found none of these except 'lean-read' PT:142, 'keep-awake' PT:146; 'queue/lane/worktree/count-gate' no hits).
- Context (ORCHESTRATION.md, not PT): §4 L101 count-gate, 20-helper max; L102 queue of 4 slots; L107 no worktree isolation; §5 L112 fanout-gate not installed (C6); §7 L172 journal not installed; WIDTHS.md L23.

## Part E: later Rust build waves
- PT sections 4-7 say nothing on parallel writers, file ownership, test runs, cargo or number of writers; the phase is documents only.
- PT:157 "Development planning starts after that and is not priced here (decision U-8)."
- PT:308 U-8: "(a) the build-planning sessions run learn-first on Opus after P19, planned and capped as their own phase (seed of domains: the build plan and test strategy, workspace and lints, CI, EMS test vectors, from TL Part 3 Phase 3-4, `timeline-partD.md` sections 4-5); (b) plan them inside this phase's cap".
- PT:116 (section 3.2): "P-24 networked cargo tools (build); P-25 to P-28 (build); P-29, P-30 (field test); P-31 to P-33 (release)" deferred.
- PT:184 P36 deliverables: ARCHITECTURE.md, MODULE-MAP.md, ADR-008, ADR-009.
- ORCHESTRATION.md for the later waves: L200 "Two writers never edit the same file at the same time; parallel writers each get their own copy and land one at a time"; L201 each parallel line owns named files; L102 heavy test commands queue of at most 4 slots; L295 "Phase 4: clippy `-D warnings`, one target dir per unit outside OneDrive, `--offline --locked`, no download without the user's word"; L195 full suite only before work on a landed dependency and at the end; L181 split test files.

DONE 2026-12-05 13:35
