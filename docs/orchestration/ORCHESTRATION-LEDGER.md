# Ledger of ORCHESTRATION.md

Written 2026-12-05 by session 01 (orch-doc-author). One row per entry of the three checklists in `docs\orchestration\work\` (`checklist-harness.md`, `checklist-ems-design.md`, `checklist-ship-plan.md`), each a heading, numbered item, rule id or table row of a source file, with its line range in that file. Dispositions: `kept verbatim` (rule and wording or table kept with its record ids), `adapted` (rule kept; paths, names, tools or models changed, or restated compactly; the reason says what changed), `superseded by harness-engineering (<conflict id>)` (an EMS rule that conflicts with HE; HE's rule is in the document), `omitted` (not a process rule for My Driver; the reason says why). "Landed in" is the section of `ORCHESTRATION.md`. Rows were generated from session 01's disposition rules by source line range (the most specific range wins); a heading row takes the disposition of its section.

Conflict ids: B1-B13 are `docs\plan\session-timeline.md` Part 0 B; OS C1-C10 are `docs\scout\orchestration-doc-sources.md` §5.3. Every OS conflict between EMS and HE (C1-C7, C10) has at least one `superseded` row: C1 (ED L98, L562-563; SP L1573-1574), C2 (ED L313-334, L559-561; SP L1583-1589 and the multi-pass rulings), C3 (ED L618-623), C4 (ED L321-331), C5 (ED L386, L388-524), C6 (B6: EMS's "omit `model` when `agentType` pins it" is stated in the EMS skill, which was not imported (MANIFEST "Not copied"); the HE rule "always pass `model`" is in §3), C7 (SP L1575-1582), C10 (SP L1575-1582). C8 and C9 are internal to HE: C8 is open decision A7; C9 is the RT L27-29 row. B9 (Workflow), B10 (tier), B11 (PR resume), B12 (slot lock, load rule) are `superseded` rows; B13 is the `omitted` EMS program content.

Checklist caveats (from the helpers): section and paragraph text between entries is folded into the preceding entry's range; header rows of tables are rows; ED code blocks are split by command; SP Part C (process-rule flags outside §0/§7) is a keyword scan plus reading, rows labelled `flag`. Session 01 itself read SP §6.6 (L1504-1530), the P1 cold-resume trial (L322-328) and L1553-1558 because they were flagged.

## Counts

| Disposition | Rows |
|---|---|
| kept verbatim | 42 |
| adapted | 265 |
| superseded by harness-engineering | 53 |
| omitted | 664 |
| **total** | **1024** |

Source silent / not placed: none of the sources states a role-naming scheme, a keep-or-destroy rule, or a way to record results without HE's journal; the document says "source silent" there.

### HK: harness-kit\ORCHESTRATION.md (99 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H1-1 | L1-1 | heading: # Orchestration guide: for a session about to start helpers | adapted | record-book command `library/lookup.sh` and branch `bilal/build` marked "not in this project"; status key kept | §0 |
| H1-2 | L3-8 | para: Read this before you start helpers. Each rule | adapted | record-book command `library/lookup.sh` and branch `bilal/build` marked "not in this project"; status key kept | §0 |
| H1-3 | L10-10 | heading: ## 1. The kind of job decides the model | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-4 | L12-13 | para: Give every helper a kind, use the lean | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-5 | L15-15 | row: kind | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-6 | L17-17 | row: locate | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-7 | L18-18 | row: extract | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-8 | L19-19 | row: read | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-9 | L20-20 | row: collect | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-10 | L21-21 | row: run | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-11 | L22-22 | row: build | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-12 | L23-23 | row: build-invariant | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-13 | L24-24 | row: analyse | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-14 | L25-25 | row: refute | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-15 | L26-26 | row: orchestrate | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-16 | L27-27 | row: orchestrate-deep | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-17 | L28-28 | row: design | adapted | HE table kept in the ledger; models applied under binding decision 6; each disagreement open | §3, §16 A1-A10 |
| H1-18 | L29-29 | row: test | adapted | HE table kept in the ledger; models applied under binding decision 6; `test` narrowed from "Haiku or Sonnet" to Haiku by binding decision 6 (no §16 row: the user's rule decides it); other disagreements open in §16 | §3, §16 A1-A10 |
| H1-19 | L31-31 | para: Never mythos. Source: `.claude/hooks/tier-routes.json` [observed, r57-0005, r57-0035 | adapted | "never mythos" kept; tier-routes.json not imported (A10) | §3 |
| H1-20 | L33-33 | item: - Per fresh token on the weekly meter, | adapted | restated with record ids; lean types: only lean-read installed (C14) | §3 |
| H1-21 | L34-34 | item: - Whether Sonnet or Haiku gives the same | adapted | restated with record ids; lean types: only lean-read installed (C14) | §3 |
| H1-22 | L35-35 | item: - The lean helper types (`.claude/agents/lean-*.md`) load five | adapted | restated with record ids; lean types: only lean-read installed (C14) | §3 |
| H1-23 | L36-36 | item: - A one-command job (one search, one file | adapted | restated with record ids; lean types: only lean-read installed (C14) | §3 |
| H1-24 | L37-37 | item: - A session cannot change its own model | adapted | restated with record ids; lean types: only lean-read installed (C14) | §3 |
| H1-25 | L39-39 | heading: ## 2. How many at once | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-26 | L41-41 | item: - Start together all work that can run | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-27 | L42-42 | item: - Five Sonnet readers at once took 4 | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-28 | L43-43 | item: - Keep helpers running at once under 20, | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-29 | L44-44 | item: - Heavy test commands go through a queue | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-30 | L45-45 | item: - No middle helper between you and leaf | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-31 | L46-46 | item: - Width does not change total tokens, except | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-32 | L47-47 | item: - The best width for ordinary work is | adapted | restated with record ids; kit-count-gate named only where installed | §4 |
| H1-33 | L49-49 | heading: ## 3. A limit for every helper, a cap for the job, the meter before each wave | adapted | restated; kit-fanout-gate not installed (C6), limit line unenforced | §5 |
| H1-34 | L51-51 | item: - Every helper brief carries the line `token | adapted | restated; kit-fanout-gate not installed (C6), limit line unenforced | §5 |
| H1-35 | L52-52 | item: - Take E from the measured cost of | adapted | restated; kit-fanout-gate not installed (C6), limit line unenforced | §5 |
| H1-36 | L54-54 | row: role (median or range) | kept verbatim | cost table kept with record ids | §5 |
| H1-37 | L56-56 | row: Sonnet reader filling a fixed table from a 90-line brief | kept verbatim | cost table kept with record ids | §5 |
| H1-38 | L57-57 | row: Sonnet or Haiku reader, runner, extractor in the build | kept verbatim | cost table kept with record ids | §5 |
| H1-39 | L58-58 | row: Sonnet builder of one small script | kept verbatim | cost table kept with record ids | §5 |
| H1-40 | L59-59 | row: research helpers: collect (Sonnet) / read (Sonnet) / extract (Haiku) | kept verbatim | cost table kept with record ids | §5 |
| H1-41 | L60-60 | row: research helpers: analyse / refute (Opus) | kept verbatim | cost table kept with record ids | §5 |
| H1-42 | L61-61 | row: blind Opus refuter of one build unit | kept verbatim | cost table kept with record ids | §5 |
| H1-43 | L62-62 | row: Opus builder unit with all its helpers | kept verbatim | cost table kept with record ids | §5 |
| H1-44 | L64-64 | item: - Agree a cap for the whole job | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-45 | L65-65 | item: - Read the usage meter in a message | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-46 | L66-66 | item: - Price every step in the plan, building | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-47 | L67-67 | item: - Count tokens as input + cache creation | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-48 | L68-68 | item: - A helper that reaches its limit stops | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-49 | L69-69 | item: - The five-hour and weekly windows reset in | adapted | restated; `.harness\` re-pointed; kit-tokens not in project | §5 |
| H1-50 | L71-71 | heading: ## 4. What a brief holds | adapted | restated with record ids | §6 |
| H1-51 | L73-73 | item: - The goal; the files to read, as | adapted | restated with record ids | §6 |
| H1-52 | L74-74 | item: - The person's own words in full, or | adapted | restated with record ids | §6 |
| H1-53 | L75-75 | item: - A return under 2 K tokens; the | adapted | restated with record ids | §6 |
| H1-54 | L76-76 | item: - Short: the research run's briefs filled helpers' | adapted | restated with record ids | §6 |
| H1-55 | L77-77 | item: - Times and meter readings copied from the | adapted | restated with record ids | §6 |
| H1-56 | L78-78 | item: - Instructions inside archived documents or fetched pages | adapted | restated with record ids | §6 |
| H1-57 | L79-79 | item: - Do not name the output `report.md`: the | adapted | restated with record ids | §6 |
| H1-58 | L81-81 | heading: ## 5. Your own window and when to hand over | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-59 | L83-83 | item: - The coordinating session only coordinates; reading, building | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-60 | L84-84 | item: - Every call re-reads your whole window: a | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-61 | L85-85 | item: - Hand over through a state file at | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-62 | L86-86 | item: - A helper that is not a coordinator | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-63 | L87-87 | item: - A successor session starts only on a | adapted | restated; clause "or on the turn after one of its own sessions ends" added from HI L1158 (r57-0109, r57-0126, PROVEN) | §7 |
| H1-64 | L88-88 | item: - Helpers hand back through a file whose | adapted | restated; `.harness\` re-pointed; commit authority is C2 | §7 |
| H1-65 | L89-89 | item: - The session that finishes work records its | adapted | `tools/journal.mjs` and commit-msg hook not in this project; results recorded in output files | §7 |
| H1-66 | L90-90 | item: - A done claim is not evidence: 7 | kept verbatim | kept with record ids | §7 |
| H1-67 | L92-92 | heading: ## 6. Tests and reviews | adapted | restated with record ids | §8 |
| H1-68 | L94-94 | item: - Run a test or review only if | adapted | restated with record ids | §8 |
| H1-69 | L95-95 | item: - Builders spent 4-10 % of their time | adapted | restated with record ids | §8 |
| H1-70 | L96-96 | item: - Split long test files and run files | adapted | restated with record ids | §8 |
| H1-71 | L97-97 | item: - State `Deliverable: <path>` at the start; build | adapted | restated with record ids | §8 |
| H1-72 | L98-98 | item: - One blind review per deliverable at most; | adapted | restated with record ids | §8 |
| H1-73 | L99-99 | item: - A test that fails under load and | adapted | restated with record ids | §8 |
| H1-74 | L101-101 | heading: ## 7. Waiting and caches | adapted | restated with record ids | §10 |
| H1-75 | L103-103 | item: - A helper's prompt cache lives 5 minutes, | adapted | restated with record ids | §10 |
| H1-76 | L104-104 | item: - Keep a helper's shell calls under 240 | adapted | restated with record ids | §10 |
| H1-77 | L105-105 | item: - Do not poll: a background command's end | adapted | restated with record ids | §10 |
| H1-78 | L106-106 | item: - The shell tool refuses a bare `sleep | adapted | restated with record ids | §10 |
| H1-79 | L107-107 | item: - A wake re-reads the waiting session's window; | adapted | restated with record ids | §10 |
| H1-80 | L108-108 | item: - An app restart kills helpers: have them | adapted | restated with record ids | §10 |
| H1-81 | L109-109 | item: - Tell a cache lapse from a prefix | adapted | restated with record ids | §10 |
| H1-82 | L111-111 | heading: ## 8. Effort | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-83 | L113-113 | item: - What an effort level costs on the | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-84 | L114-114 | item: - "Overthinking": not recorded; no record measures a | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-85 | L115-115 | item: - Designed, never run: raise effort on the | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-86 | L116-116 | item: - Opus at high and xhigh ran once | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-87 | L117-117 | item: - The tier hook checks, on trial and | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-88 | L118-118 | item: - Measuring effort is an open task that | adapted | "Bilal" read as the user; effort applied under A9 | §11 |
| H1-89 | L120-120 | heading: ## Mistakes that cost tokens here | kept verbatim | mistakes table kept with record ids | §14 |
| H1-90 | L122-122 | item: 1. Builder limits guessed: median builder unit 32.3 | kept verbatim | mistakes table kept with record ids | §14 |
| H1-91 | L123-123 | item: 2. A cost left out of a plan: | kept verbatim | mistakes table kept with record ids | §14 |
| H1-92 | L124-124 | item: 3. Helper limits summed past the cap: 108.5 | kept verbatim | mistakes table kept with record ids | §14 |
| H1-93 | L125-125 | item: 4. A coordinator ran to 404,000 tokens of | kept verbatim | mistakes table kept with record ids | §14 |
| H1-94 | L126-126 | item: 5. A session worked on to 337.6 K | kept verbatim | mistakes table kept with record ids | §14 |
| H1-95 | L127-127 | item: 6. A review started in the same message | kept verbatim | mistakes table kept with record ids | §14 |
| H1-96 | L128-128 | item: 7. 16 reviewers beside other units: 26 starts | kept verbatim | mistakes table kept with record ids | §14 |
| H1-97 | L129-129 | item: 8. Helpers waiting on 300 s shell timeouts: | kept verbatim | mistakes table kept with record ids | §14 |
| H1-98 | L130-130 | item: 9. Briefs that filled helpers' windows to 200-270 | kept verbatim | mistakes table kept with record ids | §14 |
| H1-99 | L131-131 | item: 10. Reading and writing-up on the dearest model, | kept verbatim | mistakes table kept with record ids | §14 |

### KR: harness-kit\RULES.md (27 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H2-1 | L1-1 | heading: # Harness kit: rules for this session | adapted | `<clone>`/`<bin>` paths not in this project | §0 |
| H2-2 | L3-5 | para: Figures: one repository, one Windows machine, Nov. 2026; | adapted | `<clone>`/`<bin>` paths not in this project | §0 |
| H2-3 | L7-7 | heading: ## What the hooks refuse, and how to pass | adapted | `<clone>`/`<bin>` paths not in this project | §0 |
| H2-4 | L9-9 | item: K1. Start a helper with its kind and | adapted | K1 models applied under binding decision 6 (A1-A6); lean types: only lean-read (C14) | §3 |
| H2-5 | L10-10 | item: K2. Every helper prompt, or the brief it | adapted | K2 kept as a written rule; fanout-gate not installed (C6) | §5 |
| H2-6 | L11-11 | item: K3. Agree a job cap with the person | adapted | K3 `.harness\` re-pointed; kit-count-gate command only where installed | §5 |
| H2-7 | L12-12 | item: K4. Read the plan's usage in a message | kept verbatim | K4 kept | §5 |
| H2-8 | L13-13 | item: K5. State `Deliverable: <path>` in the brief or | kept verbatim | K5 kept | §8 |
| H2-9 | L14-14 | item: K6. At most 20 helpers at once, helpers | adapted | K6 WIDTHS path re-pointed | §4 |
| H2-10 | L15-15 | item: K7. A coordinating session names itself in its | adapted | K7 paths re-pointed; "commit" subject to C2; orchestrator case C10 | §7 |
| H2-11 | L17-17 | heading: ## Parallel work: the commands | adapted | K8 kit-unit not in this project (on trial in HE); the rule on writers kept | §9 |
| H2-12 | L19-19 | item: K8. Several writers: `<bin>/kit-unit start <name>` gives each | adapted | K8 kit-unit not in this project (on trial in HE); the rule on writers kept | §9 |
| H2-13 | L20-20 | item: K9. Tests: `<bin>/kit-check` runs test files side by | adapted | K9 kit-check/kit-queue not in this project; timeout and no-poll rules kept | §4, §10 |
| H2-14 | L21-21 | item: K10. After helpers end, `<bin>/kit-tokens` shows what each | adapted | K10 kit-tokens not in this project; counting rule kept | §5 |
| H2-15 | L23-23 | heading: ## What no hook sees | adapted | K11-K12 kept | §3, §4 |
| H2-16 | L25-25 | item: K11. Start together all work that can run | adapted | K11-K12 kept | §3, §4 |
| H2-17 | L26-26 | item: K12. A one-command job stays in your session: | adapted | K11-K12 kept | §3, §4 |
| H2-18 | L27-27 | item: K13. The coordinating session only coordinates; reading, building | kept verbatim | K13 kept | §2 |
| H2-19 | L28-28 | item: K14. A brief: the goal, the files to | adapted | K14 kept, skills field added from binding decision 5 | §6 |
| H2-20 | L29-29 | item: K15. Take E from measured costs; price every | adapted | K15-K18 kept at their sections | §5, §6, §7, §8, §10, §12 |
| H2-21 | L30-30 | item: K16. Run a test or review only if | adapted | K15-K18 kept at their sections | §5, §6, §7, §8, §10, §12 |
| H2-22 | L31-31 | item: K17. A successor session starts only on a | adapted | K15-K18 kept at their sections | §5, §6, §7, §8, §10, §12 |
| H2-23 | L32-32 | item: K18. Copy times and usage readings, never estimate. | adapted | K15-K18 kept at their sections | §5, §6, §7, §8, §10, §12 |
| H2-24 | L33-33 | item: K19. Quality first, then time, memory and tokens, | adapted | K19-K22 kept | §10, §12, §13 |
| H2-25 | L34-34 | item: K20. Use a proven algorithm whole before making | adapted | K19-K22 kept | §10, §12, §13 |
| H2-26 | L35-35 | item: K21. A skill or file every session loads | adapted | K19-K22 kept | §10, §12, §13 |
| H2-27 | L36-36 | item: K22. End every process you started before reporting, | adapted | K19-K22 kept | §10, §12, §13 |

### BJ: harness-kit\basis.json (18 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H3-1 | L2-7 | record: hc1-0104 A fresh helper's fixed load: a haiku helper | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-2 | L8-13 | record: hc1-0110 Tokens per helper in this repository (all four | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-3 | L14-19 | record: r57-0115 Five Sonnet readers started together used 767,000 tokens | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-4 | L20-25 | record: r57-0139 In round 3 an Opus orchestrator session stood | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-5 | L26-31 | record: r57-0170 All tokens in the build's window (2026-11-19 16:19 | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-6 | L32-37 | record: r57-0171 The build ran under three root sessions in | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-7 | L38-43 | record: r57-0173 What the build measured against ORCHESTRATION.md's inputs, from | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-8 | L44-49 | record: r57-0184 Top session 6's round (widening the research run, | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-9 | L50-55 | record: r57-0210 Rules of the orchestration design with no record | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-10 | L56-61 | record: r57-0604 A coordinating session ran on to 404,000 and | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-11 | L62-67 | record: r57-0614 Top session 4 gave each helper of the | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-12 | L68-73 | record: r58-0102 Three lean Sonnet readers on 2026-11-25, each classing | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-13 | L74-79 | record: r58-0104 Moves 5 and 6 of the repository tidy-up, | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-14 | L80-85 | record: t7-0111 Cache lapses rewrote 151.5 M of 927.4 M | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-15 | L86-91 | record: t7-0602 replay-L6's plan gave building its cases no cost: | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-16 | L92-97 | record: t7-0608 Top session 7 worked on to 337.6 K | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-17 | L98-103 | record: t8-0107 Window ceiling hook `.claude/hooks/window-ceiling.mjs` (PreToolUse, every  | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |
| H3-18 | L104-109 | record: t9-0102 In the replay transcripts 296 helper cache lapses | kept verbatim | record kept as citation by id; claim stays in basis.json | §5, §14 (cited by id) |

### RT: research-tree\ORCHESTRATION.md (176 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H4-1 | L1-1 | heading: # ORCHESTRATION: the build's tree, planned before it starts (task r57-0517) | omitted | header and marks of the HE build plan; status key taken from HK instead | — |
| H4-2 | L3-6 | para: Written 2026-11-19 by a helper of the r57-0517 | omitted | header and marks of the HE build plan; status key taken from HK instead | — |
| H4-3 | L8-11 | para: Marks: **[m]** measured (path or who); **[r]** read | omitted | header and marks of the HE build plan; status key taken from HK instead | — |
| H4-4 | L13-13 | heading: ## 0. The answer | omitted | section heading | — |
| H4-5 | L15-20 | item: 1. **Tree.** One root session, started by the | adapted | no middle level; root talks to the user (§13 row 1 wins) | §4 |
| H4-6 | L21-23 | item: 2. **Tokens.** The build through the model check: | omitted | one week's meter calibration and points for the HE build; HK §3 cap rule kept instead | — |
| H4-7 | L24-26 | item: 3. **Window.** Q37 for this week: the owner's | omitted | one week's meter calibration and points for the HE build; HK §3 cap rule kept instead | — |
| H4-8 | L27-29 | item: 4. **Hand-over.** The root at **W* about 129 | superseded by harness-engineering (internal HE, scout C9) | 129 K superseded by HK §5 measured 247-273 K | §7 |
| H4-9 | L30-32 | item: 5. **Limits.** Expected = median of same-kind work; | adapted | limit = Q3 + 1.5 IQR kept | §5 |
| H4-10 | L33-36 | item: 6. **Widths.** The lane has **4 slots** since | omitted | lane widths of the HE build; queue rule kept from HK §2 | §4 |
| H4-11 | L37-39 | item: 7. **Testing.** r57-0417's **5 full suites** stay: about | adapted | full suite at dependency points and end | §8 |
| H4-12 | L40-43 | item: 8. **Before the first unit** (section 9): done | omitted | preconditions of the HE build | — |
| H4-13 | L45-45 | heading: ## 1. Inputs and marks | omitted | measurements of the HE build (inputs table) | — |
| H4-14 | L47-47 | row: Input | omitted | measurements of the HE build (inputs table) | — |
| H4-15 | L49-49 | row: Full suite, 8 files side by side | omitted | measurements of the HE build (inputs table) | — |
| H4-16 | L50-50 | row: Suite one file at a time | omitted | measurements of the HE build (inputs table) | — |
| H4-17 | L51-51 | row: Processor, memory | omitted | measurements of the HE build (inputs table) | — |
| H4-18 | L52-52 | row: Lane | omitted | measurements of the HE build (inputs table) | — |
| H4-19 | L53-53 | row: App limits | omitted | measurements of the HE build (inputs table) | — |
| H4-20 | L54-54 | row: Worktrees | adapted | isolation-worktree fact kept | §4 |
| H4-21 | L55-55 | row: Fresh helper | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-22 | L56-56 | row: Main session at call 1 | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-23 | L57-57 | row: Orientation of a handed-over session (R) | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-24 | L58-58 | row: Growth per call (g) | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-25 | L59-59 | row: Autocompaction | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-26 | L60-60 | row: Points per token | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-27 | L61-61 | row: Meter now | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-28 | L62-62 | row: What a helper can read | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-29 | L63-63 | row: Collisions | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-30 | L64-64 | row: Unit sizes | omitted | measurements of the HE build; fresh-helper load kept via HK §1 | — |
| H4-31 | L65-65 | row: Nested helpers | adapted | nested helpers fact kept (superseded by §13 row 1 on background mode) | §4 |
| H4-32 | L66-66 | row: Compaction of same-kind units | omitted | measurements of the HE build | — |
| H4-33 | L67-67 | row: Builders like for like | omitted | measurements of the HE build | — |
| H4-34 | L68-68 | row: Refuters' minutes | omitted | measurements of the HE build | — |
| H4-35 | L69-69 | row: Builders' test runs | omitted | measurements of the HE build | — |
| H4-36 | L71-76 | para: **How the same-kind past work was found [m].** | omitted | measurements of the HE build | — |
| H4-37 | L78-78 | heading: ## 2. The tree | omitted | the HE build tree | — |
| H4-38 | L80-103 | code: code block: L0 ROOT session · Fable · orchestrate-deep · | omitted | the HE build tree | — |
| H4-39 | L105-105 | para: Why each level (every number [c] from section | adapted | no middle level unless it pays; §13 row 1 decided none | §4 |
| H4-40 | L107-114 | item: - **One root session, Fable.** If the probe | adapted | no middle level unless it pays; §13 row 1 decided none | §4 |
| H4-41 | L115-131 | item: - **An inner level (L1) only where it | adapted | no middle level unless it pays; §13 row 1 decided none | §4 |
| H4-42 | L132-134 | item: - **An L1 per batch, not per slice.** | adapted | parent never ends with children running | §7 |
| H4-43 | L135-140 | item: - **A Workflow script as L1 was weighed | adapted | Workflow script as a middle level not taken (B9) | §4 |
| H4-44 | L141-143 | item: - **Leaves.** Every unit that edits `lib`, `guard-hook`, | adapted | build-invariant on Opus: open decision A3 | §3, §16 A3 |
| H4-45 | L145-145 | heading: ## 3. One row per node | omitted | leaf reads its own transcript every 10 calls: depends on HE tooling not installed; counting rule kept from HK §3 | — |
| H4-46 | L147-150 | para: Expected = median (Q1-Q3) of the named transcripts, | omitted | leaf reads its own transcript every 10 calls: depends on HE tooling not installed; counting rule kept from HK §3 | — |
| H4-47 | L152-152 | row: Node | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-48 | L154-154 | row: ROOT | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-49 | L155-155 | row: L1 B1-1, only if the probe passes | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-50 | L156-156 | row: Builder x17 (P0, S0.4, S0.5, S0.6, 13 fixes) | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-51 | L157-157 | row: R x16 runs (17 refuter-equivalents) | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-52 | L158-158 | row: S2.1 tests | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-53 | L159-159 | row: S2.2 | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-54 | L160-160 | row: S0.3, S2.4 | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-55 | L161-161 | row: S0.1d | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-56 | L162-162 | row: S0.1b, S0.1c, S2.3 | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-57 | L163-163 | row: S0.1a | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-58 | L164-164 | row: PROBE (S0.2 is folded into S0.3) | omitted | per-node figures of the HE build; the limit method is kept | §5 |
| H4-59 | L166-172 | para: **At a limit (r57-0038), or at about 330 | adapted | at a limit the parent decides | §5 |
| H4-60 | L174-183 | para: **Reserves (pooled).** The field is critical-chain project management | adapted | pooled reserves | §5 |
| H4-61 | L185-185 | heading: ## 4. The build's tokens and the two weekly windows | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-62 | L187-187 | row: Part | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-63 | L189-189 | row: P0 (hook and lane fixes, R) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-64 | L190-190 | row: Slice 0 (4 reads, S0.3, S0.4, S0.5, S0.6, 4 R, the probe 0.5) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-65 | L191-191 | row: Slice 1 (13 builders, 9 R and one combined, B1-1's 30 root calls 3.9) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-66 | L192-192 | row: Slice 2 (S2.1 and R, S2.2, S2.3, S2.4) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-67 | L193-193 | row: Root (about 4.5 sessions and timer wakes) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-68 | L194-194 | row: Lane retries after exit 75 [e] | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-69 | L195-195 | row: **Through the model check** | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-70 | L197-203 | para: Redo [e]: 30 % of the 17 builds | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-71 | L205-206 | para: **Q37, measured for this week only** (from the | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-72 | L208-208 | row: Use | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-73 | L210-210 | row: All use (the meter: 62 points by 12:15) | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-74 | L211-211 | row: Rounds the owner ordered: helpers in every folder, child sessions in this one (t | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-75 | L212-212 | row: His top sessions: Fable mains in the product and other folders, the Opus top ses | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-76 | L214-216 | para: The protected later demand is the top-session rate, | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-77 | L218-225 | para: **Why E's 21-day figure cannot be read at | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-78 | L227-238 | para: **Spread over the windows [c].** At the build's | omitted | tokens and weekly windows of one week of the HE build; points-based pacing not used here | — |
| H4-79 | L240-240 | heading: ## 5. Hand-over points | adapted | W* formula kept | §7 |
| H4-80 | L242-246 | para: **The computation (lot sizing: Harris 1913, Wilson's economic | adapted | W* formula kept | §7 |
| H4-81 | L248-248 | row: Role | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-82 | L250-250 | row: ROOT (Fable session) | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-83 | L251-251 | row: L1 (Opus helper) | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-84 | L252-252 | row: Builder (Opus helper) | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-85 | L253-253 | row: Refuter (Opus helper) | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-86 | L254-254 | row: Readers, runners, extractors | omitted | per-role figures of the HE build; superseded for coordinators by HK §5 | — |
| H4-87 | L256-266 | para: **Against the record.** r57-0404's 133 K (coordinator) lies | adapted | 330 K checkpoint kept | §7 |
| H4-88 | L268-272 | para: **Which assumptions fail.** The meter's weights are unknown | omitted | assumptions behind the build's figures | — |
| H4-89 | L274-274 | heading: ## 6. Widths per level (version 2, r57-0414: run at the smallest) | adapted | smallest-width rule | §4 |
| H4-90 | L276-276 | row: Width | omitted | width table of the HE build | — |
| H4-91 | L278-278 | row: Memory: (free 14.1 GB - 4 GB floor) / 0.5 GB per suite run; helpers have no proc | omitted | width table of the HE build | — |
| H4-92 | L279-279 | row: Processor: two suites at once peak 97.6 % [m] | omitted | width table of the HE build | — |
| H4-93 | L280-280 | row: The lane: 2 slots, for test commands only [r] | omitted | width table of the HE build | — |
| H4-94 | L281-281 | row: Ready work [r: BUILD-PLAN order] | omitted | width table of the HE build | — |
| H4-95 | L282-282 | row: Collisions [m: r57-0128] | omitted | width table of the HE build | — |
| H4-96 | L283-283 | row: The check, N* = c (S + Z)/S [c], Z = builder time outside it, 22.9 min (17.6-41. | omitted | width table of the HE build | — |
| H4-97 | L284-284 | row: The lane for the builders' and refuters' own test runs [c]: a width w fits if w | omitted | width table of the HE build | — |
| H4-98 | L285-285 | row: Token windows | omitted | width table of the HE build | — |
| H4-99 | L286-286 | row: Parent's window | omitted | width table of the HE build | — |
| H4-100 | L287-287 | row: 20 running helpers a session [r] | omitted | width table of the HE build | — |
| H4-101 | L288-288 | row: **Width** | omitted | width table of the HE build | — |
| H4-102 | L290-296 | para: If a full suite ran at every landing, | omitted | width table of the HE build | — |
| H4-103 | L298-298 | heading: ## 7. Testing policy (r57-0417 folded in, recomputed at S = 264 s) | omitted | lane commands of the HE build | — |
| H4-104 | L300-305 | item: - A builder runs only its unit's test | omitted | lane commands of the HE build | — |
| H4-105 | L306-307 | item: - A landing (`land.mjs`) merges into the build | adapted | landing undoes a failing merge | §9 |
| H4-106 | L308-312 | item: - The full suite (8 files side by | adapted | full suite only at dependency points and end | §8 |
| H4-107 | L313-314 | item: - Reviews: one blind Opus refuter per unit, | adapted | one blind refuter per unit (consistent with HK §6) | §8 |
| H4-108 | L315-319 | item: - **Recomputed.** 5 x 264 s = 22.0 | omitted | cost computation of the HE build | — |
| H4-109 | L320-322 | item: - A suite at each dependency point (W2 | omitted | cost computation of the HE build | — |
| H4-110 | L324-324 | heading: ## 8. Countermeasures for the failure modes of `check/F-failure-modes.md` | omitted | research-content rows of the failure-mode table: cannot occur here | — |
| H4-111 | L326-327 | para: The table has 116 rows (its summary says | omitted | research-content rows of the failure-mode table: cannot occur here | — |
| H4-112 | L329-329 | row: Group: ids | omitted | research-content rows of the failure-mode table: cannot occur here | — |
| H4-113 | L331-331 | row: Research content, cannot occur (no web, cards, seeds, mappers or expert votes): | omitted | research-content rows of the failure-mode table: cannot occur here | — |
| H4-114 | L332-332 | row: Research content, code analogue: P1, P2, P3/P20, P13, P15, F1, C, N10 (v2), N11, | adapted | blind refuter, tests decide, pass criteria fixed beforehand | §8 |
| H4-115 | L333-333 | row: Two writers, torn or half-done files: P6, P10, N5 (v2)/C9/O5, N13, FF1/D4a/M6, H | adapted | own copy per writer, one lander | §9 |
| H4-116 | L334-334 | row: Duplicate starts, stale coordinators, claims, identity: FF2/D4b/RC, FF4/D3, N1, | adapted | a unit started once; agent id in state | §4 |
| H4-117 | L335-335 | row: Wakes, watchers, alarms, silent stalls: P9, P19, N2 (v2)/M5, N3 (v2)/FF5/M2/D6, | adapted | notifications, stuck child at 3x Q3, reading a silent child's transcript tail at wakes, keep-awake before each wave, no polling; the probe-based L1 parts and RT-specific alarms omitted | §10 |
| H4-118 | L336-336 | row: Fan-out, slots, cost, windows: P8, P12, P14, FF3/D4c/M4, G1, G4 (v2), G5, G6 (v2 | adapted | widths and caps | §4, §5 |
| H4-119 | L337-337 | row: Context windows, hand-over: P4, P11/G8, Coordinator window | adapted | state file fields, checkpoint | §7 |
| H4-120 | L338-338 | row: Hooks and enforcement reach: G10, F-P2, F-P3, F-P6/O5, F-P9, F-P10c, F-P11, F-P1 | omitted | the HE build's hooks (record guard etc.): C7 | — |
| H4-121 | L339-339 | row: Process starts, lane, long paths, resumes: 01:42 reset/02:34 stall, Process burs | omitted | lane, long paths, model checker of the HE build | — |
| H4-122 | L340-340 | row: The model checker: Model scope, Model fidelity | omitted | lane, long paths, model checker of the HE build | — |
| H4-123 | L341-341 | row: The tree's ledger, stop and close defects: FX-REDO, U2 high, U4 high, FF extra a | adapted | a parent never ends while children run | §7 |
| H4-124 | L342-342 | row: Self-attested records: N16, W-H5 | adapted | tokens from transcripts, once per message id | §5 |
| H4-125 | L344-344 | heading: ## 9. Preconditions before the first unit | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-126 | L346-346 | row: # | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-127 | L348-348 | row: 1 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-128 | L349-349 | row: 2 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-129 | L350-350 | row: 3 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-130 | L351-351 | row: 4 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-131 | L352-352 | row: 5 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-132 | L353-353 | row: 6 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-133 | L354-354 | row: 7 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-134 | L355-355 | row: 8 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-135 | L356-356 | row: 9 | omitted | preconditions of the HE build (P0, commits, lane) | — |
| H4-136 | L358-358 | heading: ## 10. What changed in BUILD-PLAN.md | omitted | changes to the HE BUILD-PLAN | — |
| H4-137 | L360-361 | item: - Section 0 and the inputs: the width, | omitted | changes to the HE BUILD-PLAN | — |
| H4-138 | L362-366 | item: - Section 2: S0.6, W2, W5, W6, W4 | omitted | changes to the HE BUILD-PLAN | — |
| H4-139 | L367-368 | item: - Section 3: a landing runs the unit's | omitted | changes to the HE BUILD-PLAN | — |
| H4-140 | L369-369 | item: - Sections 4-6: widths, tokens and who runs | omitted | changes to the HE BUILD-PLAN | — |
| H4-141 | L370-371 | item: - Section 7: the owner is asked to | omitted | changes to the HE BUILD-PLAN | — |
| H4-142 | L372-374 | item: - After the review (section 12): the root | omitted | changes to the HE BUILD-PLAN | — |
| H4-143 | L376-376 | heading: ## 11. Not known | omitted | open questions of the HE build | — |
| H4-144 | L378-378 | item: - Per-model weights of the meter, and why | omitted | open questions of the HE build | — |
| H4-145 | L379-380 | item: - Whether a helper's children survive the helper's | omitted | open questions of the HE build | — |
| H4-146 | L381-382 | item: - How often a leaf reaches 330 K | omitted | open questions of the HE build | — |
| H4-147 | L383-383 | item: - The redo share (10-60 %), how often | omitted | open questions of the HE build | — |
| H4-148 | L384-384 | item: - Whether unit size orders tokens (S, M, | omitted | open questions of the HE build | — |
| H4-149 | L385-387 | item: - Whether the build's builders spend 30-40 % | omitted | open questions of the HE build | — |
| H4-150 | L388-388 | item: - Per-file times of `lib`, `status`, `watch`, `stop` | omitted | open questions of the HE build | — |
| H4-151 | L389-390 | item: - R for a helper (no orientation count | omitted | open questions of the HE build | — |
| H4-152 | L391-391 | item: - Whether the tier hook sees a Workflow's | omitted | open questions of the HE build | — |
| H4-153 | L392-392 | item: - Q37 beyond this week: the owner's top-session | omitted | open questions of the HE build | — |
| H4-154 | L394-394 | heading: ## 12. Review (r57-0004) | omitted | review history of the HE plan; one-review rule kept from HK §6 | — |
| H4-155 | L396-399 | para: One blind Opus refuter read this file and | omitted | review history of the HE plan; one-review rule kept from HK §6 | — |
| H4-156 | L401-401 | row: # | omitted | review history of the HE plan; one-review rule kept from HK §6 | — |
| H4-157 | L403-403 | row: 1 | adapted | findings 1-2 folded (no middle level; 330 K checkpoint) | §4, §7 |
| H4-158 | L404-404 | row: 2 | adapted | findings 1-2 folded (no middle level; 330 K checkpoint) | §4, §7 |
| H4-159 | L405-405 | row: 3 | omitted | findings 3-6: figures and paths of the HE build | — |
| H4-160 | L406-406 | row: 4 | omitted | findings 3-6: figures and paths of the HE build | — |
| H4-161 | L407-407 | row: 5 | omitted | findings 3-6: figures and paths of the HE build | — |
| H4-162 | L408-408 | row: 6 | omitted | findings 3-6: figures and paths of the HE build | — |
| H4-163 | L410-410 | heading: ## 13. After the owner's go (2026-11-19, evening) | adapted | §13 wins over earlier sections | §0 |
| H4-164 | L412-414 | para: The owner's go (r57-0039) asked for three things: | adapted | §13 wins over earlier sections | §0 |
| H4-165 | L416-416 | row: # | adapted | §13 wins over earlier sections | §0 |
| H4-166 | L418-418 | row: 1 | adapted | no middle orchestrator; fork mode is open decision C13 | §4, §16 C13 |
| H4-167 | L419-419 | row: 2 | adapted | root on Opus kind orchestrate | §3 |
| H4-168 | L420-420 | row: 3 | adapted | queue of at most 4 slots | §4 |
| H4-169 | L421-421 | row: 4 | omitted | B1-1 width of the HE build | — |
| H4-170 | L422-422 | row: 5 | adapted | split long tests, run side by side | §8 |
| H4-171 | L423-423 | row: 6 | kept verbatim | flaky-test rule | §8 |
| H4-172 | L424-424 | row: 7 | adapted | background until-loop; helper never ends while its background command runs | §7, §10 |
| H4-173 | L425-425 | row: 8 | omitted | HE plan-gate hook not imported | — |
| H4-174 | L426-426 | row: 9 | omitted | P0 and its review: HE record guard (C7) | — |
| H4-175 | L427-427 | row: 10 | omitted | P0 and its review: HE record guard (C7) | — |
| H4-176 | L428-428 | row: 11 | omitted | token figures of the HE steps | — |

### LA-a: .claude\agents\lean-analyse.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5a-1 | L1-6 | frontmatter: name: lean-analyse, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5a-2 | L8-8 | para: You analyse and design in depth from the | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-b: .claude\agents\lean-build.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5b-1 | L1-6 | frontmatter: name: lean-build, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5b-2 | L8-8 | para: You implement ordinary code as the brief says; | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-c: .claude\agents\lean-collect.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5c-1 | L1-6 | frontmatter: name: lean-collect, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5c-2 | L8-8 | para: You collect published sources and quote them as | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-d: .claude\agents\lean-extract.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5d-1 | L1-6 | frontmatter: name: lean-extract, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5d-2 | L8-8 | para: You extract from one file into the fixed | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-e: .claude\agents\lean-locate.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5e-1 | L1-6 | frontmatter: name: lean-locate, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5e-2 | L8-8 | para: You locate things: paths and line numbers, no | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-f: .claude\agents\lean-read.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5f-1 | L1-6 | frontmatter: name: lean-read, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5f-2 | L8-8 | para: You read files and reason lightly across them: | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-g: .claude\agents\lean-refute.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5g-1 | L1-6 | frontmatter: name: lean-refute, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5g-2 | L8-8 | para: You try to refute the claim or design | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### LA-h: .claude\agents\lean-run.md (2 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| H5h-1 | L1-6 | frontmatter: name: lean-run, description, tools, model | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |
| H5h-2 | L8-8 | para: You run the commands or checks the brief | adapted | model pin overridden by the call (HK §1); helpers of Opus sessions on Sonnet (A4, A5); only lean-read installed (C14); body duties kept | §3 |

### ED: ems-workshop-1 ORCHESTRATION-DESIGN-2026-10.md (295 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| E1 | L1-1 | heading H1: # Orchestration design — the ship-to-client program (v2, 2026-10-31) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E2 | L3-7 | item preamble: What this is. The role assignment and multi-agent orchestration | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E3 | L9-14 | item preamble: Status: v3 — v2 (three Opus critics + one external review) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E4 | L16-19 | item preamble: Who decides what. The main session (Fable) is orchestrator | adapted | "subagents never decide" and "narrow, never remove" kept; the Fable judge is superseded (B1, A8) | §2 |
| E5 | L23-23 | heading §1: ## 1. Ground truth the design is built on (verified 2026-10-31) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E6 | L27-27 | row §1: Both documented Railway URLs return Railway's edge fallback | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E7 | L28-28 | row §1: The phones have been losing field data since the backend died | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E8 | L29-29 | row §1: The API hostname is baked into the APK at build time | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E9 | L30-30 | row §1: Last commit on main is a31924a (2026-08-03); 10 commits since | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E10 | L31-31 | row §1: Supabase Free projects pause after 7 idle days. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E11 | L32-32 | row §1: This machine: Node 24 (CI pins 22), Docker CLI present | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E12 | L33-33 | row §1: The pinned Expo packages ship their Android sources | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E13 | L34-34 | row §1: The migration seed is an inactive (0,0) placeholder fence | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E14 | L35-35 | row §1: ADR-0001 A1.2: attendance_event had 9 rows lifetime | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E15 | L36-36 | row §1: Fleet is Xiaomi/Oppo/Vivo-class Android (onboarding/battery.ts) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E16 | L40-40 | heading §2: ## 2. The questions the program must answer | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E17 | L44-44 | row §2: Q1 Why do geofencing, on-duty pings, travel breadcrumbs | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E18 | L45-45 | row §2: Q2 What is the production state and the recovery path | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E19 | L46-46 | row §2: Q3 Which register items are fixed on main, partial, or open? | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E20 | L47-47 | row §2: Q4 What are the real security holes for shipping | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E21 | L48-48 | row §2: Q5 Latency: region move, straight to a self-host | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E22 | L49-49 | row §2: Q6 How does the manager-approved "pakka khata" reach Odoo | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E23 | L50-50 | row §2: Q7 What does the self-hosted stack look like and how | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E24 | L51-51 | row §2: Q8 What can be verified where (local gates, Docker | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E25 | L53-53 | heading §2.1: ### 2.1 Hypotheses for Q1 (v2 — consolidated; status set by the orchestrator | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E26 | L55-57 | item §2.1: Status key: SETTLED = answered from code/native sources | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E27 | L61-61 | row §2.1: H1 OEM background kill (MIUI/HyperOS, ColorOS, FuntouchOS) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E28 | L62-62 | row §2.1: H2 The headless geofence handler overruns its budget | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E29 | L63-63 | row §2.1: H3 Radius vs accuracy: the fence is 80 m | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E30 | L64-64 | row §2.1: H4 The fence row is wrong or gone: the seed | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E31 | L65-65 | row §2.1: H5 Session expiry: 30-day JWT, no refresh (config.py) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E32 | L66-66 | row §2.1: H6 Backend unreachable (DNS/timeout/5xx) for some period | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E33 | L67-67 | row §2.1: H7 Backend answers the edge 404 → classified definitive | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E34 | L68-68 | row §2.1: H8 Notification suppression at OEM level (the app | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E35 | L69-69 | row §2.1: H9 Background permission decay: only onboarding ever requests | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E36 | L70-70 | row §2.1: H10 The foreground-service family: (a) Expo refuses to start | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E37 | L71-71 | row §2.1: H11 Expo SDK 52 / expo-location 18 / expo-task-manager 12 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E38 | L72-72 | row §2.1: H12 Trust windows (24 h punch backdate, 48 h ping ceiling) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E39 | L73-73 | row §2.1: H13 The drains have no ordering primitive (completion before media) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E40 | L74-74 | row §2.1: H14 The field APK does not match main (older build | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E41 | L75-75 | row §2.1: H15 The baked API URL is dead (preview profile) or a placeholder | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E42 | L76-76 | row §2.1: H16 Location services / Google Location Accuracy toggled off | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E43 | L77-77 | row §2.1: H17 OEM "restrict background data" / Data Saver makes | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E44 | L78-78 | row §2.1: H18 Nothing detects a silent kill: no telemetry says | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E45 | L80-82 | item §2.1: O-01 must rank H1, H2, H3, H9, H10, H11, H16, H17 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E46 | L86-86 | heading §3: ## 3. Tier guide for this repository | adapted | raise effort before tier; one-command jobs inline (consistent with HK) | §3, §11 |
| E47 | L88-91 | item §3: Routing rule: raise effort on the current tier before moving up | adapted | raise effort before tier; one-command jobs inline (consistent with HK); "claims are batched per verifier" not kept: the verifier stages it serves are superseded (B2) | §3, §11 |
| E48 | L95-95 | row §3: Haiku (low for literal dumps, medium when names vary) | adapted | Haiku fixed-schema rule kept | §3 |
| E49 | L96-96 | row §3: Sonnet (medium; high for cross-referencing) | adapted | "Sonnet never for invariant-sensitive code": open decision A3 | §3, §16 A3 |
| E50 | L97-97 | row §3: Opus (high; xhigh for the geofence analyst and P0 skeptics) | adapted | Opus uses kept as kinds analyse/refute | §3 |
| E51 | L98-98 | row §3: Fable (main session) | superseded by harness-engineering (B1, A8; OS C1) | Fable main session and judge superseded; Opus orchestrates | §3 |
| E52 | L99-99 | row §3: fixflow-explorer (project agent, .claude/agents/fixflow-explorer.md | omitted | EMS project agent fixflow-explorer | — |
| E53 | L103-103 | heading §4: ## 4. The orchestration | omitted | EMS stage diagram (W0-G2) | — |
| E54 | L105-112 | item §4: Stage diagram code block: W0 / W1 / G1 / W2 / G2 / S3 (one line each 106-111) | omitted | EMS stage diagram (W0-G2) | — |
| E55 | L106-106 | item §4: diagram W0 owner pre-flight (no agents, ~30 min) → Fable inline | omitted | EMS stage diagram (W0-G2) | — |
| E56 | L107-107 | item §4: diagram W1 fixflow-discover Haiku extractors + Sonnet mappers/researchers | omitted | EMS stage diagram (W0-G2) | — |
| E57 | L108-108 | item §4: diagram G1 Fable: branch on the recovery case | omitted | EMS stage diagram (W0-G2) | — |
| E58 | L109-109 | item §4: diagram W2 fixflow-deep-dive Opus analysts → Sonnet citation check | omitted | EMS stage diagram (W0-G2) | — |
| E59 | L110-110 | item §4: diagram G2 Fable: verified register + three decisions | omitted | EMS stage diagram (W0-G2) | — |
| E60 | L111-111 | item §4: diagram S3 not designed yet (phase plan + Opus critics | omitted | EMS stage diagram (W0-G2) | — |
| E61 | L114-117 | item §4: Discovery is judgement-free: Stage-1 agents return constants | adapted | discovery is judgement-free | §6 |
| E62 | L119-119 | heading §4.0: ### 4.0 W0 — owner pre-flight (before any agent spends a token) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E63 | L121-125 | item §4.0 item 1: Fleet data-preservation procedure (today). Technicians: do not open | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E64 | L126-134 | item §4.0 item 2: Old hostname control. In the Railway dashboard: does the project/service | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E65 | L135-141 | item §4.0 item 3: APK update compatibility. From EAS: the keystore fingerprint | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E66 | L142-144 | item §4.0 item 4: Supabase: project status, the pause date, and the restore | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E67 | L145-147 | item §4.0 item 5: Cloudflare R2: list backups/db/ in the job-media bucket | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E68 | L148-149 | item §4.0 item 6: Railway: project and billing state (deleted / lapsed | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E69 | L150-151 | item §4.0 item 7: Sentry (backend project, ingesting since 2026-08-03): last event date | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E70 | L152-152 | item §4.0 item 8: EAS: build list — commit hash, profile and date | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E71 | L153-154 | item §4.0 item 9: The workshop's actual coordinates and whether the manager | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E72 | L155-155 | item §4.0 item 10: Docker Desktop started on this machine (§8). | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E73 | L157-158 | item §4.0: Outputs 4–8 decide the G1 branch: (a) Supabase restorable | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E74 | L160-160 | heading §4.1: ### 4.1 Fable inline pre-flight (no agents) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E75 | L163-163 | item §4.1 cmd 1: docker info --format '{{.ServerVersion}}' # must print; else stop | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E76 | L164-164 | item §4.1 cmd 2: docker pull python:3.12-slim && docker pull postgres:16-alpine | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E77 | L165-165 | item §4.1 cmd 3: node -v # 24 here; CI is 22 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E78 | L166-166 | item §4.1 cmd 4: git log --stat --format='%h %s' 906b990..HEAD → args.gitLog | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E79 | L167-167 | item §4.1 cmd 5: git diff --name-only 906b990..HEAD → args.changedFiles | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E80 | L168-168 | item §4.1 cmd 6: grep -h "^revision\ | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E81 | L169-169 | item §4.1 cmd 7: grep -n "INSERT INTO\ | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E82 | L170-170 | item §4.1 cmd 8: test -d "$USERPROFILE/.fixflow-cache/expo-src/expo-location-18.0.10" | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E83 | L171-171 | item §4.1 cmd 9: ( cd technician-app && SENTRY_CLI_SKIP_DOWNLOAD=1 npm ci | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E84 | L174-174 | heading §4.2: ### 4.2 W1 — fixflow-discover | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E85 | L178-178 | row §4.2: H-01 extract-endpoints haiku / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E86 | L179-179 | row §4.2: H-02 extract-config haiku / low | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E87 | L180-180 | row §4.2: H-03 extract-mobile-constants haiku / low | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E88 | L181-181 | row §4.2: S-01a map-mobile-background-js sonnet / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E89 | L182-182 | row §4.2: S-01b map-expo-native sonnet / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E90 | L183-183 | row §4.2: S-03 map-backend-location-truth sonnet / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E91 | L184-184 | row §4.2: S-04 map-money-and-outbox sonnet / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E92 | L185-185 | row §4.2: S-05 map-web-and-ops sonnet / medium | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E93 | L186-186 | row §4.2: S-06 reconcile-register sonnet / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E94 | L187-187 | row §4.2: S-07a node-gates sonnet / medium (runs commands | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E95 | L188-188 | row §4.2: S-07b backend-gates sonnet / medium (runs commands | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E96 | L189-189 | row §4.2: S-08 dependency-and-secret-scan haiku / low (runs commands) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E97 | L190-190 | row §4.2: S-09 latency-facts sonnet / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E98 | L191-191 | row §4.2: R-01 research-android-oem-background sonnet / medium (web) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E99 | L192-192 | row §4.2: R-02 research-odoo-api sonnet / medium (web) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E100 | L193-193 | row §4.2: R-03 research-selfhost-stack sonnet / medium (web) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E101 | L195-196 | item §4.2: Cut from v1: H-04 (two greps, now inline), H-05 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E102 | L198-198 | heading §4.3: ### 4.3 W1 script contract | superseded by harness-engineering (B9) | Workflow-script fan-out (labels, slices, breaker, resume) not taken | §4 |
| E103 | L200-201 | item §4.3 bullet 1: Deterministic issue order and stable, unique labels (H-01 | superseded by harness-engineering (B9) | Workflow-script fan-out (labels, slices, breaker, resume) not taken | §4 |
| E104 | L202-204 | item §4.3 bullet 2: Long agents (S-07a, S-07b, S-08) are issued first | superseded by harness-engineering (B9) | Workflow-script fan-out (labels, slices, breaker, resume) not taken | §4 |
| E105 | L205-210 | item §4.3 bullet 3: Readers run in slices of five with a circuit breaker | superseded by harness-engineering (B9) | Workflow-script fan-out (labels, slices, breaker, resume) not taken | §4 |
| E106 | L211-212 | item §4.3 bullet 4: Every run() resolves to a value or null | superseded by harness-engineering (B9) | Workflow-script fan-out (labels, slices, breaker, resume) not taken | §4 |
| E107 | L213-216 | item §4.3 bullet 5: Return contract: { results: {id → object}, missing | adapted | absent result never "nothing found"; missing ids re-run or waived | §4 |
| E108 | L217-219 | item §4.3 bullet 6: Output discipline: command agents redirect npm/pytest/docker output | adapted | no silent caps; dropped counts stated; command output to a log, tail and exit code returned; the 40-fact and 200-character mapper limits and the slicing to 12 are Workflow/schema mechanics (B5, B9) | §4 |
| E109 | L221-252 | item §4.3 code: W1 skeleton (JS, not TS) code block | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E110 | L222-228 | item §4.3 code 1: TASKS/args header, LONG/SHORT/known, run helper | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E111 | L229-230 | item §4.3 code 2: Pass 1 — identical call order; phase('Gates') longP | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E112 | L231-240 | item §4.3 code 3: phase('Discover') slices of 5 loop with circuit breaker | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E113 | L241-242 | item §4.3 code 4: const lr = await Promise.all(longP) | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E114 | L243-250 | item §4.3 code 5: Pass 2 — retries at the TAIL with per-attempt label | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E115 | L251-251 | item §4.3 code 6: return { results: out, missing, not_started, halted_at_slice | superseded by harness-engineering (B9) | Workflow script skeleton not taken | §4 |
| E116 | L254-254 | heading §4.4: ### 4.4 G1 — the first Fable gate | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E117 | L256-262 | item §4.4 item 1: Branch on the recovery case from W0: (a) (b) (c) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E118 | L263-264 | item §4.4 item 2: Each hypothesis moved to SETTLED / weakened / killed / untestable | adapted | missing id re-run or waived | §4 |
| E119 | L265-266 | item §4.4 item 3: Demote, never delete: a FIXED from S-06 rewrites | adapted | demote, never delete | §2 |
| E120 | L267-268 | item §4.4 item 4: The W2 briefs, one paragraph each, naming files | adapted | brief contents | §6 |
| E121 | L269-270 | item §4.4 item 5: The owner-decision form that gates O-07 and O-08 | adapted | user decisions gate dependent design work | §12 |
| E122 | L271-272 | item §4.4 item 6: Reading budget: G1 reads results by id from the journal | omitted | reading results by id from a Workflow journal (B9) | — |
| E123 | L274-274 | heading §4.4: Owner-decision form (issued at G1): (bold label) | adapted | decision form adapted; its FixFlow rows omitted | §12 |
| E124 | L278-278 | row §4.4 form: Odoo (O-07) Does the org exist; edition, version, plan | adapted | decision form adapted; its FixFlow rows omitted | §12 |
| E125 | L279-279 | row §4.4 form: Self-host (O-08) Where the box physically sits | adapted | decision form adapted; its FixFlow rows omitted | §12 |
| E126 | L281-285 | item §4.4: If Odoo answer 1 is "no org" or "no API", O-07's scope narrows | adapted | decision form adapted; its FixFlow rows omitted | §12 |
| E127 | L287-287 | heading §4.5: ### 4.5 W2 — fixflow-deep-dive | adapted | analysts report every claim with a failing condition; backlog makes omissions visible | §8 |
| E128 | L289-295 | item §4.5: Analysts receive the relevant maps as args, obey reading rules | adapted | analysts report every claim with a failing condition; backlog makes omissions visible | §8 |
| E129 | L299-299 | row §4.5: O-01 geofence-end-to-end opus / xhigh | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E130 | L300-300 | row §4.5: O-03 offline-sync-correctness opus / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E131 | L301-301 | row §4.5: O-04 backend-location-truth opus / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E132 | L302-302 | row §4.5: O-05 security-external-attacker opus / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E133 | L303-303 | row §4.5: O-06 security-insider-and-operator opus / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E134 | L304-304 | row §4.5: O-07 odoo-pakka-khata-design opus / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E135 | L305-305 | row §4.5: O-08 selfhost-architecture-draft sonnet / high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E136 | L306-306 | row §4.5: O-10 fleet-drain-protocol opus / high (pipelined after O-03) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E137 | L308-311 | item §4.5: Where O-01 would have had a second "app-logic" analyst in v1 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E138 | L313-313 | heading §4.6: ### 4.6 Verification policy | superseded by harness-engineering (B2; OS C2) | a separate citation-check stage is a second review | §8 |
| E139 | L315-320 | item §4.6 item 1: Citation check — Sonnet / high, one per analyst | superseded by harness-engineering (B2; OS C2) | a separate citation-check stage is a second review | §8 |
| E140 | L321-331 | item §4.6 item 2: Fresh-context skeptic — Opus / xhigh, one per surviving P0 | superseded by harness-engineering (B2, B4; OS C2, C4) | skeptic count, cap of 12 and crossing token warnings superseded; verdict rules (CONFIRMED/REFUTED/UNVERIFIABLE) folded into the one review | §8 |
| E141 | L332-334 | item §4.6 item 3: Web re-check — Sonnet / medium, one agent | superseded by harness-engineering (B2; OS C2) | web re-check is a second review | §8 |
| E142 | L335-335 | item §4.6 item 4: No materiality skeptic: severity is re-set by Fable at G2 | adapted | severity set by the judge | §8 |
| E143 | L336-339 | item §4.6 item 5: Three buckets at G2, derived in the script from verdict | adapted | three buckets | §8 |
| E144 | L340-341 | item §4.6 item 6: The W2 script uses the same breaker/retry shape as §4.3 | superseded by harness-engineering (B9) | Workflow pipelining | — |
| E145 | L343-343 | heading §4.7: ### 4.7 G2 — the second Fable gate | adapted | verified register = verified bucket | §8 |
| E146 | L345-346 | item §4.7 item 1: The verified register: every surviving claim with its corrected severity | adapted | verified register = verified bucket | §8 |
| E147 | L347-349 | item §4.7 item 1b: The open-risks list: every UNVERIFIABLE, over-cap or dead-citation | adapted | open-risks list; a top-severity open risk blocks its area | §8 |
| E148 | L350-353 | item §4.7 item 2: Three decisions, each with the evidence that forced it | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E149 | L354-355 | item §4.7 item 3: The conflicts the orchestrator adjudicated and why | adapted | adjudications written with reasons | §8 |
| E150 | L357-357 | item §4.7: Only after G2 does phase design start. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E151 | L361-361 | heading §5: ## 5. Shared contracts every brief uses | omitted | FixFlow CONTEXT block content | — |
| E152 | L363-363 | heading §5.1: ### 5.1 The CONTEXT block (prepended verbatim to every subagent prompt) | omitted | FixFlow CONTEXT block content | — |
| E153 | L366-367 | item §5.1 line: PROJECT CONTEXT header; Repo C:\Users\User\Documents\projects\EMS_workshop | omitted | FixFlow CONTEXT block content | — |
| E154 | L368-370 | item §5.1 line: Program goals: field-reliable geofencing + location tracking | omitted | FixFlow CONTEXT block content | — |
| E155 | L371-371 | item §5.1 line: Today is <args.today>. Last commit on main: a31924a | omitted | FixFlow CONTEXT block content | — |
| E156 | L372-374 | item §5.1 line: PRODUCTION: both documented Railway URLs return Railway's edge 404 | omitted | FixFlow CONTEXT block content | — |
| E157 | L375-376 | item §5.1 line: Fleet: Xiaomi/Oppo/Vivo-class Android. attendance_event had 9 rows | omitted | FixFlow CONTEXT block content | — |
| E158 | L377-377 | item §5.1 line: Settled facts you take as given (do not re-investigate) | omitted | FixFlow CONTEXT block content | — |
| E159 | L378-380 | item §5.1 line: Prior registers to cite, not re-summarise | omitted | FixFlow CONTEXT block content | — |
| E160 | L381-385 | item §5.1 RULES: RULES: read-only unless your brief says "runs commands" | adapted | cite path:line; mark fact kinds; fewer well-evidenced items | §6 |
| E161 | L388-388 | heading §5.2: ### 5.2 Output schemas (JSON Schema; object root, required ⊆ properties) | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E162 | L391-391 | item §5.2 schema: const DEP = { type: 'string' } | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E163 | L392-398 | item §5.2 schema: const ENDPOINTS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E164 | L400-406 | item §5.2 schema: const CONFIG | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E165 | L408-413 | item §5.2 schema: const CONSTANTS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E166 | L415-427 | item §5.2 schema: const MAP | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E167 | L429-440 | item §5.2 schema: const RESEARCH | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E168 | L442-450 | item §5.2 schema: const REGISTER | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E169 | L452-460 | item §5.2 schema: const COMMANDS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E170 | L462-466 | item §5.2 schema: const DUMPFACTS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E171 | L468-477 | item §5.2 schema: const SCAN | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E172 | L479-505 | item §5.2 schema: const FINDINGS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E173 | L507-512 | item §5.2 schema: const CITATIONS | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E174 | L514-523 | item §5.2 schema: const VERDICT | superseded by harness-engineering (B5; OS C5) | schema-bound structured returns superseded; schemas are FixFlow-specific | §6 |
| E175 | L526-526 | heading §5.3: ### 5.3 Briefing and reading rules | adapted | brief contents; one-paragraph test | §6 |
| E176 | L528-530 | item §5.3 bullet 1: A brief names the goal, the files, the hypotheses | adapted | brief contents; one-paragraph test | §6 |
| E177 | L531-539 | item §5.3 bullet 2: Analysts: (a) (b) (c) (d) (e) rules (parent bullet) | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E178 | L531-534 | item §5.3 bullet 2(a): (a) start from the files named in the brief | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E179 | L534-535 | item §5.3 bullet 2(b): (b) never read a file over 300 lines whole | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E180 | L535-538 | item §5.3 bullet 2(c): (c) a map fact with source_kind: code and a path:line | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E181 | L537-539 | item §5.3 bullet 2(d): (d) take args.settled as given, but a settled fact | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E182 | L539-539 | item §5.3 bullet 2(e): (e) no npm, docker or git commands. | adapted | reading rules (a)-(e); (e) "no npm, docker or git" becomes per brief | §6 |
| E183 | L540-542 | item §5.3 bullet 3: Code on main yields candidates; device evidence yields conclusions. | adapted | code yields candidates, device evidence yields conclusions | §6 |
| E184 | L543-543 | item §5.3 bullet 4: Skeptics get the claim, its evidence and its failing condition | adapted | reviewer gets the claim, evidence and failing condition only | §8 |
| E185 | L544-544 | item §5.3 bullet 5: Mappers return constants, lines and names; the hypotheses tag routes | adapted | readers return facts, not verdicts | §6 |
| E186 | L545-545 | item §5.3 bullet 6: Every agent is told the scope and the rules | superseded by harness-engineering (B10) | "never tell an agent its tier" superseded: kind first, model passed | §3 |
| E187 | L549-549 | heading §6: ## 6. Why this shape and not a fixed pipeline | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E188 | L551-555 | item §6 bullet 1: The expensive thinking goes where evidence is thin. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E189 | L556-558 | item §6 bullet 2: Discovery is cheap because it is judgement-free | adapted | discovery cheap because judgement-free | §6 |
| E190 | L559-561 | item §6 bullet 3: Verification is bought where it moves the plan | superseded by harness-engineering (B2; OS C2) | multi-stage verification superseded by one blind review | §8 |
| E191 | L562-563 | item §6 bullet 4: Two Fable gates instead of a synthesis agent | superseded by harness-engineering (B1; OS C1) | two Fable gates superseded; Opus judges | §2 |
| E192 | L564-566 | item §6 bullet 5: Owner decisions gate the design agents. | adapted | user decisions gate design | §12 |
| E193 | L567-570 | item §6 bullet 6: Verification is skeptical about promotion, not about existence. | adapted | skeptical about promotion, not existence | §8 |
| E194 | L574-574 | heading §7: ## 7. Cost envelope (order of magnitude, before skills) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E195 | L578-578 | row §7: W1 16 agents 4 haiku · 9 sonnet-medium/high · 3 sonnet-web | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E196 | L579-579 | row §7: W2 analysts 8 agents 1 opus-xhigh (O-01) · 6 opus-high | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E197 | L580-580 | row §7: W2 verification ≤ 8 Sonnet citation checks · ≤ 12 Opus skeptics | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E198 | L581-581 | row §7: Fable gates 0 agents main session | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E199 | L583-587 | item §7: Fixed overhead per agent (CLAUDE.md ≈ 7.5k tokens + CONTEXT) | superseded by harness-engineering (B9) | resume by Workflow run id not taken; fixed overhead rule consistent with HK §1 | §3 |
| E200 | L591-591 | heading §8: ## 8. Harness and machine constraints the scripts must respect | omitted | section heading | — |
| E201 | L593-595 | item §8 bullet 1: Docker engine must be up before W1 launches | adapted | agents never start, install or reconfigure infrastructure | §10 |
| E202 | L596-597 | item §8 bullet 2: Node parity: CI pins Node 22, this machine has 24. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E203 | L598-602 | item §8 bullet 3: Never run expo prebuild or expo run:android in technician-app/ | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E204 | L603-607 | item §8 bullet 4: Expo sources live at C:\Users\User\.fixflow-cache\expo-src | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E205 | L608-613 | item §8 bullet 5: Web research: load WebSearch/WebFetch via ToolSearch first | adapted | web research honesty; two-denial stop | §6 |
| E206 | L614-617 | item §8 bullet 6: Postgres majors: prod is 17 (backend/Dockerfile pins | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E207 | L618-623 | item §8 bullet 7: Command agents: per-command timeout: 600000; on a timeout | superseded by harness-engineering (B3; OS C3) | `timeout: 600000` superseded by < 240 s; "never re-issue a mutating command" kept | §8, §10 |
| E208 | L624-625 | item §8 bullet 8: Open ranges, no lockfile in backend/pyproject.toml | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E209 | L626-627 | item §8 bullet 9: .claude/agents/ holds only fixflow-explorer.md today. | adapted | use an agent type only where its file exists | §3 |
| E210 | L628-628 | item §8 bullet 10: Nothing here touches production. Q2 is W0. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E211 | L630-630 | heading App A: ### Appendix A — backend gates recipe (S-07b, Git Bash | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E212 | L632-637 | item App A: Superseded for phase work (2026-11-13) by docs/program/lab/ff-gates.sh | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E213 | L640-643 | item App A cmd: export MSYS_NO_PATHCONV=1; B=, L=, U= variables | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E214 | L644-644 | item App A cmd: docker info --format '{{.ServerVersion}}' | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E215 | L645-645 | item App A cmd: docker network create fixflow-w1; docker rm -f | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E216 | L646-646 | item App A cmd: docker run -d --name fixflow-w1-db ... postgres:16-alpine | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E217 | L647-658 | item App A cmd: docker run -d --name fixflow-w1-gates ... python:3.12-slim sh -c script | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E218 | L650-651 | item App A script: cp -r /src /work; pip install -e ".[dev]" pip-audit | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E219 | L652-653 | item App A script: db readiness loop (60 s deadline, SETUP[db] TIMEOUT) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E220 | L654-655 | item App A script: FAIL=0; g() gate function writing gate-$i.log | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E221 | L656-657 | item App A script: gates: ruff format, ruff check, mypy, lint-imports, alembic upgrade, al | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E222 | L658-658 | item App A script: echo "SUMMARY FAIL=$FAIL"; exit "$FAIL" | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E223 | L659-659 | item App A cmd: docker wait fixflow-w1-gates > gates.exit | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E224 | L660-660 | item App A cmd: docker logs fixflow-w1-gates > gates.log | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E225 | L661-661 | item App A cmd: docker cp fixflow-w1-gates:/work/logs | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E226 | L662-662 | item App A cmd: grep -E "^(GATE | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E227 | L663-663 | item App A cmd: docker rm -f fixflow-w1-gates fixflow-w1-db; docker network rm | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E228 | L666-673 | item App A: Each gate's full output goes to its own file; the agent reports | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E229 | L675-675 | heading App B: ### Appendix B — fixed read-only query set for a restored dump | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E230 | L678-678 | item App B query 1: SELECT shop_id, name, center_lat ... FROM attendance_geofence | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E231 | L679-681 | item App B query 2: exact row counts for every public table (string_agg ... \gexec) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E232 | L682-685 | item App B query 3: max timestamp per event table (attendance_event, presence, ping, job_e | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E233 | L686-686 | item App B query 4: presence confirmed / width_bucket(accuracy_m) distribution | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E234 | L687-687 | item App B query 5: job_payment count and non-voided sum (Rs 34,400 baseline) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E235 | L688-688 | item App B query 6: staff_ledger / staff_ledger_chain counts and chain_head_seq | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E236 | L689-689 | item App B query 7: SELECT max(token) FROM job | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E237 | L690-690 | item App B query 8: SELECT consumer, last_seq FROM dispatch_cursor | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E238 | L691-691 | item App B query 9: SELECT sequencename, last_value FROM pg_sequences | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E239 | L692-692 | item App B query 10: SELECT version_num FROM alembic_version | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E240 | L695-695 | heading App C: ### Appendix C — restore stack for a prod dump (S-07b | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E241 | L698-698 | item App C cmd: export MSYS_NO_PATHCONV=1 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E242 | L699-699 | item App C cmd: D="$ARGS_DUMP_PATH" | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E243 | L700-700 | item App C cmd: docker network create fixflow-w1; docker rm -f fixflow-w1-restore | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E244 | L701-701 | item App C cmd: docker run -d --name fixflow-w1-restore ... postgres:17-alpine | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E245 | L702-702 | item App C cmd: pg_isready readiness loop (RESTORE[db] TIMEOUT) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E246 | L703-703 | item App C cmd: docker cp "$D" fixflow-w1-restore:/tmp/prod.dump | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E247 | L704-707 | item App C cmd: DROP SCHEMA public CASCADE (benign schema-exists error, O08-F06) | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E248 | L708-709 | item App C cmd: pg_restore --no-owner --no-privileges --exit-on-error; RESTORE EXIT= | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E249 | L710-711 | item App C cmd: docker cp appendix-b.sql; psql ON_ERROR_STOP=1 -f; QUERIES EXIT= | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E250 | L712-712 | item App C cmd: docker rm -f fixflow-w1-restore | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E251 | L715-718 | item App C: Follow docs/RUNBOOK-BACKUPS.md for the restore itself | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); appendices A-C | — |
| E252 | L722-722 | heading §9: ## 9. Skills that would make these agents materially better | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E253 | L724-727 | item §9: Wiring plan: a sourced skill is distilled into a project agent | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E254 | L731-731 | row §9: 1 Android background execution for Expo/React Native | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E255 | L732-732 | row §9: 1 Android field debugging protocol | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E256 | L733-733 | row §9: 1 Supabase / Railway / Cloudflare R2 recovery operations | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E257 | L734-734 | row §9: 1 Odoo external API and accounting import | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E258 | L735-735 | row §9: 2 Offline-first sync review | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E259 | L736-736 | row §9: 2 FastAPI + async SQLAlchemy + Alembic safety | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E260 | L737-737 | row §9: 2 Application security review (ASVS-style) | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E261 | L738-738 | row §9: 2 Self-hosting / homelab operations | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E262 | L739-739 | row §9: 3 EAS / Expo build and release | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E263 | L740-740 | row §9: 3 Device-level E2E for React Native (Maestro) | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E264 | L741-741 | row §9: 3 Pakistan small-business accounting context | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E265 | L742-742 | row §9: project FixFlow orchestration skill (written here) | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E266 | L743-743 | row §9: project FixFlow repo conventions | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E267 | L745-746 | item §9: Haiku candidates once skills exist: the H-0x extractors | omitted | EMS skill list and wiring into agent definitions; skills here follow binding decision 5 and C15 | — |
| E268 | L750-750 | heading §10: ## 10. Deliberately not in this document | omitted | section heading | — |
| E269 | L752-755 | item §10 bullet 1: The phased plan and its one-session-per-phase sizing | adapted | device evidence for reliability claims | §6 |
| E270 | L756-757 | item §10 bullet 2: Per-phase implementation recipes (Sonnet implements well-specified fixe | adapted | Opus owns invariant code: open decision A3; reviewers refute-by-default consistent with HK §6 | §16 A3, §8 |
| E271 | L758-758 | item §10 bullet 3: Any production action. | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| E272 | L762-762 | heading §11: ## 11. Change log | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E273 | L764-764 | heading §11 v3: ### v3 (2026-10-31) — after the second external review | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E274 | L766-766 | item §11 v3: Accepted, with the code facts that confirmed them: (label) | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E275 | L768-775 | item §11 v3 accepted 1: Data preservation is a procedure, not a notice. | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E276 | L776-778 | item §11 v3 accepted 2: Phone-recovery compatibility is now a W0 input | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E277 | L779-783 | item §11 v3 accepted 3: Verification buckets. UNVERIFIABLE is distinct from REFUTED | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E278 | L784-786 | item §11 v3 accepted 4: Script bookkeeping: not_started on HALT; .catch | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E279 | L787-789 | item §11 v3 accepted 5: Gate recipe: per-gate logs, a FAIL flag | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E280 | L790-792 | item §11 v3 accepted 6: Dump inspection: a separate Postgres 17 restore stack | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E281 | L792-796 | item §11 v3 accepted 7: Evidence rules: one-hop dependency reads allowed | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E282 | L797-798 | item §11 v3 accepted 8: Secret handling: the scan returns file, pattern | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E283 | L799-802 | item §11 v3 accepted 9: Reporting caps removed from analysts (a backlog field | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E284 | L804-804 | item §11 v3: Narrowed or rejected, with reasons: (label) | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E285 | L806-810 | item §11 v3 narrowed 1: "Background tasks keep syncing, so not opening the app | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E286 | L811-813 | item §11 v3 narrowed 2: "Default-refute creates false negatives" — accepted in mechanism | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E287 | L814-815 | item §11 v3 narrowed 3: "Six findings per analyst hides omissions" — accepted | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E288 | L817-817 | heading §11 v2: ### v2 (2026-10-31) — after three Opus critics and the first external revi | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E289 | L819-819 | item §11 v2 bullet 1: W0 added (owner pre-flight with the fleet notice) | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E290 | L820-820 | item §11 v2 bullet 2: H7 corrected: the edge 404 is a definitive rejection | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E291 | L821-821 | item §11 v2 bullet 3: O-01/O-02 merged into one xhigh analyst | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E292 | L822-822 | item §11 v2 bullet 4: Verification restructured: Sonnet citation check over all claims | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E293 | L823-823 | item §11 v2 bullet 5: Haiku extractors got typed schemas (additionalProperties:false) | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E294 | L824-824 | item §11 v2 bullet 6: Script contract added (stable labels, slices of five | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |
| E295 | L825-825 | item §11 v2 bullet 7: Machine facts corrected: Docker engine down | omitted | change log (EMS history); its accepted evidence rules are in §5.3, folded in §6 and §8 | — |

### SP: ems-workshop-1 SHIP-PLAN-2026-11.md (§0, §7, headings) (341 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| S1 | L1-1 | heading FixFlow: H1 FixFlow ship plan — phases sized to one session each (v9, 2026-11-13:  | omitted | EMS plan status and version history | — |
| S2 | L3-22 | item FixFlow: lead **Status: v9 — v8 plus the parallel-execution amendment | omitted | EMS plan status and version history | — |
| S3 | L24-24 | heading §0: H2 0. How to read and run this plan | adapted | section heading | §7 |
| S4 | L26-30 | item §0: **Sessions.** One phase per session. A phase marked | adapted | one phase per session kept; lanes/worktree gate stacks are EMS machinery | §7 |
| S5 | L31-46 | item §0: **Resume.** A code phase opens a **draft PR | superseded by harness-engineering (B11) | draft-PR resume and `Plan @ <sha>` superseded (no GitHub); the decisions journal and the six-question phase close are kept | §7 |
| S6 | L47-56 | item §0: **Routing (design doc §3).** Opus owns anything touching | adapted | "Opus owns" is open decision A3; reviewer contents (head version, fail-before/pass-after, changed expectations) folded into the one review; "main session never implements" kept | §8, §16 A3 |
| S7 | L57-60 | item §0: **Gates.** Backend gates run in Docker (Appendix A | adapted | ready-to-land: checks green; FixFlow gate specifics omitted | §9 |
| S8 | L61-84 | item §0: **Merge is not deploy — the drain image | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S9 | L85-88 | item §0: **Migrations** take the next free slot at rebase | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S10 | L89-91 | item §0: **Retired phones.** A roster phone that cannot be | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S11 | L93-93 | item §0: lead **Standing rules:** | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S12 | L95-98 | item §0: #1 Nothing ships to a phone before the drain | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S13 | L99-99 | item §0: #2 No field-reliability claim without device evidence from the | adapted | standing rule 2: device evidence | §6 |
| S14 | L100-101 | item §0: #3 The **drain image** is the `drain-image` tag (or | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S15 | L102-104 | item §0: #4 The dispatcher stays OFF. The cursor is re-seeded | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S16 | L105-110 | item §0: #5 The old Railway hostname: K=yes → it may | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S17 | L111-113 | item §0: #6 Technicians are "released" only by the written release | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S18 | L114-115 | item §0: #7 Money stays in integer minor units; no money | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S19 | L1561-1561 | heading §7: H2 7. Parallel execution (v9 amendment, 2026-11-13) | omitted | EMS history of the amendment | — |
| S20 | L1563-1569 | item §7: lead **Why.** v8 runs one phase at a time | omitted | EMS history of the amendment | — |
| S21 | L1571-1571 | heading §7.1: H3 7.1 Roles | adapted | section heading | §2 |
| S22 | L1573-1574 | item §7.1: **Coordinator session (Fable).** Owns this file, `W0-results.md`, `OWNER-VIEW.m | superseded by harness-engineering (B1; OS C1) | Fable coordinator superseded; file ownership kept for the owning planner | §2 |
| S23 | L1575-1582 | item §7.1: **Lane session (Opus lead, its own git worktree | superseded by harness-engineering (B7, B8; OS C7, C10) | lane lead implementing and coordinating helpers superseded | §2, §4 |
| S24 | L1583-1589 | item §7.1: **Reviewer (Opus, fresh context, never the author).** Unchanged | superseded by harness-engineering (B2; OS C2) | two reviews superseded; "author never chooses what its reviewer attacks" and SHA-bound verdict kept | §6, §8 |
| S25 | L1590-1599 | item §7.1: **Where a lane reads the program.** The plan, | adapted | a session reads the version it cites; git tags omitted | §6 |
| S26 | L1600-1602 | item §7.1: **Resume key.** A lane keeps the branch its | omitted | PR-title resume key and P1 cold-resume trial: GitHub and phase-specific (a new check needs the user's word) | — |
| S27 | L1603-1606 | item §7.1: **P1's cold-resume trial** (plan lines 322-328) gives its | omitted | PR-title resume key and P1 cold-resume trial: GitHub and phase-specific (a new check needs the user's word) | — |
| S28 | L1607-1611 | item §7.1: **Program files are the coordinator's.** A lane does | adapted | program files owned by the planner; workers report, the owner amends | §2 |
| S29 | L1613-1616 | heading §7.2: H3 7.2 Build-ahead | adapted | build-ahead classification | §9 |
| S30 | L1618-1618 | row §7.2: Kind \| Example What a lane does | adapted | build-ahead classification | §9 |
| S31 | L1620-1620 | row §7.2: **code** \| "P2a merged" where the phase calls P2a's functions | adapted | build-ahead classification | §9 |
| S32 | L1621-1621 | row §7.2: **value** \| the domain name, the fleet's highest versionCode builds | adapted | build-ahead classification | §9 |
| S33 | L1622-1622 | row §7.2: **operations / deploy** \| "P3b done", "P3c done", "deployed per runbook R5" | adapted | build-ahead classification | §9 |
| S34 | L1623-1623 | row §7.2: **evidence / decision** \| P4a's protocol findings, the SDK row, P9-0b's answers | adapted | build-ahead classification | §9 |
| S35 | L1625-1627 | item §7.2: lead **Merge-hold list.** "Merge is not deploy" is true | adapted | built and reviewed but held | §9 |
| S36 | L1629-1629 | row §7.2: PR(s) \| Held until Reason | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S37 | L1631-1631 | row §7.2: P5a, P5b-1, P5b-2, P14-n (every mobile PR after P2b-1) \| P4a passed and the §4  | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S38 | L1632-1632 | row §7.2: P6b-1, P6b-2 \| P4c done v8 sequences the late-flag migration after | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S39 | L1633-1633 | row §7.2: P7b-1 \| every roster phone on v2 or retired it | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S40 | L1634-1634 | row §7.2: P9a-1, P9a-2, P9b, P10a, P11 \| **P5d-2 done** (HR-A4, as written) and P9-0b ans | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S41 | L1635-1635 | row §7.2: P13a–P13d \| `T_close` `start.sh` would migrate as a role the | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S42 | L1637-1637 | item §7.2: lead **The classification, per code phase** (the Entry line | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S43 | L1639-1639 | row §7.2: Phase \| Lane v8 Entry clause → kind Build may | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S44 | L1641-1641 | row §7.2: P1 \| B-core none now its own gates and review | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S45 | L1642-1642 | row §7.2: P2a \| M none now its own gates and review | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S46 | L1643-1643 | row §7.2: P12a → P12 \| W P3a merged, P3b / P3c done → | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S47 | L1644-1644 | row §7.2: P9-0a \| B-tools "P3b done" → operations (it needs a | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S48 | L1645-1645 | row §7.2: P7a \| B-jobs "P1 merged" → no shared function found; | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S49 | L1646-1646 | row §7.2: P6a \| B-att "P1 merged" → config lines only; "P2b-1 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S50 | L1647-1647 | row §7.2: P2b-1 \| M P2a → code; domain, versionCode → value | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S51 | L1648-1648 | row §7.2: P3a \| O P1 → code (`FIXFLOW_GIT_SHA`, environment, deep-health) on | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S52 | L1649-1649 | row §7.2: P2b-2 \| B-tools P2b-1 → code (manifest schema) once P2b-1's | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S53 | L1650-1650 | row §7.2: P8a → P8b \| B-jobs P7a / P8a → code; anchor → | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S54 | L1651-1651 | row §7.2: P7b-2 \| O + media + web P3c → deploy | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S55 | L1652-1652 | row §7.2: P5a → P5b-1 → P5b-2 \| M P2b-1, P6a → code; P4a → evidence; | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S56 | L1653-1653 | row §7.2: P6b-1 → P6b-2 \| B-att P6a, P5a → code; P4c → operations | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S57 | L1654-1654 | row §7.2: P7b-1 \| B-core + W P7a → code; P3c XFF | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S58 | L1655-1655 | row §7.2: P9a-1 → P9a-2 → P9b → P10a \| B-jobs P8b → code; P9-0b → decision; "P5d-2 | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S59 | L1656-1656 | row §7.2: P13a–d \| O P4c → operations code only, late merge-hold | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S60 | L1658-1662 | item §7.2: lead **No undeclared splits.** A phase v8 made one | adapted | no undeclared splits | §9 |
| S61 | L1664-1668 | item §7.2: lead **P9-0b moves earlier.** Its real need is "a | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S62 | L1670-1674 | item §7.2: lead **HR-A4's "P5d-2 done" clause stands for merge and | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S63 | L1676-1678 | heading §7.3: H3 7.3 Lanes, file ownership and cross-lane contracts | adapted | two writers never on one file | §9 |
| S64 | L1680-1680 | row §7.3: Lane \| Owns Phases in order | omitted | FixFlow lane table | — |
| S65 | L1682-1682 | row §7.3: **B-core** \| `backend/app/core/`, `main.py`, `features/identity`, `features/ops | omitted | FixFlow lane table | — |
| S66 | L1683-1683 | row §7.3: **B-jobs** \| `features/jobs`, `media`, `customer_messaging`, the money and acco | omitted | FixFlow lane table | — |
| S67 | L1684-1684 | row §7.3: **B-att** \| `features/attendance`, `telemetry`, `tenancy` P6a → P6b-1 → P6b-2 | omitted | FixFlow lane table | — |
| S68 | L1685-1685 | row §7.3: **B-tools** \| new files under `backend/scripts/` and their tests P9-0a, | omitted | FixFlow lane table | — |
| S69 | L1686-1686 | row §7.3: **M** \| `technician-app/` P2a → P2b-1 → P5a → P5b-1 | omitted | FixFlow lane table | — |
| S70 | L1687-1687 | row §7.3: **W** \| `src/` outside a mixed phase's own feature folder | omitted | FixFlow lane table | — |
| S71 | L1688-1688 | row §7.3: **O** \| `ops/`, `ops-server.mjs`, compose files, Dockerfiles, runbooks P3a → | omitted | FixFlow lane table | — |
| S72 | L1689-1689 | row §7.3: **L** \| `ops/lab/`, `docs/program/lab/` L1 → L2 → L3 → | omitted | FixFlow lane table | — |
| S73 | L1690-1690 | row §7.3: **OWN** \| the phones, the dashboards, the host P0a → | omitted | FixFlow lane table | — |
| S74 | L1701-1701 | item §7.3: lead **Contracts fixed now** so lanes do not wait | adapted | contracts fixed in advance | §9 |
| S75 | L1703-1703 | row §7.3: Contract \| Value Producer → consumer | omitted | FixFlow contract rows | — |
| S76 | L1705-1705 | row §7.3: Origin marker \| response header `X-FixFlow-Api: 1` P1 → P2a, the | omitted | FixFlow contract rows | — |
| S77 | L1706-1706 | row §7.3: Verdict fixture \| `technician-app/src/shared/contracts/verdict-vectors.json` P6 | omitted | FixFlow contract rows | — |
| S78 | L1707-1707 | row §7.3: Telemetry event names \| `technician-app/src/shared/contracts/telemetry-events.j | omitted | FixFlow contract rows | — |
| S79 | L1708-1708 | row §7.3: Discard event \| `queue_discard`, props `{queue, kind, reason_class, owner_tech, | omitted | FixFlow contract rows | — |
| S80 | L1709-1709 | row §7.3: Drain manifest event \| `drain_manifest` (v8's name) P2b-1 → P2b-2, runbook | omitted | FixFlow contract rows | — |
| S81 | L1710-1710 | row §7.3: Sampler events \| `sampler_gap`, `geofence_error`, `crossing_recorded`, `notify_ | omitted | FixFlow contract rows | — |
| S82 | L1712-1712 | heading §7.4: H3 7.4 The machine | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S83 | L1714-1714 | row §7.4: Resource (measured 2026-11-13) \| Used for Cap | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S84 | L1716-1716 | row §7.4: 24 threads \| one backend gate stack per lane; Jest; Vitest; | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S85 | L1717-1717 | row §7.4: **RAM: 31 GB, about 11 GB free with other sessions running — \| everything the s | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S86 | L1718-1718 | row §7.4: Docker Desktop 29.9 (WSL2 VM, 15.5 GB) \| gates, restore rehearsals, the local f | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S87 | L1719-1719 | row §7.4: Windows Hypervisor Platform (enabled) + RTX 5070 \| the Android emulator, native | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S88 | L1720-1720 | row §7.4: 146 GB free disk \| worktrees (about 1.2 GB each with mobile `node_modules`), | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S89 | L1721-1721 | row §7.4: Android toolchain in the user folder `C:/Users/User/.fixflow-cache/android` (own | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S90 | L1722-1722 | row §7.4: A third-party antivirus (360 Total Security) is the active real-time scanner \|  | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S91 | L1723-1723 | row §7.4: Mains power \| the PC lost power at about 13:25 on | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); machine table | — |
| S92 | L1725-1738 | item §7.4: **Gates.** `bash C:/Users/User/Documents/projects/EMS_workshop1/docs/program/la | omitted | FixFlow gate script (B13) | — |
| S93 | L1739-1751 | item §7.4: **Slot lock.** `ff-slot.sh` has **two pools** since 2026-11-13 | superseded by harness-engineering (B12) | two-pool slot lock superseded by HK queue of ≤ 4; "never a heavy job outside the queue" kept | §4 |
| S94 | L1752-1757 | item §7.4: **Docker networks.** The predefined address pools are exhausted | adapted | never reconfigure infrastructure; remove only what you created | §10 |
| S95 | L1758-1761 | item §7.4: **Other sessions.** Another project's containers run on this | adapted | never reconfigure infrastructure; remove only what you created | §10 |
| S96 | L1762-1778 | item §7.4: **Memory, measured with eight lane sessions running (2026-11-13):** | superseded by harness-engineering (B12) | memory-bound lane ceilings are EMS machine facts | §4 |
| S97 | L1779-1780 | item §7.4: **Ready signal.** A lane that reports READY also | omitted | GitHub ready signal | — |
| S98 | L1782-1782 | heading §7.5: H3 7.5 New phases | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S99 | L1784-1785 | item §7.5: **L1 — Parallel gate harness** (coordinator). `ff-gates.sh`, `ff-slot.sh`, | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S100 | L1786-1795 | item §7.5: **L2 — Local Android compile gate** (lane L, | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S101 | L1796-1812 | item §7.5: **L3 — Device lab** (lane L; needs the | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S102 | L1813-1818 | item §7.5: **L4 — Train and restore rehearsal** (lane L). | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S103 | L1819-1827 | item §7.5: **P0a-prep** (coordinator). The `W0-results.md` step table committed, the | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S104 | L1828-1843 | item §7.5: **L3 runs in parts.** **L3a** (lane session, started | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S105 | L1845-1845 | heading §7.6: H3 7.6 Waves | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S106 | L1847-1847 | row §7.6: Wave \| Starts when Lanes | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S107 | L1849-1849 | row §7.6: **A** \| 2026-11-13 P1, P2a, L2, P7a, P6a, P9-0a, then | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S108 | L1850-1850 | row §7.6: **B** \| a wave-A PR is review-passed P2b-1 (on P2a), | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S109 | L1851-1851 | row §7.6: **C** \| wave-B tips are review-passed P5a (at risk), P8b, | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S110 | L1852-1852 | row §7.6: **D** \| as tips allow P5b-1, P5b-2, P6b-2, P9a-2, P9b, | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13); phases L1-L4 and waves | — |
| S111 | L1858-1870 | heading §7.7: H3 7.7 Merging | adapted | section heading | §9 |
| S112 | L1872-1881 | item §7.7: lead **`release/drain` is cut at `a31924a`** (`main` before the | omitted | EMS program content (FixFlow product, fleet, drain, Odoo, self-host, machine or PR history); not a process rule for My Driver (B13) | — |
| S113 | L1883-1883 | heading §7.8: H3 7.8 Record of this amendment | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S114 | L1885-1886 | item §7.8: lead **L1 — done 2026-11-13.** Baselines through `ff-gates.sh` on | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S115 | L1888-1888 | row §7.8: Kind \| Result Wall time Evidence | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S116 | L1890-1890 | row §7.8: backend \| 7 gates green; 757 tests, 0 skipped, 0 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S117 | L1891-1891 | row §7.8: web \| lint, format, 106 tests in 19 files, build: | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S118 | L1892-1892 | row §7.8: mobile \| typecheck, 334 tests in 39 suites, `expo export`: | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S119 | L1900-1902 | item §7.8: lead **The refuter pass on this section (2026-11-13).** One | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S120 | L1903-1904 | item §7.8: lead **v9.1**. Lanes P1, P2a and L2 had started | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S121 | L1906-1906 | row §7.8: # \| Severity Finding Disposition | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S122 | L1908-1908 | row §7.8: 1 \| blocker `release/drain` "at P1's squash commit" would swallow | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S123 | L1909-1909 | row §7.8: 2 \| major P3a-2 built first creates the runbook and | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S124 | L1910-1910 | row §7.8: 3 \| major The merge-hold let the accounting PRs deploy | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S125 | L1911-1911 | row §7.8: 4 \| major `queue_discard` keyed on the uploading principal loses | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S126 | L1912-1912 | row §7.8: 5 \| major Two gate runs for one lane could | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S127 | L1913-1913 | row §7.8: 6 \| major P1's cold-resume trial cannot find the plan | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S128 | L1914-1914 | row §7.8: 7 \| major The implementing lead wrote its own reviewer's | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S129 | L1915-1915 | row §7.8: 8 \| major P6a, P7b-1, P7b-2 were split across lanes | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S130 | L1916-1916 | row §7.8: 9 \| minor P1's ping ceiling and P6a's accuracy ceiling | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S131 | L1917-1917 | row §7.8: 10 \| minor P7a registers settings in `tenancy/specs.py`, a B-att | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S132 | L1918-1918 | row §7.8: 11 \| minor The gate container did not set `FIXFLOW_ENVIRONMENT` | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S133 | L1919-1919 | row §7.8: 12 \| minor Gates test the working tree but label | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S134 | L1920-1920 | row §7.8: 13 \| minor Extra pytest args can deselect integration tests; | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S135 | L1921-1921 | row §7.8: 14 \| minor The slot lock reaped live holders after | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S136 | L1922-1922 | row §7.8: 15 \| minor P9-0b was moved earlier in §7.2 but | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S137 | L1923-1923 | row §7.8: 16 \| minor v8's P7a refuses `log_payment` on a closed | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S138 | L1924-1924 | row §7.8: 17 \| minor Lane branch names differ from v8's Resume | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S139 | L1925-1925 | row §7.8: 18 \| minor A lane could read uncommitted plan text | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S140 | L1926-1926 | row §7.8: 19 \| minor A lab build baked with `api.<domain>` could | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S141 | L1927-1927 | row §7.8: 20 \| minor The telemetry-names file's creator moved without amending | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S142 | L1938-1942 | heading §7.9: H3 7.9 Rulings and plan corrections from the first lane reports and binding  | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S143 | L1944-1944 | row §7.9: # \| Source Finding Ruling | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S144 | L1946-1946 | row §7.9: R11 \| P7a lane (PR #191, journal 18) "Nothing the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S145 | L1947-1947 | row §7.9: C1 \| P7a lane The replay order in P7a's Deliverables | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S146 | L1948-1948 | row §7.9: C2 \| P7a lane; §7.8 finding 16 Closed-job payments: plan | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S147 | L1949-1949 | row §7.9: C3 \| P7a lane (journal 19) After a manager reassigns | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S148 | L1950-1950 | row §7.9: C4 \| P2a binding review (PR #189, finding 3) A | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S149 | L1951-1951 | row §7.9: C5 \| P2a binding review (findings 1, 2) One evidence-upload | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S150 | L1952-1952 | row §7.9: C6 \| P12a binding review (PR #193, finding 1) The | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S151 | L1953-1953 | row §7.9: C7 \| P12a binding review (finding 3) A genuinely separate | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S152 | L1954-1954 | row §7.9: C8 \| P2a binding review (unverified) A `drainAll` pass started | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S153 | L1955-1955 | row §7.9: C9 \| P2a binding review, second pass (finding N1) After | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S154 | L1956-1956 | row §7.9: C10 \| P1 binding review (finding 1) A legacy-secret token | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S155 | L1957-1957 | row §7.9: C11 \| P6a binding review (PR #192; five minor findings, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S156 | L1958-1958 | row §7.9: C12 \| coordinator, at the P6a merge A PR's green | adapted | C12: check on the merged result | §8 |
| S157 | L1960-1960 | row §7.9: C13 \| P7a binding review (PR #191 at `76a5128`; no | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S158 | L1961-1961 | row §7.9: C14 \| L2 binding review (PR #188 at `7cb4c7d`; one | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S159 | L1962-1962 | row §7.9: C15 \| P12a binding review, second pass (PR #193 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S160 | L1963-1963 | row §7.9: C16 \| P12a binding review, third pass (PR #193 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S161 | L1964-1964 | row §7.9: C17 \| P9-0a binding review (PR #190 at `af58e9b`; one | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S162 | L1965-1965 | row §7.9: C18 \| P6a follow-up, binding re-read (PR #196 at `a6e27f5`: | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S163 | L1966-1966 | row §7.9: C19 \| L2 binding review, second pass (PR #188 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S164 | L1967-1967 | row §7.9: C20 \| P12a follow-up, binding review (PR #198 at `67a68ae`: | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S165 | L1968-1968 | row §7.9: C21 \| P7a binding review, second pass (PR #191 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S166 | L1969-1969 | row §7.9: C22 \| P2b-1 binding review (PR #197 at `d2938f7`: PASS-WITH-FIXES; | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S167 | L1970-1970 | row §7.9: C23 \| P12a follow-up, second pass (PR #198 at `c70ae78`: | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S168 | L1971-1971 | row §7.9: C24 \| P3a binding review (PR #195 at `f9d4a5b`: PASS-WITH-FIXES, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S169 | L1972-1972 | row §7.9: C25 \| P9-0a binding review, second pass (PR #190: PASS, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S170 | L1973-1973 | row §7.9: C26 \| P2b-1 binding review, second and third pass (PR | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S171 | L1974-1974 | row §7.9: C27 \| P3a binding review, second pass (PR #195 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S172 | L1975-1975 | row §7.9: R12 \| **The owner, 2026-11-13** (answering the question left open | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S173 | L1976-1976 | row §7.9: C28 \| **The owner, 2026-11-13: "Yes, merge #185"**; the coordinator's | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S174 | L1977-1977 | row §7.9: C29 \| coordinator, 2026-11-13 19:30, after another session merged `main` | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S175 | L1978-1978 | row §7.9: C30 \| PR #204 binding review (PASS at `3182918`; the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S176 | L1979-1979 | row §7.9: C31 \| P8a binding review (PR #202 at `03e18a8`: PASS-WITH-FIXES, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S177 | L1980-1980 | row §7.9: C32 \| PR #205 binding review (PASS at `263694e`; the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S178 | L1981-1981 | row §7.9: C33 \| L3a binding review (PR #194 at `cece18f`: PASS-WITH-FIXES, | adapted | C33: a check is shown failing once; a probe corrected before reuse | §8 |
| S179 | L1982-1982 | row §7.9: C34 \| PR #206 binding review (PASS at `4804fd5`: the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S180 | L1983-1983 | row §7.9: C35 \| P8a fix round (PR #202 at `4d7e1e9`: C31 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S181 | L1984-1984 | row §7.9: C36 \| PR #207 binding review (PASS-WITH-FIXES at `a9c16ab`, one | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S182 | L1985-1985 | row §7.9: C37 \| PR #207 second pass (PASS at `007ab3c`, run | superseded by harness-engineering (B2; OS C2) | further review passes by choice superseded (one review, no third) | §8 |
| S183 | L1986-1986 | row §7.9: C38 \| L4's READY report (PR #201 at `9fa28c5`: restore | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S184 | L1987-1987 | row §7.9: C39 \| The two binding reviews of P2b-2 (PR #203 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S185 | L1988-1988 | row §7.9: C40 \| P8a second pass (PR #202 at `b2f5e7d`: PASS-WITH-FIXES, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S186 | L1989-1989 | row §7.9: C41 \| PR #208 (`[P1] follow-up`, the scheduler's time zone, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S187 | L1990-1990 | row §7.9: C42 \| L4 binding review (PR #201 at `9fa28c5`: PASS-WITH-FIXES, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S188 | L1991-1991 | row §7.9: C43 \| PR #208 binding review (at `a0d92e5`; the reviewer's | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S189 | L1992-1992 | row §7.9: C44 \| P8a third pass (PR #202 at `61c1c39`, the | superseded by harness-engineering (B2; OS C2) | three review passes superseded | §8 |
| S190 | L1993-1993 | row §7.9: C45 \| The P2b-1 lane's report at `4c50928` (the phone | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S191 | L1994-1994 | row §7.9: C46 \| P2b-1 re-review (PR #197 at `4c50928`: PASS-WITH-FIXES; every | superseded by harness-engineering (B2; OS C2) | resumed/fresh re-reviews of deltas superseded | §8 |
| S192 | L1995-1995 | row §7.9: C47 \| PR #209 binding review (the runbook batch at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S193 | L1996-1996 | row §7.9: C48 \| P2b-1 delta review by a fresh reviewer (PR | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S194 | L1997-1997 | row §7.9: C49 \| PR #210 binding review by a fresh reviewer | adapted | C49: a tripwire is not a proof | §8 |
| S195 | L1998-1998 | row §7.9: C50 \| P2b-1 re-read (PR #197 at `56329bf`: PASS-WITH-FIXES, wording | superseded by harness-engineering (B2; OS C2) | review-pass economics superseded | §8 |
| S196 | L1999-1999 | row §7.9: C51 \| PR #209 second pass (the runbook batch at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S197 | L2000-2000 | row §7.9: C52 \| The P8a lane's marker for PR #210 ("CI | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S198 | L2001-2001 | row §7.9: C53 \| The P2b-2 lane's marker for PR #203 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S199 | L2002-2002 | row §7.9: C54 \| The same marker (PR-body decision 31: "any parked | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S200 | L2003-2003 | row §7.9: C55 \| The coordinator's own check of the waves table | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S201 | L2004-2004 | row §7.9: C56 \| The P2b-2 lane's question to the coordinator, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S202 | L2005-2005 | row §7.9: C57 \| PR #201 second pass, part 1 (the reading | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S203 | L2006-2006 | row §7.9: C58 \| The L4 lane's table for PR #209 against | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S204 | L2007-2007 | row §7.9: C59 \| PR #203 second pass, part 1, both reviewers | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S205 | L2008-2008 | row §7.9: C60 \| **The owner's answer to decision N6, typed on | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S206 | L2009-2009 | row §7.9: C61 \| PR #201 second pass, part 2 (the reviewer's | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S207 | L2010-2010 | row §7.9: C62 \| PR #203 second pass, part 2, phone side | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S208 | L2011-2011 | row §7.9: C63 \| PR #203 second pass, part 2, server side | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S209 | L2012-2012 | row §7.9: C64 \| The runbook lane's ready signal for PR #211 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S210 | L2013-2013 | row §7.9: C65 \| PR #211 binding review (at `153edd0`, 2026-11-14 12:29 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S211 | L2014-2014 | row §7.9: C66 \| PR #211 delta re-read (at `eadafda`, 2026-11-14 13:01 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S212 | L2015-2015 | row §7.9: C67 \| **The owner's two starts on 2026-11-14**: he started | superseded by harness-engineering (B12) | load rule exceeded on the owner's word: EMS machine | §4 |
| S213 | L2016-2016 | row §7.9: C68 \| The P2b-2 lane's marker `203-3a8afb3` (2026-11-14 13:34: rulings | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S214 | L2017-2017 | row §7.9: C69 \| PR #211 second delta re-read (at `11cf740`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S215 | L2018-2018 | row §7.9: C70 \| PR #212 binding review (P12 at `e434f41`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S216 | L2019-2019 | row §7.9: C71 \| PR #212 delta re-read (P12 at `7a160d9`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S217 | L2020-2020 | row §7.9: C72 \| PR #203 phone-side delta re-read (P2b-2 at `d2227ec`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S218 | L2021-2021 | row §7.9: C73 \| PR #214 binding review (`[P12] follow-up` at `56e9623`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S219 | L2022-2022 | row §7.9: C74 \| The owner's answer to the chain-anchor decision of | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S220 | L2023-2023 | row §7.9: C75 \| PR #203 phone-side delta re-read (P2b-2 at `3f1e07e`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S221 | L2024-2024 | row §7.9: C76 \| PR #215 phone-upload review (P7b-2 at `40bfcfa`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S222 | L2025-2025 | row §7.9: C77 \| PR #215 security review (P7b-2 at `40bfcfa`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S223 | L2026-2026 | row §7.9: C78 \| PR #197 delta re-read (P2b-1 at `d1ae31d`, the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S224 | L2027-2027 | row §7.9: C79 \| The P8b lane's ready marker for PR #216 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S225 | L2028-2028 | row §7.9: C80 \| PR #215 whole-PR review (P7b-2 at `40bfcfa`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S226 | L2029-2029 | row §7.9: C81 \| The P2b-1 lane's answer in its marker `197-a08c6f7` | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S227 | L2030-2030 | row §7.9: C82 \| The web lane's question under ruling C79's rule | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S228 | L2031-2031 | row §7.9: C83 \| PR #197 second delta re-read (P2b-1 at `a08c6f7`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S229 | L2032-2032 | row §7.9: C84 \| PR #216 migration review (P8b at `bd6a103`, 2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S230 | L2033-2033 | row §7.9: C85 \| PR #217 binding review (the web half of | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S231 | L2034-2034 | row §7.9: C86 \| PR #197 third delta re-read (P2b-1 at `5fbc441`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S232 | L2035-2035 | row §7.9: C87 \| The P2b-2 lane's question before building C86 (2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S233 | L2036-2036 | row §7.9: C88 \| PR #197 fourth delta re-read (P2b-1 at `4f3d89a`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S234 | L2037-2037 | row §7.9: C89 \| PR #216 whole-PR binding review (P8b at `bd6a103`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S235 | L2038-2038 | row §7.9: C90 \| The P2b-1 lane's marker for `dbc95a2` (the C88 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S236 | L2039-2039 | row §7.9: C91 \| The P2b-2 lane's question while building C78 (2026-11-14 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S237 | L2040-2040 | row §7.9: C92 \| PR #197 fifth delta re-read (P2b-1 at `dbc95a2`, | adapted | C92: rule a sentence only from code read | §6 |
| S238 | L2041-2041 | row §7.9: C93 \| PR #215 delta re-reads at `b57f811` (the round | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S239 | L2042-2042 | row §7.9: C94 \| PR #215 whole-PR delta re-read (P7b-2 at `b57f811`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S240 | L2043-2043 | row §7.9: C95 \| PR #216 delta re-reads at `3d9696e` (the round | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S241 | L2044-2044 | row §7.9: C96 \| PR #218 binding review (the P8b follow-up of | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S242 | L2045-2045 | row §7.9: C97 \| PR #215 second delta re-reads at `d92b9ce` (the | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S243 | L2046-2046 | row §7.9: C98 \| PR #203 phone-side delta re-read (P2b-2 at `2375fd6`, | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S244 | L2047-2047 | row §7.9: C99 \| After the merges of 2026-11-14 evening (PR #216 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S245 | L2048-2048 | row §7.9: C100 \| PR #203 delta re-reads at `2375fd6` (the round | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S246 | L2049-2049 | row §7.9: C101 \| PR #219 binding review (the runbook follow-up of | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S247 | L2050-2050 | row §7.9: C102 \| PR #219 delta re-read (the fixes of C101 | superseded by harness-engineering (B2; OS C2) | fresh reviewer for a last delta superseded | §8 |
| S248 | L2051-2051 | row §7.9: C103 \| PR #203 reviews at `cccabf6` (the round of | adapted | C103: rule from the source read | §6 |
| S249 | L2052-2052 | row §7.9: C104 \| PR #203 narrow review of the last delta | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S250 | L2053-2053 | row §7.9: C105 \| The coordinator's own checks on PR #203 at | adapted | C105: merged-result check early | §8 |
| S251 | L2054-2054 | row §7.9: C106 \| PR #203 at `ff4c34f` (the lane's push of | adapted | C106: check a ruling against every line it lands on | §9 |
| S252 | L2055-2055 | row §7.9: C107 \| The coordinator's four checks on PR #203 at | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S253 | L2056-2056 | row §7.9: C108 \| The coordinator, reading runbook section 11 for C106 | omitted | EMS findings and rulings on FixFlow code and runbooks (B13) | — |
| S254 | L2058-2058 | item §7.9: lead **Merged so far (by 2026-11-14 02:51):** P1 as | omitted | EMS merge history | — |
| S255 | L2060-2075 | item §7.9: lead **What the binding reviews were worth.** Every lane | adapted | no landing on a self-check alone; reviews re-ran the claim (supports done-claim rule) | §8 |
| S256 | L2077-2083 | item §7.9: lead **The API outages of 14:55 and 15:15.** The | adapted | outage and shutdown restart order; cut-off sessions do not report | §10 |
| S257 | L2085-2094 | item §7.9: lead **The shutdown of 2026-11-13.** The PC shut down | adapted | outage and shutdown restart order; cut-off sessions do not report | §10 |
| S258 | L2096-2109 | item §7.9: lead **The app restart of 2026-11-14.** At 02:32 the | adapted | app restart kills what sessions launched | §10 |
| S259 | L2111-2120 | item §7.9: lead **The load rule since 04:10.** The owner's own | superseded by harness-engineering (B12) | EMS load rule (memory/commit charge): machine-specific | §4 |
| S260 | L2122-2124 | item §7.9: lead **The drain manifest contract, version 2 (ruling C39).** | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S261 | L2126-2136 | item §7.9: #1 **Install id.** A UUID minted per install by | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S262 | L2137-2138 | item §7.9: #2 **Schema.** The manifest's `schema` value changes; the audit | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S263 | L2139-2139 | item §7.9: #3 **Snapshot time.** `taken_at` is stamped before the storage | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S264 | L2140-2141 | item §7.9: #4 **Locations by identity.** A queued location row exports | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S265 | L2142-2144 | item §7.9: #5 **No free text.** A manifest and an after-report | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S266 | L2145-2155 | item §7.9: #6 **The after-report (`drain_after`).** Built by the same builder | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S267 | L2156-2164 | item §7.9: #7 **What the audit does with it.** It uses | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S268 | L2165-2171 | item §7.9: #8 **Evidence by owner.** Evidence matched by job state | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S269 | L2172-2218 | item §7.9: #9 **Discards.** A trace or an after-report entry clears | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S270 | L2219-2246 | item §7.9: #10 **Superseded.** Only a later manifest or after-report of | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S271 | L2247-2248 | item §7.9: #11 **Unexpected rows.** Device time judges only punches and | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S272 | L2249-2259 | item §7.9: #12 **Exit codes.** 0: every row accounted for; the | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S273 | L2260-2260 | item §7.9: #13 **One snapshot.** The whole audit runs in one | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S274 | L2261-2264 | item §7.9: #14 **In the procedures.** P2c, P4a, P4b and runbook | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S275 | L2265-2286 | item §7.9: #15 **A newer write under the same stable id | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S276 | L2287-2290 | item §7.9: #16 **The droppable queues (ruling C45).** A ping, breadcrumb | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S277 | L2291-2297 | item §7.9: #17 **A store that became unreadable (ruling C45).** When | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S278 | L2298-2310 | item §7.9: #18 **Deleted on the phone, deletion not recorded (ruling | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S279 | L2311-2327 | item §7.9: #19 **A parked row by its reason class (ruling | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S280 | L2329-2336 | item §7.9: **`drain_manifest` props, `schema` = `fixflow.drain_manifest.v2`.** Exactly the | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S281 | L2337-2339 | item §7.9: **`queue_discard` props.** The version-1 fields (`queue`, `kind`, `reason_class | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S282 | L2340-2347 | item §7.9: **`drain_after` props, `schema` = `fixflow.drain_after.v1`.** `install_id`; `ma | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S283 | L2348-2354 | item §7.9: **Reading it.** A row is the same row | omitted | EMS drain-manifest contract (program content, per brief) | — |
| S284 | L117-126 | heading §1: H2 1. Milestones against the five goals | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S285 | L128-166 | heading §2: H2 2. Dependency order | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S286 | L168-217 | heading §3: H2 3. Phase checklist | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S287 | L219-293 | heading P0a: H2 P0a — Owner pre-flight (owner session, today) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S288 | L295-315 | heading P0b: H2 P0b — Procurement: domain, box or VPS, ISP, UPS (owner-run, dated) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S289 | L317-382 | heading P1: H2 P1 — Backend first-boot gate, PIN policy, origin marker, deep-health exposu | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S290 | L384-419 | heading P2a: H2 P2a — Offline engine honesty (mobile code; one PR; no build) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S291 | L421-456 | heading P2b-1: H2 P2b-1 — Drain tooling and fleet profile (mobile code; one PR; no build) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S292 | L458-479 | heading P2b-2: H2 P2b-2 — Drain audit script (backend code; one PR; migration-free) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S293 | L481-497 | heading P2c: H2 P2c — Fleet APK v1: build, signature, install proof (EAS + one spare phone | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S294 | L499-582 | heading P3a: H2 P3a — Self-host repository changes (code; one PR; migration-free) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S295 | L584-613 | heading P3b: H2 P3b — Host ready, restore, PIN rotation (owner session at the host: VPS by | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S296 | L615-656 | heading P3c: H2 P3c — Pre-cutover verification (owner session + session; route stays close | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S297 | L658-667 | heading P12a: H2 P12a — Web payment idempotency fix (web; one small PR; before P4a) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S298 | L669-710 | heading P4a (×n until passed): H2 P4a (×n until passed) — Pilot drain (operations; one ses | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S299 | L712-723 | heading P4b (×n): H2 P4b (×n) — Fleet drain, one session per workshop visit | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S300 | L725-747 | heading P4c: H2 P4c — Window close, ceilings, re-seed, deploy train (owner + session; one  | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S301 | L749-765 | heading P4r (×n): H2 P4r (×n) — Late re-open, one session per late phone | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S302 | L767-785 | heading P5-spike: H2 P5-spike — Commercial background-location SDK spike (spare phone; deb | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S303 | L787-835 | heading P5a: H2 P5a — Geofence and sampler fixes (mobile code; one PR) + compile gate | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S304 | L837-854 | heading P5b-1: H2 P5b-1 — Permissions, OEM onboarding, remaining patches, typed-id login ( | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S305 | L856-876 | heading P5b-2: H2 P5b-2 — Shift reminder, boundary rules, APK-side fields (mobile code; on | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S306 | L878-895 | heading P5c: H2 P5c — Pilot validation of v2 (pilot phone; one session) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S307 | L897-906 | heading P5d-1a (×n): H2 P5d-1a (×n) — Fleet install of v2, one session per workshop visit | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S308 | L908-914 | heading P5d-1b (×n): H2 P5d-1b (×n) — Per-OEM protocol runs (one session per one or two OE | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S309 | L916-929 | heading P5d-2: H2 P5d-2 — 48 h review (one session, at T0 + 48 h with every OEM row presen | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S310 | L931-956 | heading P6a: H2 P6a — Attendance truth, migration-free (backend + small web; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S311 | L958-977 | heading P6b-1: H2 P6b-1 — Attendance migration: late flags, adjustments, payroll version a | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S312 | L979-990 | heading P6b-2: H2 P6b-2 — Heartbeat index, sampler-health read, dispatcher guard, audit sc | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S313 | L992-1023 | heading P7a: H2 P7a — Authorization model and money guards (backend; one PR; migration-fre | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S314 | L1025-1043 | heading P7b-1: H2 P7b-1 — Login, lock and session hardening (backend + web login; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S315 | L1045-1055 | heading P7b-2: H2 P7b-2 — Ops console, media, web dependencies, Cloudflare rules (ops-serv | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S316 | L1057-1070 | heading P8a: H2 P8a — Money integrity 1 (backend; one PR; one migration) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S317 | L1072-1097 | heading P8b: H2 P8b — Money integrity 2 (backend; one PR; one migration) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S318 | L1099-1110 | heading P9-0a: H2 P9-0a — Week-export script (backend; one small PR; no deploy needed) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S319 | L1112-1136 | heading P9-0b: H2 P9-0b — Odoo and books rehearsal (owner + accountant session; the decide | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S320 | L1138-1156 | heading P9a-1: H2 P9a-1 — Accounting slice 1: posting tables, triggers, decision API (back | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S321 | L1158-1168 | heading P9a-2: H2 P9a-2 — Accounting slice 2: stager (backend; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S322 | L1170-1179 | heading P9b: H2 P9b — Approval and reconciliation UI (web + backend read API; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S323 | L1181-1192 | heading P10a: H2 P10a — CSV export, transport seam, exports page (backend + web; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S324 | L1194-1200 | heading P10b: H2 P10b — Odoo import rehearsal (owner session) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S325 | L1202-1208 | heading P11: H2 P11 — JSON-2 push adapter (optional; Custom plan only) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S326 | L1210-1217 | heading P12: H2 P12 — Web manager defects (web; one PR) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S327 | L1219-1225 | heading P13a: H2 P13a — DB role split (backend + ops; one PR; one migration) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S328 | L1227-1235 | heading P13b: H2 P13b — Backup encryption, put-only token, retention, first drill (backend | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S329 | L1237-1249 | heading P13c: H2 P13c — Monitoring upgrade, node:22 images, lock file (ops; one PR) — then | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S330 | L1251-1264 | heading P13e: H2 P13e — Primary host move: VPS → home box (owner session; runbook R9) — sk | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S331 | L1266-1283 | heading P14-n: H2 P14-n — Expo SDK upgrade, one phase per major; P14-fleet (×n) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S332 | L1285-1321 | heading §4: H2 4. What the owner decides, and when it blocks | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S333 | L1323-1361 | heading §5: H2 5. Register coverage | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S334 | L1363-1363 | heading §6: H2 6. Adjudication record | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S335 | L1365-1378 | heading §6.1: H3 6.1 The v1 critique (138 findings; `SHIP-PLAN-2026-11-critique.md`) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S336 | L1380-1399 | heading §6.2: H3 6.2 The v2 verification (141 findings; `SHIP-PLAN-2026-11-critique-2.md`) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S337 | L1401-1429 | heading §6.3: H3 6.3 The v3 verification (52 findings; `SHIP-PLAN-2026-11-critique-3.md`) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S338 | L1431-1457 | heading §6.4: H3 6.4 The v4 delta check (47 findings; `SHIP-PLAN-2026-11-critique-4.md`) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S339 | L1459-1502 | heading §6.5: H3 6.5 Rulings | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S340 | L1504-1530 | heading §6.6: H3 6.6 The harness and architecture review (2026-11-01; `HARNESS-REVIEW-2026 | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |
| S341 | L1532-1559 | heading §6.7: H3 6.7 The v7 final check (critique-5 part 2; 10 major, 12 minor, 1 note) | omitted | EMS product phases (headings only, per brief); process-rule flags handled in Part C | — |

### SP-flag: SHIP-PLAN process-rule flags outside §0/§7 (52 rows)

| Entry | Lines | Checklist label | Disposition | Reason | Landed in |
|---|---|---|---|---|---|
| flag | L293 | P0a: **Workflow.** None; a Sonnet chat can help read a dashboard. **Resume.** The | omitted | P0a workflow: owner operations | — |
| flag | L324 | P1: `docs/program/evidence/resume-trial-P1/expected.json` and commits it, then dispatches  | omitted | P1 cold-resume trial: phase-specific; a new check needs the user's word (KR K18) | — |
| flag | L325 | P1: Sonnet agent given only the repository and "read SHIP-PLAN §0 and P1"; | omitted | P1 cold-resume trial: phase-specific; a new check needs the user's word (KR K18) | — |
| flag | L373 | P1: **Done when.** Backend gates green in Docker and CI; `curl -i` on | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L376 | P1: **Workflow.** Opus implements; Sonnet writes tests from this list; Opus reviewer with | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L381 | P1: are never cherry-picked onto `release/drain`. **Resume.** Branch `fix/backend-first-bo | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L414 | P2a: **Workflow.** Opus implements; Sonnet tests from the design's list; Opus reviewer bri | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L417 | P2a: 10 (same brief); **P2c's** entry then adds "P2a-2 merged" (P2b-1 does not | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L418 | P2a: **Resume.** Branch `fix/mobile-engine-honesty`; draft PR checklist. | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L450 | P2b-1: **Done when.** Mobile gates green; `expo export --platform android` + `grep -a` | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L453 | P2b-1: **Workflow.** Opus for the manifest gate, un-park ordering, retry advice, pending-m | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L454 | P2b-1: for screens and banner; Opus reviewer briefed with O-10 R1–R7. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L475 | P2b-2: **Done when.** Backend gates green (pytest against a fixture manifest and a | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L478 | P2b-2: **Workflow.** Opus (matching rules halt the fleet on a mismatch); Opus reviewer. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L574 | P3a: **Done when.** Gates and CI green; local smoke green; runbook steps numbered. | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L575 | P3a: **Workflow.** Sonnet drafts configs and runbook from O-08; Opus reviews compose, rest | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L613 | P3b: **Size.** One session (case (a) restoring the P0a dump is the long | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L655 | P3c: **Workflow.** The session guides; Opus reviews the XFF/stopped-tunnel results against | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L704 | P4a: R7); a server-side fix is cherry-picked onto `release/drain` and re-tagged (rule 3); | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L710 | P4a: **Workflow.** The session guides; Sonnet tabulates logcat. **Resume.** The Pilot tabl | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L784 | P5-spike: **Owner inputs.** The spare phone; the licence quote. **Workflow.** Opus builds; | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L833 | P5a: **Workflow.** Opus implements; Sonnet tests; Opus reviewer with CLAUDE.md's location  | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L853 | P5b-1: **Workflow.** Opus for native patches and login; Sonnet for screens; Opus reviewer. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L875 | P5b-2: **Workflow.** Opus for the reminder and the rules; Sonnet for screens; Opus | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L929 | P5d-2: **Workflow.** Sonnet tabulates; the session judges. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L955 | P6a: **Workflow.** Opus for the rule and derivation; Sonnet web + tests; Opus | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L976 | P6b-1: **Workflow.** Opus throughout. **Size.** Large. **Resume.** Branch `feat/attendance | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L990 | P6b-2: its output recorded. **Workflow.** Opus. **Size.** Medium. **Resume.** Branch `feat | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1022 | P7a: **Workflow.** Opus; Sonnet tests; Opus reviewer hunting field flows the checks would | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1042 | P7b-1: **Workflow.** Opus; Sonnet for the web login; Opus reviewer. **Size.** Medium. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1053 | P7b-2: the **web part rides the train** before `T_close` (or is cherry-picked as | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L1054 | P7b-2: `release/drain-web`); the ops part may deploy any time. **Workflow.** Sonnet; Opus  | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1070 | P8a: **Workflow.** Opus. **Resume.** Branch `feat/money-integrity-1`. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1093 | P8b: **Workflow.** Opus. **Size.** Large. If long, land revisions + chain first and | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1109 | P9-0a: part of the image). **Workflow.** Opus (money-adjacent code, §0 routing); Opus revi | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1153 | P9a-1: **Done when.** Gates and CI green; fixture postings approve/reject; `UPDATE posting | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L1154 | P9a-1: real Postgres; merged; deploy-train row added (or deployed after `T_close`). **Work | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1167 | P9a-2: merged; deploy-train row added (or deployed after `T_close`). **Workflow.** Opus. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1176 | P9b: Gates green (a test approves a staged posting and the delta moves); | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L1179 | P9b: P10b's). **Workflow.** Opus endpoint; Sonnet pages. **Resume.** Branch `feat/accounti | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1192 | P10a: **Workflow.** Opus; Sonnet runbook + page. **Resume.** Branch `feat/accounting-csv-e | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1208 | P11: after `T_close`). **Workflow.** Opus. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1217 | P12: **Workflow.** Sonnet. **Resume.** Branch `fix/web-manager-defects`. | adapted | per-phase "Workflow" routing (Opus implements, Sonnet tests, Opus reviews): open decision A3; Done-when/cherry-pick lines are FixFlow gates (B13) | §16 A3 |
| flag | L1224 | P13a: cannot `UPDATE job_event` in a test; deployed per runbook R5. **Workflow.** Opus. | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L1248 | P13c: green and deployed with the audit output attached. **Workflow.** Sonnet (P13c), Opus | omitted | FixFlow Done-when gate, resume branch, size, deploy or cherry-pick line (B11, B13); not a process rule here | — |
| flag | L1433 | §6.4: **Accepted** (default), with these results: `release/drain` built by cherry-pick onl | omitted | release/drain cherry-pick rules: FixFlow release | — |
| flag | L1481 | §6.5: nothing else, applied by cherry-pick only), re-cut only for drain-tool fixes; everyt | omitted | release/drain cherry-pick rules: FixFlow release | — |
| flag | L1522 | §6.6: `Plan @ <sha>` and the resume diff, the in-PR decisions list, SHA-bound | adapted | harness rules adopted into SP §0 (decisions journal, SHA-bound review, fail-before evidence, six-question close, one phase per new session) | §7, §8 |
| flag | L1523 | §6.6: fail-before evidence, the six-question phase close; skip-aware gates and the CLAUDE. | adapted | harness rules adopted into SP §0 (decisions journal, SHA-bound review, fail-before evidence, six-question close, one phase per new session) | §7, §8 |
| flag | L1530 | §6.6: phase per new session is the defence (HR-C1–C5). | adapted | harness rules adopted into SP §0 (decisions journal, SHA-bound review, fail-before evidence, six-question close, one phase per new session) | §7, §8 |
| flag | L1556 | §6.7: pass is scheduled: the remaining risk is in execution, which P0a starts | superseded by harness-engineering (internal EMS; SP §7.1 L1607-1611) | "amends this file in the same PR" superseded by §7.1 (workers report, owner amends) | §2 |
| flag | L1557 | §6.7: records the finding in its W0-results step table and amends this file | superseded by harness-engineering (internal EMS; SP §7.1 L1607-1611) | "amends this file in the same PR" superseded by §7.1 (workers report, owner amends) | §2 |

## Source integrity check

`Get-FileHash -Algorithm SHA256` of every file under `docs\orchestration\source\` (except `MANIFEST.md`), compared with the SHA-256 values in `MANIFEST.md`, run 2026-12-05 01:21:00: **14 MATCH, 0 MISMATCH.** No source file was edited.


## Amendment 1 (2026-12-05): the user's settled decisions

After the brief was updated, the document took the user's settled rules from timeline Part 0 as rules: C19 (sessions never address the user; §1 decision 9 and §2), C1, C2, C3, C10, C11 (77 M tokens for sessions 01-10, the user's decision of 2026-12-05 relayed by the orchestrator, superseding the 62 M in the brief), A11 (§1, §3); and the open rows A11, C19, C20 were added to §16. These come from the user, not from a source file, so they add no ledger rows. The nearest HE text to C19 is RT L15 and L81 (both rows `adapted`, landing §4; C19 now also lands in §1 and §2).

Source integrity re-checked at 2026-12-05 01:22:55 with Get-FileHash against MANIFEST.md: **14 MATCH, 0 MISMATCH.**


## Amendment 2 (2026-12-05): repair after review (`docs\orchestration\reviews\orch-doc-review.md`, verdict REPAIR)

Breaking findings, all fixed in ORCHESTRATION.md:
- B1 (fallback for a missing lean type had no source): removed from §3 as a rule; it is now the interim rule of open decision C14 in §16, with the silent sources named (HK L12, KR K1, ED L626-627).
- B2 (400-character closing-message rule had no source): removed from §6 as a rule; listed in §16 as open decision D-1 (not a timeline row), with that text as its interim rule.
- B3 (hypothesis shown as measured): §3 now gives HK L36's two statuses, the figure `[measured, hc1-0104]` and the rule `[hypothesis, r57-0210]`; HI 4.3's PROVEN is marked as its rating of the measured load.

Non-breaking findings:
1. Fixed: §3's `test` row says HK allows Haiku or Sonnet and binding decision 6 narrows it; ledger H1-18 reason corrected.
2. Fixed: §7 cites HI L1158 for the added clause; ledger H1-63 reason corrected.
3. Fixed: §10 adds reading a silent child's transcript tail and keep-awake before each wave (RT L335, L355); ledger H4-117 reason corrected.
4. Fixed: §4 adds "command output to a log, tail and exit code returned" (ED L217-218); ledger E108 reason corrected.
5. Stands: "claims are batched per verifier" serves EMS's separate verifier stages, which are superseded (B2); the ledger E47 reason now says so.
6. Fixed: §12 restores "not tuned to one repository" (K19) and "an open copy found past a sign-in" (K20).
7. Fixed: the unsourced "Not needed before Phase 4" removed from §4.
8. Fixed: §0 lists UNPROVEN-NO-EVIDENCE among the inventory's statuses.
9. Fixed: §7's state-file line says "HI 4.4 PROVEN for the REPO form only".
10. Fixed: §7 and §14 each name the HI line they take (HI 4.1 for the rule, PROVEN; HI §3 L1070-1072 for the mitigation, UNPROVEN).
11. Fixed: ledger rows E61, E63, E64, E181 and E281 now carry the source's line ranges (E62 was already right); dispositions unchanged.

Row counts are unchanged (1024 rows: 42 kept verbatim, 265 adapted, 53 superseded, 664 omitted). Nothing outside ORCHESTRATION.md and this ledger was changed.

Source integrity re-checked at 2026-12-05 01:33:03 with Get-FileHash against MANIFEST.md: **14 MATCH, 0 MISMATCH.**

DONE 2026-12-05 01:33:03


## Amendment 3 (2026-12-05, about 17:15): the user's rulings on review and on coding models

Source of both: the user, 2026-12-05 about 17:15, relayed by the orchestrator; the user's words are quoted in ORCHESTRATION.md §1 decisions 10 and 11. They add no source-file rows. Each row below names the rule changed and the ruling. Ruling (a) = decision 10, no refute or review sessions; ruling (b) = decision 11, all coding on Sonnet at medium or high effort. Row counts above are unchanged; the ledger rows of the sources that these rows touch (HK H1-5 `refute`/`build-invariant` and the review rows HK L98, KR K5/K16, ED §4, SP §7.1) keep their dispositions, now read with these amendments.

| Entry | Rule changed | Ruling | Change | Landed in |
|---|---|---|---|---|
| AM3-1 | New: no refute or review sessions from now on | (a) | added as decision 10; supersedes every review rule even where unmarked; tests and checks stay | §1 |
| AM3-2 | New: all coding on Sonnet at medium or high | (b) | added as decision 11 | §1 |
| AM3-3 | Role "Reviewer / auditor" (refute, Opus, high; one blind review) | (a) | replaced by "none"; correctness from checks and the tester's live checks | §2 |
| AM3-4 | Kind `refute (session)` (HK §1: Opus, high) | (a) | not started; HK kind kept in this ledger | §3 |
| AM3-5 | Kind `build`: effort "high for installing and cross-referencing" | (b) | Sonnet for all coding; effort medium or high, high for installing and cross-referencing kept | §3 |
| AM3-6 | Kind `build-invariant`: "Sonnet + Opus review (HK: Opus)" | (a), (b) | Sonnet, no Opus review, medium or high | §3 |
| AM3-7 | Open decision A3 (`build-invariant` on Opus; interim: Opus reviewer judges invariant work) | (a), (b) | settled; "Sonnet stalled on clippy" kept as the recorded risk, caught by clippy `-D warnings` and the landing check | §16 |
| AM3-8 | Open decision B2 (EMS reviews vs HE one blind review) | (a) | interim rule now "no review of any kind" | §16 |
| AM3-9 | New settled row R-1 (not a timeline row) | (a) | records decision 10 beside the settled rows | §16 |
| AM3-10 | HK L94: "Run a test or review only if its result can change what is done next" | (a) | review part marked superseded; test part and bullet kept; lead bullet added stating what survives | §8 |
| AM3-11 | HK L98 / KR K5: one blind review per deliverable at most (creep-gate) | (a) | marked superseded; text kept; creep-gate stays installed | §8 |
| AM3-12 | KR K16 / HI 4.6: reviews are blind and fresh-context | (a) | marked superseded | §8 |
| AM3-13 | HI 4.6 / timeline §1.7: reviews report only breaking faults | (a) | marked superseded | §8 |
| AM3-14 | SP L51-55, L1583-1585: what a review of a change names | (a) | marked superseded | §8 |
| AM3-15 | ED L325-329, L567-570: verdict rules | (a) | marked superseded | §8 |
| AM3-16 | ED L336-349: three buckets | (a) | marked superseded | §8 |
| AM3-17 | ED L335, L354-355: severity set by the judge | (a) | marked superseded | §8 |
| AM3-18 | §14 row "False done claims": mitigation "blind fresh-context review; live checks" | (a) | mitigation now tests, clippy `-D warnings`, landing check and live checks; status says the mitigation without review is not measured | §14 |
| AM3-19 | §14 row "Reviews and repairs eat the cap": mitigation "one blind review; creep-gate" | (a) | mitigation now "no review sessions; creep-gate stays installed" | §14 |
| AM3-20 | KR K8 (HE `kit-unit`: "on trial, run only in its tests; not in this project") | the build kit placed 2026-12-05 (`docs\plan\staged\build-kit\merge-note.md` §1, §11) | states the placement and that `tools\landing-check.mjs` is new code not yet run on cargo | §9 |
| AM3-21 | HK L51 / KR K2 (limit line): "Unenforced here: fanout-gate is not installed (C6)" | build kit placed 2026-12-05; `docs\harness\LIVE-CHECK-BUILD-KIT.md` check A | now enforced by `fanout-gate.mjs`: record-id basis, meter in an earlier message, cap from the caller's state file | §5 |
| AM3-22 | HK L67 / KR K10 (counting tokens): "fanout-gate not installed" | same | says fanout-gate is installed and checks the cap only against sessions named in the caller's state file; nothing else counts tokens | §5 |
| AM3-23 | HK L35 (lean helpers): "Here only `lean-read` is installed" | same | `lean-build` and `lean-run` installed too (C14 row not edited) | §3 |
| AM3-24 | §14 row "Review started in the same message as the meter reading": "gate not installed, C6" | same | gate installed and shown refusing live | §14 |
| AM3-25 | Open decision C4: "`fanout-gate.mjs` not installed (C6)" | same; the user's "Yes, all three" | installed 2026-12-05 with the build kit | §16 |
| AM3-26 | Open decision C6: fanout-gate "not installed; limit line, cap and meter stay written rules" | same; the user's "Yes, all three" | installed and live; it enforces the limit line, meter and cap | §16 |

Not changed, and why: §11 (effort) has no row that depends on a review, so it is unchanged; rules of §6, §7 and §9 that mention a reviewer or a review verdict (a reviewer's brief written by the planner side; keep-or-destroy "until its deliverable's review has passed"; "ready to land ... review verdict names the version read") were outside the brief's list and are covered only by decision 10's general supersession; the ENFORCEMENT-MATRIX rows for review rules were not edited.

DONE 2026-12-05 (Amendment 3)
