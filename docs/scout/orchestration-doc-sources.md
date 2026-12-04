# Orchestration document: where it lives in both source projects

Scout report for the verbatim import into `My Driver`. Read-only: nothing in either source project was changed, copied or committed; this is the only file written in `My Driver`. Collected 2026-12-04T19:22:19Z (all hashes below are of the bytes on disk at that moment; re-hash at import time, see section 8).

## 0. Result in six lines

1. **EMS Workshop 1 = `C:\Users\User\Documents\projects\EMS_workshop1`** (the FixFlow repo; the only candidate found, section 1). No blocker.
2. **Canonical in `harness-engineering`: `C:\Users\User\Documents\projects\harness-engineering\harness-kit\ORCHESTRATION.md`** (131 lines, branch `bilal/build`, last commit b47b09a5, 2026-12-04). It is the one `CLAUDE.md` points to. It has its own short-rules companion `harness-kit\RULES.md` and its model/effort table lives as data in `.claude\hooks\tier-routes.json`.
3. **Canonical in EMS Workshop 1: `C:\Users\User\Documents\projects\EMS_workshop1\docs\ORCHESTRATION-DESIGN-2026-10.md`** (825 lines, v3 of 2026-10-31, plan branch `docs/orchestration-design-2026-10`, not on `main`). Its operative amendments are `docs\program\SHIP-PLAN-2026-11.md` section 0 (lines 24-116) and section 7 (lines 1561-2354). The skill `.claude\skills\fixflow-orchestration\SKILL.md` is a derived digest of it, not the document.
4. The two documents are different genres and different ages. EMS is a 825-line design of one program (FixFlow ship-to-client). `harness-engineering` is a 131-line rule sheet with evidence marks, derived from measurements. Only the model/effort tier guide is shared: `tier-routes.json` names EMS design section 3 as its source.
5. Ten conflicts between them (section 5.3), the biggest being the role of Fable, the review policy, and the shell timeout. **Per the user's clarification (relayed 2026-12-05): `harness-engineering` is the single source of truth for rules in My Driver and is authoritative wherever the two conflict; from EMS Workshop 1 only the orchestration document itself is to be taken, none of its other rules, hooks or guards.** Section 5.3 states the authoritative side for each conflict.
6. Hooks that enforce the document exist only in `harness-engineering` (section 6.1). EMS has no `settings.json` and no hooks; its only mechanical routing is the `model:` and `effort:` pinned in 12 agent files, listed in 6.2 as **informational only, not to be ported**.

## 1. Locating "EMS Workshop 1"

Searched (case-insensitive, depth 3, folders named like `EMS Workshop 1`, `EMS-Workshop-1`, `ems_workshop_1`, `EMS Workshop1`, `EMS_Workshop_1`, plus anything containing `ems` under `projects`): `C:\Users\User\OneDrive\Documents`, `C:\Users\User\Documents`, `C:\Users\User\Documents\projects`, `C:\rust-work`, `C:\Users\User\Downloads`.

| Candidate | Folder last modified | Contains live source? |
|---|---|---|
| `C:\Users\User\Documents\projects\EMS_workshop1` | 2026-11-14 16:07 (its `.git` was touched 2026-12-05 00:13, i.e. in use) | **Yes**: `backend\` (FastAPI), `src\` (React web), `technician-app\` (Expo), `ops\`, `tests\`, `.github\`, `docs\`; 1,366 tracked files |

It is the only match. The name is `EMS_workshop1`, not one of the listed variants, so the identification rests on: (a) the orchestration design document itself names it (Appendix A line 641 `C:/Users/User/Documents/projects/EMS_workshop1/backend`, and the CONTEXT block line 367 `Repo C:\Users\User\Documents\projects\EMS_workshop1`); (b) its `CLAUDE.md` says the project is "FixFlow", a workshop management system for a home-appliance repair shop; (c) `harness-engineering\CLAUDE.md` says that repo "was separated from the FixFlow product repository in November 2026". The live `main` code is in the worktree `C:UsersUserDocumentsprojectsEMS_workshop1.claudeworktreescoord-main` (detached HEAD 8c0c74c7 = `main`, 2026-11-14, clean); the primary folder is checked out on the plan branch instead. The orchestration design and the ship plan are **not** in `coord-main` (they are not on `main`); only the skill copy (identical hash) and `CLAUDE.md` are. Confidence high; if the owner means some other project, nothing else matching was found.

Git state at collection:

| | harness-engineering | EMS_workshop1 |
|---|---|---|
| Checked out | branch `bilal/build`, HEAD 131a78c6 | branch `docs/orchestration-design-2026-10` (the "plan branch", PR #182), HEAD 903787e3 |
| Working tree | **dirty**: modified `CLAUDE.md`, `.claude/settings.json`, `.claude/hooks/tier-routes.json`, `fanout-gate.mjs`, `window-ceiling.mjs`, `hypothesis-gate.mjs`, `migration-gate.mjs`, `research-tree/build/ENFORCEMENT-TABLE.md` and others; untracked `floor-gate.mjs`, `unit-gate.mjs`, `design-gate.mjs`, `design-skills.json`, `builds.json`. **`harness-kit/ORCHESTRATION.md` itself is clean** | untracked `docs/program/*` research files only; **the orchestration files are clean** |
| Other branches | `main` holds an **older** `harness-kit/ORCHESTRATION.md` (blob 5e67a760, from commit 6734eb3f, 2026-11-25); the current text (blob ca14a9f5) exists only on `bilal/build` | `main` holds `SKILL.md` identical to this checkout (blob 9eca2c1); **`main` does not hold the design doc or the SHIP-PLAN** (both live on the plan branch) |

So: import the design document and ship plan from the `docs/orchestration-design-2026-10` checkout, and the kit document from `bilal/build`, not from `main`.

## 2. Which file is canonical, and why

### harness-engineering: `harness-kit/ORCHESTRATION.md` (canonical)

- `CLAUDE.md` "Where things are" names it: "`ORCHESTRATION.md` (the rules for a session that starts helpers, each with its standing and record)". `CLAUDE.md` rule 5 ends "A planned multi-session build follows its orchestration document (r57-0034)".
- Newest: last commit b47b09a5 on 2026-12-04; file modified 2026-12-04 14:48.
- `harness-kit/RULES.md` ("Detail: `<clone>/harness-kit/ORCHESTRATION.md`") and `harness-kit/README.md` point to it. (The hooks `plan-gate.mjs`, `record-guard.mjs` and `window-ceiling.mjs` cite `research-tree/ORCHESTRATION.md`, the other file of that name.)
- It says what the user asked for: which model per kind of job (section 1), how helpers are run (sections 2-7), effort (section 8).

NOT canonical (copies, snapshots, drafts, summaries, other projects), all hashed in section 3.3:

| File | Why not canonical |
|---|---|
| `handover/context-tree-build-2026-12-02/02-orchestration/ORCHESTRATION.md` and `.../06-kit-v1/harness-kit/ORCHESTRATION.md` | identical to each other (ee842eef...); a 2026-12-02 snapshot, 130 lines, lacks the one bullet in section 5 that b47b09a5 added ("The session that finishes work records its results ... `No record: <reason>`") |
| `docs/ORCHESTRATION-DESIGN-2026-10.md` | byte-identical copy of the EMS design (same SHA-256); archived FixFlow material |
| `.claude/skills/fixflow-orchestration/*` | byte-identical copy of EMS's skill; `.claude/settings.json` sets `"fixflow-orchestration": "off"` and denies every `fixflow-*` agent in this repo's sessions (r57-0036) |
| `research-tree/ORCHESTRATION.md` | not a general rule sheet: the plan of one build (task r57-0517, written 2026-11-19, 428 lines). It is *referenced* by the canonical doc (section 7 cites its "section 13" twice) and read as data by `plan-gate.mjs` and `window-ceiling.mjs`, so it is a companion, but parts are superseded (e.g. its hand-over figure "W* about 129 K" was replaced by the measured 247-273 K in the canonical doc section 5) |
| `docs/program/evidence/harness-v2-design/read/orchestration-doc.md`, `.../harness-method-status-2026-11-18/orchestration-design-status.md`, `.../harness-compile/data/metrics/block-orchestration.md`, `docs/program/harness-kit-2026-11-25/in/coverage-rule-orchestration.md` | summaries, status notes and measurement inputs about the EMS design; archived evidence (`CLAUDE.md` rule 1: do not edit) |
| `case-studies/clinic/docs/agentic-coding/orchestration.md` | belongs to a different project (the clinic case study) |
| `research-tree/build/orchestration-page.html` | a rendered page for the owner, not the document |

### EMS_workshop1: `docs/ORCHESTRATION-DESIGN-2026-10.md` (canonical)

- Titled "Orchestration design" ("v2" in the title line, "Status: v3" on line 9). Last commit b728ff58 (2026-11-13), which only added an "Appendix A superseded for phase work" note and `FIXFLOW_ENVIRONMENT=test` to the recipe; no other edit since the v3 commit 53f3a5c0 (2026-10-31).
- Cited as "the method" by the ship plan (`SHIP-PLAN-2026-11.md` line 16), as the authority by the skill (`SKILL.md` lines 6-12), by `.claude/skills/README.md`, and as the source by `harness-engineering`'s `tier-routes.json`.
- **EMS `CLAUDE.md` does not mention orchestration at all** (grep: no match), so there is no pointer from it.
- Operative amendments that **outrank the design where they differ**: `docs/program/SHIP-PLAN-2026-11.md` section 0 ("How to read and run this plan", lines 24-116; routing, resume, gates, merge-is-not-deploy, standing rules 1-7) and section 7 ("Parallel execution (v9 amendment, 2026-11-13)", lines 1561-2354; coordinator/lane/reviewer roles). Section 0 itself says "§7 wins where it and §0 differ".

NOT canonical:

| File | Why not |
|---|---|
| `.claude/skills/fixflow-orchestration/SKILL.md` and its 3 `references/` files | a digest for the main session, written 2026-11-04 against plan v8, revised 2026-11-13 (#185). The three `references/` files carry headers stating they are verbatim `sed` copies (2026-11-04, from plan-branch commit 3415b5e) of design lines 388-524 (5.2), 363-386 (5.1) and 198-252 (4.3); `context-block.md` also has a FixFlow-authored section after the copied block. The SKILL's section 1.8 itself lists text of the design as stale, and the SKILL still says the main session never implements, which SHIP-PLAN section 7.1 reverses for lane sessions. Treat as derived and partly stale |
| `.claude/worktrees/*/.claude/skills/fixflow-orchestration/SKILL.md` (11 copies) | byte-identical duplicates (SHA-256 41466e8b...) inside review/lane worktrees; the design doc has no worktree copies |
| `docs/program/HARNESS-REVIEW-2026-11-01.md`, `G1-`/`G2-` gate records, `W0-results.md`, `OWNER-VIEW.md` | reviews, gate outputs and run state of the program, not the method |
| `docs/program/HARNESS-*-DESIGN`, `TOKEN-BOTTLENECK`, `GRAPH-*`, `AFTER-COMPACTION` etc. (untracked) | research that became `harness-engineering`; not orchestration rules |

## 3. File inventory

Conventions: path = absolute (or relative to the named project root in tables); bytes and lines measured on the working-tree file; "lines" counts LF characters; hashes SHA-256 hex of the file bytes; times UTC; "Last commit" = `git log -1` for the path in the checked-out branch.

### 3.1 harness-engineering (`C:\Users\User\Documents\projects\harness-engineering`)

#### 3.1.1 The document

#### `harness-kit/ORCHESTRATION.md`

- Absolute path: `C:\Users\User\Documents\projects\harness-engineering\harness-kit\ORCHESTRATION.md`
- Bytes: 12274; lines: 131 (count of LF characters, as `wc -l`)
- SHA-256: `61703eb0b2e989fdd9f4b8aadea86b691c88b44a61f3795eed3f63ce3b21809c`
- Last modified (filesystem, UTC): 2026-12-04T09:48:28.159Z
- Last git commit touching it: b47b09a5 2026-12-04 Library L02: the record check on commits, sharing its rule with the coverage measure
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 10 headings):

```text
1: # Orchestration guide: for a session about to start helpers
10: ## 1. The kind of job decides the model
39: ## 2. How many at once
49: ## 3. A limit for every helper, a cap for the job, the meter before each wave
71: ## 4. What a brief holds
81: ## 5. Your own window and when to hand over
92: ## 6. Tests and reviews
101: ## 7. Waiting and caches
111: ## 8. Effort
120: ## Mistakes that cost tokens here
```


Cross-branch note: the `main` branch holds an older version of this file (git blob 5e67a760b1fceb3583a195919b4d12a1c4bbbd07; `bilal/build` and the working tree hold blob ca14a9f51e7a20fddb0e13e1b63e464bba7773c7).

#### 3.1.2 Companions it pulls in or that implement it (read in full by the importer if "whole system" is wanted)

Documents:

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `harness-kit/RULES.md` | 5995 | 36 | `c4bf763a244752006a906fd36814d98927d2114efe6c24b0e7d3c97767ca99c2` | 2026-11-25T19:59:41Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `research-tree/ORCHESTRATION.md` | 59380 | 428 | `acfa9a36a0df8d55b308f2fc2d96dd56fca379481eca72b58b05115ea7708a41` | 2026-11-19T16:40:31Z | 6a391755 2026-11-19 Review fixes: record guard, commit check and plan gate version 2 | clean |
| `CLAUDE.md` | 10111 | 119 | `fe68c37be3085101f8bb5cf0170b02b8427d99ec95d0f2bc29672019516b9de5` | 2026-12-01T19:22:43Z | 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates | MODIFIED vs HEAD (uncommitted) |
| `harness-kit/README.md` | 27672 | 304 | `9aa656539ebeb4ef74a941008376b0517e1ca878f8010919474ea028b1e8abca` | 2026-11-25T19:59:09Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `harness-kit/RESULTS.md` | 8116 | 93 | `309425335006e14ccda0546dbd887ef4e9b619b7d30914f1f8e820004b4de5c4` | 2026-11-25T17:05:52Z | b2fd9454 2026-11-25 Harness kit: set-up for another machine, how to use it, the orchestration rules and the results | clean |
| `harness-kit/parallel/DECISION-RULE-v2.md` | 12518 | 152 | `0099dc605f3b2a19c0638b8a2c8eb9e1e6377cf3258fb3f053281bef1ae8c4f3` | 2026-11-25T17:27:36Z | ac9e02c7 2026-11-25 Harness kit: the parallel work and its speed-ups | clean |
| `research-tree/build/ENFORCEMENT-TABLE.md` | 41664 | 228 | `4fc1d44d29fdf44dae4e7714534f694052929262e42bdfcf96503ed6e0b70ea5` | 2026-12-02T08:50:38Z | 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates | MODIFIED vs HEAD (uncommitted) |
| `library/README.md` | 24822 | 244 | `7e0fc0ae48927df12c4aed6478c33c7b3a5e6360ea3b5c64661cb21072a56577` | 2026-12-04T10:34:30Z | 48c7b851 2026-12-04 Library fix G (part 2): README notes of F, the measure after, the owner's page, the audit and measure files, hand-back | clean |


Data and agent definitions (model/effort routing as data; the document cites `tier-routes.json` as its source):

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/hooks/tier-routes.json` | 3063 | 21 | `7c157cc115837e2c08aa0af10d38d401d8bf849ddbb3889b3f2f39a587c3d615` | 2026-12-01T15:11:37Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | MODIFIED vs HEAD (uncommitted) |
| `harness-kit/basis.json` | 6600 | 110 | `52157e9ed1386d2e34c9f4d6ff603c5a953da24a3523f8f04c8ee3b32f43e829` | 2026-11-25T17:55:19Z | 348ef7ef 2026-11-25 Harness kit: kit mode for the five hooks, a start hook, the parallel commands for any repository | clean |
| `.claude/agents/lean-analyse.md` | 402 | 8 | `6452d5b77de7d2b434ecb9a2a90d548c45b7c5f5ec1c17938ade2ef49e53598d` | 2026-11-23T21:00:37Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-build.md` | 418 | 8 | `1c4e235f8faa864c9bd362de86adcfa645e2e978f583456cefea0ce960a86f9e` | 2026-11-23T21:00:54Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-collect.md` | 504 | 8 | `6bd377ca59810e104b23361ab35a7476c4bfcf63018553a9979227523e173782` | 2026-11-23T21:00:36Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-extract.md` | 428 | 8 | `375eab485ef109e7a1b1e54d64afb9aa757de5372a6d9b4e852b4718888d2a20` | 2026-11-23T21:00:36Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-locate.md` | 440 | 8 | `8ed530b75bb4858787eb2e022e9169a42fe84e615c44d0ba1b4fd6f80206fe56` | 2026-11-23T21:00:36Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-read.md` | 464 | 8 | `421efb09600a5265b98eb7d66d312e867855dc841a57beab00b327b9d164e7dd` | 2026-11-23T21:00:36Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-refute.md` | 442 | 8 | `d3a2ba75fc6b5571767788fa5129799d0095368cfc7b353418462d4d9146b75e` | 2026-11-23T21:00:37Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/agents/lean-run.md` | 435 | 8 | `4cce2da4168a5b6959ddfba31b3347f68ea59c240a065f29843af1996fb74024` | 2026-11-23T21:00:36Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |
| `.claude/hooks/README.md` | 353 | 3 | `e557264d1d3eabe31c28bcf438d6ed3aa7e66048d86f0c55690970550394dca2` | 2026-11-23T21:00:37Z | 51bacdfe 2026-11-24 Top sessions 9 and 9b: the token step, the research read and the plan for the owner's track | clean |


Dirty-file note: `CLAUDE.md`, `.claude/hooks/tier-routes.json` and `research-tree/build/ENFORCEMENT-TABLE.md` differ from HEAD. HEAD hashes (SHA-256): `CLAUDE.md` f95e71e4b01739c4b2fbe419a52e16fe398bc57748f63ac47d47b5b36f198a29; `tier-routes.json` d6ba5ff863b670a6d9cd7c8cdaee8b5bedbed78ce008f4737a39ae2b8d12a9f2; `ENFORCEMENT-TABLE.md` 0138c795e88925bc013377275e657d08660731c787cde4f34d264d5623e0f9b7. The `CLAUDE.md` change (+4/-2 lines) adds a 2026-12-02 teaching-material exception to rules 3 and 9; the `tier-routes.json` change lets kind `analyse` run on Fable as well as Opus (2026-12-01). Both working-tree versions are byte-identical to the 2026-12-02 handover snapshot's copies. The orchestration document was **not** updated for either change (see contradiction C8).

Heading outlines of the companions that are rule documents:

#### `harness-kit/RULES.md`

- Absolute path: `C:\Users\User\Documents\projects\harness-engineering\harness-kit\RULES.md`
- Bytes: 5995; lines: 36 (count of LF characters, as `wc -l`)
- SHA-256: `c4bf763a244752006a906fd36814d98927d2114efe6c24b0e7d3c97767ca99c2`
- Last modified (filesystem, UTC): 2026-11-25T19:59:41.520Z
- Last git commit touching it: 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 4 headings):

```text
1: # Harness kit: rules for this session
7: ## What the hooks refuse, and how to pass
17: ## Parallel work: the commands
23: ## What no hook sees
```


#### `research-tree/ORCHESTRATION.md`

- Absolute path: `C:\Users\User\Documents\projects\harness-engineering\research-tree\ORCHESTRATION.md`
- Bytes: 59380; lines: 428 (count of LF characters, as `wc -l`)
- SHA-256: `acfa9a36a0df8d55b308f2fc2d96dd56fca379481eca72b58b05115ea7708a41`
- Last modified (filesystem, UTC): 2026-11-19T16:40:31.833Z
- Last git commit touching it: 6a391755 2026-11-19 Review fixes: record guard, commit check and plan gate version 2
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 15 headings):

```text
1: # ORCHESTRATION: the build's tree, planned before it starts (task r57-0517)
13: ## 0. The answer
45: ## 1. Inputs and marks
78: ## 2. The tree
145: ## 3. One row per node
185: ## 4. The build's tokens and the two weekly windows
240: ## 5. Hand-over points
274: ## 6. Widths per level (version 2, r57-0414: run at the smallest)
298: ## 7. Testing policy (r57-0417 folded in, recomputed at S = 264 s)
324: ## 8. Countermeasures for the failure modes of `check/F-failure-modes.md`
344: ## 9. Preconditions before the first unit
358: ## 10. What changed in BUILD-PLAN.md
376: ## 11. Not known
394: ## 12. Review (r57-0004)
410: ## 13. After the owner's go (2026-11-19, evening)
```


#### `CLAUDE.md`

- Absolute path: `C:\Users\User\Documents\projects\harness-engineering\CLAUDE.md`
- Bytes: 10111; lines: 119 (count of LF characters, as `wc -l`)
- SHA-256: `fe68c37be3085101f8bb5cf0170b02b8427d99ec95d0f2bc29672019516b9de5`
- Last modified (filesystem, UTC): 2026-12-01T19:22:43.489Z
- Last git commit touching it: 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates
- Working-tree state: MODIFIED vs HEAD (uncommitted)
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 6 headings):

```text
1: # CLAUDE.md: harness engineering
7: ## What every piece of work is judged by
13: ## Rules
71: ## Where things are
96: ## Branches and owners (2026-11-25; r58-0005, r58-0008, r58-0009)
113: ## This machine
```


Quirk the importer must not "fix": `CLAUDE.md` numbers two different rules "8" (lines 38 and 46; the second is the creep-gate rule restated with record ids r57-0063/r57-0062, the first adds the 2026-11-24 UI/UX deliverable-first clause). Import verbatim.

#### `harness-kit/README.md`

- Absolute path: `C:\Users\User\Documents\projects\harness-engineering\harness-kit\README.md`
- Bytes: 27672; lines: 304 (count of LF characters, as `wc -l`)
- SHA-256: `9aa656539ebeb4ef74a941008376b0517e1ca878f8010919474ea028b1e8abca`
- Last modified (filesystem, UTC): 2026-11-25T19:59:09.281Z
- Last git commit touching it: 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 15 headings):

```text
1: # Harness kit
9: ## Set-up
11: ### What your machine needs
22: ### For the clone itself
51: ### For a repository of your own (Python, Postgres, pytest or anything else)
76: ### The clean-clone check
94: ## What holds your sessions after set-up
146: ### Day to day
153: ## The speed-ups and how to get each
215: ## On trial: see for yourself
233: ## Designed, not built
246: ## What is proven and what is not
259: ## macOS
277: ## What does not carry to another machine
285: ## Where everything is
```


#### 3.1.3 Stale copies, snapshots, summaries, other projects: NOT canonical

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `handover/context-tree-build-2026-12-02/02-orchestration/ORCHESTRATION.md` | 11723 | 130 | `ee842eef622368e59b8bfed0040e1305ae83abc21aea4ec0d5ceb6f21fed7001` | 2026-12-02T13:16:52Z | 5ef29f36 2026-12-02 Hand-over folder for the session tree build, for the teammate | clean |
| `handover/context-tree-build-2026-12-02/06-kit-v1/harness-kit/ORCHESTRATION.md` | 11723 | 130 | `ee842eef622368e59b8bfed0040e1305ae83abc21aea4ec0d5ceb6f21fed7001` | 2026-11-25T19:59:47Z | 5ef29f36 2026-12-02 Hand-over folder for the session tree build, for the teammate | clean |
| `handover/context-tree-build-2026-12-02/02-orchestration/CLAUDE.md` | 10111 | 119 | `fe68c37be3085101f8bb5cf0170b02b8427d99ec95d0f2bc29672019516b9de5` | 2026-12-02T13:16:52Z | 5ef29f36 2026-12-02 Hand-over folder for the session tree build, for the teammate | clean |
| `handover/context-tree-build-2026-12-02/02-orchestration/tier-routes.json` | 3063 | 21 | `7c157cc115837e2c08aa0af10d38d401d8bf849ddbb3889b3f2f39a587c3d615` | 2026-12-02T13:16:52Z | 5ef29f36 2026-12-02 Hand-over folder for the session tree build, for the teammate | clean |
| `docs/ORCHESTRATION-DESIGN-2026-10.md` | 81710 | 825 | `3b141affc5ca7ecd277df6c622ba5c63e5f5667fdcfc78b28bf3de640ab97c59` | 2026-11-15T11:16:32Z | b354bde1 2026-11-13 docs(program): P1 merged as 87bbe88 - board, owner page, review verdicts and the resume-trial evidence | clean |
| `.claude/skills/fixflow-orchestration/SKILL.md` | 29443 | 371 | `41466e8b73b5193c627af90f361873771604f1b36af7f3393396ad8cc4ccbb5d` | 2026-11-15T11:16:32Z | 53ef51e5 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/context-block.md` | 4459 | 46 | `e9dfa7b4a97a009f674638bb020874b6492f29cdabe9804acc3a109e8f6f1788` | 2026-11-15T11:16:32Z | 53ef51e5 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/output-schemas.md` | 10062 | 139 | `6b3b1c438529734f9482b01367574f4df0b33c21b7bbf63be9f01061f8749e3a` | 2026-11-15T11:16:32Z | 53ef51e5 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/w1-script-skeleton.md` | 4178 | 57 | `399c6d79b4c1ae9c95ed87d4e82bba05e8b57fc088e0e238aaadfb3dfd938ba1` | 2026-11-15T11:16:32Z | 53ef51e5 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `docs/program/evidence/harness-v2-design/read/orchestration-doc.md` | 8798 | 49 | `b056ee48ab2becef7b7f1c1afb3f133d4c85d51496d7153b20b8864a5ec629cd` | 2026-11-15T11:16:30Z | 5e503b0b 2026-11-15 Preserve harness research, branch evidence, and training snapshot | clean |
| `docs/program/evidence/harness-method-status-2026-11-18/orchestration-design-status.md` | 18759 | 121 | `adc0390d40d6171171588b5bc95ab236f810487e96ad209846ca1411d887e9c1` | 2026-11-17T20:04:34Z | 35704c95 2026-11-18 Harness method status: four extractions, saved before anything is rebuilt | clean |
| `docs/program/evidence/harness-compile/data/metrics/block-orchestration.md` | 31172 | 348 | `4011e0ab47b75774b14cb8951f0799cbaf613385db79377fa1236a453d146138` | 2026-11-15T11:16:29Z | 5e503b0b 2026-11-15 Preserve harness research, branch evidence, and training snapshot | clean |
| `docs/program/harness-kit-2026-11-25/in/coverage-rule-orchestration.md` | 25563 | 131 | `d3df7aac4e6fa2da8f475d5d43f044417c447443db3b6893f663255afcf0cd7b` | 2026-11-25T17:42:57Z | 9b348436 2026-11-25 Harness kit: the coverage table as things stand, and the plan to close it | clean |
| `case-studies/clinic/docs/agentic-coding/orchestration.md` | 9542 | 77 | `5efa1d6a1027a883bddcdaae284e89a86ba51c4dac3fc3582f947cced9e83001` | 2026-11-15T11:23:57Z | 5e503b0b 2026-11-15 Preserve harness research, branch evidence, and training snapshot | clean |
| `research-tree/build/orchestration-page.html` | 41084 | 328 | `d44ef8aa4dbf888e35c66dcc7501d14a8c0c2ecf908e272babc1d808c896029f` | 2026-11-19T13:15:06Z | 372d5b97 2026-11-19 Build start: hooks, plan gate, orchestration plan, measurements | clean |


Identity facts (equal hashes): `docs/ORCHESTRATION-DESIGN-2026-10.md` here = the EMS design (SHA-256 3b141affc5ca...). `.claude/skills/fixflow-orchestration/SKILL.md` here = EMS's (41466e8b73b5...). The two handover `ORCHESTRATION.md` copies are identical to each other and differ from the canonical file by exactly the one bullet at its line 89. The handover `CLAUDE.md` and `tier-routes.json` equal the uncommitted working-tree versions, not HEAD.

### 3.2 EMS_workshop1 (`C:\Users\User\Documents\projects\EMS_workshop1`)

#### 3.2.1 The document

#### `docs/ORCHESTRATION-DESIGN-2026-10.md`

- Absolute path: `C:\Users\User\Documents\projects\EMS_workshop1\docs\ORCHESTRATION-DESIGN-2026-10.md`
- Bytes: 81710; lines: 825 (count of LF characters, as `wc -l`)
- SHA-256: `3b141affc5ca7ecd277df6c622ba5c63e5f5667fdcfc78b28bf3de640ab97c59`
- Last modified (filesystem, UTC): 2026-11-13T10:04:16.993Z
- Last git commit touching it: b728ff58 2026-11-13 docs(program): P1 merged as 87bbe88 - board, owner page, review verdicts and the resume-trial evidence
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 29 headings):

```text
1: # Orchestration design — the ship-to-client program (v2, 2026-10-31)
23: ## 1. Ground truth the design is built on (verified 2026-10-31)
40: ## 2. The questions the program must answer
53: ### 2.1 Hypotheses for Q1 (v2 — consolidated; status set by the orchestrator)
86: ## 3. Tier guide for this repository
103: ## 4. The orchestration
119: ### 4.0 W0 — owner pre-flight (before any agent spends a token)
160: ### 4.1 Fable inline pre-flight (no agents)
174: ### 4.2 W1 — `fixflow-discover`
198: ### 4.3 W1 script contract
254: ### 4.4 G1 — the first Fable gate
287: ### 4.5 W2 — `fixflow-deep-dive`
313: ### 4.6 Verification policy
343: ### 4.7 G2 — the second Fable gate
361: ## 5. Shared contracts every brief uses
363: ### 5.1 The CONTEXT block (prepended verbatim to every subagent prompt)
388: ### 5.2 Output schemas (JSON Schema; object root, required ⊆ properties)
526: ### 5.3 Briefing and reading rules
549: ## 6. Why this shape and not a fixed pipeline
574: ## 7. Cost envelope (order of magnitude, before skills)
591: ## 8. Harness and machine constraints the scripts must respect
630: ### Appendix A — backend gates recipe (S-07b, Git Bash; pass the script inline, never a mounted `.sh`)
675: ### Appendix B — fixed read-only query set for a restored dump (S-07b, run with `psql` inside the Appendix C container)
695: ### Appendix C — restore stack for a prod dump (S-07b; separate from the test DB; Postgres 17)
722: ## 9. Skills that would make these agents materially better (for the owner to source)
750: ## 10. Deliberately not in this document
762: ## 11. Change log
764: ### v3 (2026-10-31) — after the second external review
817: ### v2 (2026-10-31) — after three Opus critics and the first external review
```


#### 3.2.2 Operative amendments (the ship plan; one 358 KB file, orchestration content is sections 0 and 7)

#### `docs/program/SHIP-PLAN-2026-11.md`

- Absolute path: `C:\Users\User\Documents\projects\EMS_workshop1\docs\program\SHIP-PLAN-2026-11.md`
- Bytes: 358496; lines: 2354 (count of LF characters, as `wc -l`)
- SHA-256: `99a5c6f87e92221b51000bc4e05647aa80c3e9798cedec7a7ef0c9d18160dc77`
- Last modified (filesystem, UTC): 2026-11-14T21:30:14.581Z
- Last git commit touching it: 903787e3 2026-11-15 docs(program): ruling C107 - PR 203 is merge-ready and keeps the plan's order; the runbook follow-up starts now [skip ci]
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 70 headings):

```text
1: # FixFlow ship plan — phases sized to one session each (v9, 2026-11-13: v8 + §7 parallel lanes)
24: ## 0. How to read and run this plan
117: ## 1. Milestones against the five goals
128: ## 2. Dependency order
168: ## 3. Phase checklist
219: ## P0a — Owner pre-flight (owner session, today)
295: ## P0b — Procurement: domain, box or VPS, ISP, UPS (owner-run, dated)
317: ## P1 — Backend first-boot gate, PIN policy, origin marker, deep-health exposure, legacy verifier (backend; one PR; migration-free)
384: ## P2a — Offline engine honesty (mobile code; one PR; no build)
421: ## P2b-1 — Drain tooling and fleet profile (mobile code; one PR; no build)
458: ## P2b-2 — Drain audit script (backend code; one PR; migration-free)
481: ## P2c — Fleet APK v1: build, signature, install proof (EAS + one spare phone; both K branches)
499: ## P3a — Self-host repository changes (code; one PR; migration-free)
584: ## P3b — Host ready, restore, PIN rotation (owner session at the host: VPS by default, HR-A3)
615: ## P3c — Pre-cutover verification (owner session + session; route stays closed)
658: ## P12a — Web payment idempotency fix (web; one small PR; before P4a)
669: ## P4a (×n until passed) — Pilot drain (operations; one session; one phone)
712: ## P4b (×n) — Fleet drain, one session per workshop visit
725: ## P4c — Window close, ceilings, re-seed, deploy train (owner + session; one session)
749: ## P4r (×n) — Late re-open, one session per late phone
767: ## P5-spike — Commercial background-location SDK spike (spare phone; debug build; one session) — or "declined" in §4
787: ## P5a — Geofence and sampler fixes (mobile code; one PR) + compile gate
837: ## P5b-1 — Permissions, OEM onboarding, remaining patches, typed-id login (mobile code; one PR)
856: ## P5b-2 — Shift reminder, boundary rules, APK-side fields (mobile code; one PR) + v2 build
878: ## P5c — Pilot validation of v2 (pilot phone; one session)
897: ## P5d-1a (×n) — Fleet install of v2, one session per workshop visit
908: ## P5d-1b (×n) — Per-OEM protocol runs (one session per one or two OEMs, within T0 + 48 h)
916: ## P5d-2 — 48 h review (one session, at T0 + 48 h with every OEM row present)
931: ## P6a — Attendance truth, migration-free (backend + small web; one PR)
958: ## P6b-1 — Attendance migration: late flags, adjustments, payroll version and regeneration (backend; one PR; one migration)
979: ## P6b-2 — Heartbeat index, sampler-health read, dispatcher guard, audit script (backend; one PR; one migration)
992: ## P7a — Authorization model and money guards (backend; one PR; migration-free)
1025: ## P7b-1 — Login, lock and session hardening (backend + web login; one PR)
1045: ## P7b-2 — Ops console, media, web dependencies, Cloudflare rules (ops-server + backend + web; one PR)
1057: ## P8a — Money integrity 1 (backend; one PR; one migration)
1072: ## P8b — Money integrity 2 (backend; one PR; one migration)
1099: ## P9-0a — Week-export script (backend; one small PR; no deploy needed)
1112: ## P9-0b — Odoo and books rehearsal (owner + accountant session; the decide-before-build gate)
1138: ## P9a-1 — Accounting slice 1: posting tables, triggers, decision API (backend; one PR; one migration)
1158: ## P9a-2 — Accounting slice 2: stager (backend; one PR)
1170: ## P9b — Approval and reconciliation UI (web + backend read API; one PR)
1181: ## P10a — CSV export, transport seam, exports page (backend + web; one PR)
1194: ## P10b — Odoo import rehearsal (owner session)
1202: ## P11 — JSON-2 push adapter (optional; Custom plan only)
1210: ## P12 — Web manager defects (web; one PR)
1219: ## P13a — DB role split (backend + ops; one PR; one migration)
1227: ## P13b — Backup encryption, put-only token, retention, first drill (backend + ops; one PR + owner steps)
1237: ## P13c — Monitoring upgrade, node:22 images, lock file (ops; one PR) — then P13d as a second PR
1251: ## P13e — Primary host move: VPS → home box (owner session; runbook R9) — skipped when W0-results records "no home box"
1266: ## P14-n — Expo SDK upgrade, one phase per major; P14-fleet (×n)
1285: ## 4. What the owner decides, and when it blocks
1323: ## 5. Register coverage
1363: ## 6. Adjudication record
1365: ### 6.1 The v1 critique (138 findings; `SHIP-PLAN-2026-11-critique.md`)
1380: ### 6.2 The v2 verification (141 findings; `SHIP-PLAN-2026-11-critique-2.md`)
1401: ### 6.3 The v3 verification (52 findings; `SHIP-PLAN-2026-11-critique-3.md`)
1431: ### 6.4 The v4 delta check (47 findings; `SHIP-PLAN-2026-11-critique-4.md`)
1459: ### 6.5 Rulings
1504: ### 6.6 The harness and architecture review (2026-11-01; `HARNESS-REVIEW-2026-11-01.md`)
1532: ### 6.7 The v7 final check (critique-5 part 2; 10 major, 12 minor, 1 note)
1561: ## 7. Parallel execution (v9 amendment, 2026-11-13)
1571: ### 7.1 Roles
1613: ### 7.2 Build-ahead
1676: ### 7.3 Lanes, file ownership and cross-lane contracts
1712: ### 7.4 The machine
1782: ### 7.5 New phases
1845: ### 7.6 Waves
1858: ### 7.7 Merging
1883: ### 7.8 Record of this amendment
1938: ### 7.9 Rulings and plan corrections from the first lane reports and binding reviews (2026-11-13)
```


Line ranges of interest: section 0 = lines 24-116 (standing rules 1-7 at lines 93-115); section 7 = lines 1561-2354 (7.1 Roles 1571, 7.3 Lanes 1676, 7.4 Machine 1712, 7.6 Waves 1845, 7.7 Merging 1858, 7.9 Rulings 1938). The rest of the file is the phase list (P0a-P14) and adjudication record, which is FixFlow program content.

#### 3.2.3 Derived digest (loaded by the main session; NOT the document)

#### `.claude/skills/fixflow-orchestration/SKILL.md`

- Absolute path: `C:\Users\User\Documents\projects\EMS_workshop1\.claude\skills\fixflow-orchestration\SKILL.md`
- Bytes: 29443; lines: 371 (count of LF characters, as `wc -l`)
- SHA-256: `41466e8b73b5193c627af90f361873771604f1b36af7f3393396ad8cc4ccbb5d`
- Last modified (filesystem, UTC): 2026-11-13T14:19:48.846Z
- Last git commit touching it: f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185)
- Working-tree state: clean
- Heading outline (headings only, in order; `line: heading`, fenced code skipped; 14 headings):

```text
6: # FixFlow orchestration (main session only)
16: ## 1. FixFlow facts
18: ### 1.1 The sources and their state
40: ### 1.2 Routing table (design §3 + plan §0)
55: ### 1.3 The agentType registry (what a workflow script may pass)
86: ### 1.4 Register ids: the W1 probes (design §4.2, lines 176-193)
111: ### 1.5 Register ids: the W2 analysts (design §4.5, lines 299-306; all return FINDINGS)
128: ### 1.6 Phases (the `## P..` headings of the plan)
145: ### 1.7 Constants the scripts and briefs use
161: ### 1.8 Source text that is stale or superseded (FixFlow's rule wins)
184: ## 2. Procedure (main session)
306: ## 3. Checks (read-only; what each proves)
323: ## 4. Forbidden actions (and the rule each comes from)
360: ## 5. References
```


| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/skills/fixflow-orchestration/SKILL.md` | 29443 | 371 | `41466e8b73b5193c627af90f361873771604f1b36af7f3393396ad8cc4ccbb5d` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/context-block.md` | 4459 | 46 | `e9dfa7b4a97a009f674638bb020874b6492f29cdabe9804acc3a109e8f6f1788` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/output-schemas.md` | 10062 | 139 | `6b3b1c438529734f9482b01367574f4df0b33c21b7bbf63be9f01061f8749e3a` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/skills/fixflow-orchestration/references/w1-script-skeleton.md` | 4178 | 57 | `399c6d79b4c1ae9c95ed87d4e82bba05e8b57fc088e0e238aaadfb3dfd938ba1` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |


#### 3.2.4 Related, not part of the document

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `docs/program/HARNESS-REVIEW-2026-11-01.md` | 31664 | 371 | `3b4d99efffeb67770f9603c3fe05876858466cfc9775ad9a5a939cde5b302912` | 2026-11-01T17:02:44Z | 3415b5eb 2026-11-01 docs(program): ship plan v8 — the v7 final check folded in (critique-5 part 2) | clean |
| `docs/program/OWNER-VIEW.md` | 23064 | 163 | `917214937b60fe0033652f4d31c692d64a672d372b4b87bb7c8445f22c69ed89` | 2026-11-14T21:30:15Z | 903787e3 2026-11-15 docs(program): ruling C107 - PR 203 is merge-ready and keeps the plan's order; the runbook follow-up starts now [skip ci] | clean |
| `docs/program/G1-discovery-gate-2026-11-01.md` | 9450 | 124 | `eb003d3e58413ac9cd55a25a0437fb870555f67935cafc86bc44d5fba72e223d` | 2026-10-31T20:31:21Z | 81c7a4f3 2026-11-01 docs(program): G1 discovery gate record | clean |
| `docs/program/G2-deep-dive-gate-2026-11-01.md` | 26519 | 311 | `da8d10b59134a12b5f8009614e29fb24f5b21b9d65daff58c11ee412d2dc3df1` | 2026-11-01T16:49:31Z | 4e01c823 2026-11-01 docs(program): ship plan v7 — the harness review's delta check folded in | clean |
| `docs/program/W0-results.md` | 123004 | 210 | `de7a7425b62887cab961845121e1d5658df78fb0237cd469576bfd9cdd91c52a` | 2026-11-14T21:30:14Z | 903787e3 2026-11-15 docs(program): ruling C107 - PR 203 is merge-ready and keeps the plan's order; the runbook follow-up starts now [skip ci] | clean |
| `.claude/skills/README.md` | 13289 | 145 | `4272da6608aec352bb745e3697c234ae38b91758be5978b1a8dc0df438e12a25` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `CLAUDE.md` | 38426 | 479 | `d49bc58c88de67b998da824f4ef3b51624b5a557640d606b0362892021e8bf5a` | 2026-11-13T21:56:56Z | 16e154e8 2026-11-14 [P8a] Money integrity 1: void attribution, payment payloads, captured_at, recorded_by FK (#202) | clean |
| `docs/HANDOFF.md` | 15198 | 105 | `7684ae7f759d8d44c1338cf58a5c1399ac8a7e9220746b474a819dc275e1f385` | 2026-11-13T21:56:56Z | b4b19afd 2026-11-14 [P1] follow-up: scheduled cron jobs run in the shop timezone (#208) | clean |


`CLAUDE.md` outline is in the file itself; it contains no orchestration content (the grep for `orchestrat` returns nothing).

#### 3.2.5 Agent definitions (pin `model:`/`effort:`; this is EMS's only mechanical routing) — informational only, not to be ported

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/agents/fixflow-android-background-analyst.md` | 6016 | 65 | `1d5b6f9641fd22eac441534777f802b6423a5aac00ce19dd641f740ca1f9c7f6` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-appsec-reviewer.md` | 4777 | 54 | `fc7f672627c5b1b087feaf5be4c5de226cc94a0c285d8f32dd78bbf2e4b4db7b` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-device-debugger.md` | 5648 | 76 | `006449148740a67b52fb53215bb9b43388147d7d4ecf0306c6ed88a7eaa64a89` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-device-smoke-runner.md` | 5413 | 54 | `cb4ae03e02a8b5a746625a70f30603dc4a65a8d01aa8b18463988f0c9f825585` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-eas-release-operator.md` | 4088 | 46 | `f0c2fd7f8c2d61920b24116ce4f2f5077a9ab5a8d8cca67064ba54dea82fea82` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-explorer.md` | 1077 | 15 | `cf745828041b16738aeb660956135195e099ee0a75234857a28250165cbb754d` | 2026-10-31T17:00:50Z | 53f3a5c0 2026-10-31 docs: orchestration design for the ship-to-client program (v3) + Haiku explorer agent | clean |
| `.claude/agents/fixflow-migration-reviewer.md` | 5618 | 65 | `a8872e22eec46e6c855e6b73aa73cac25e7c3a79a05e698db01bc79297328eee` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-odoo-analyst.md` | 5457 | 64 | `c1aa61d812497d4e336900ed86388a095ec8618142833718082f4c730658ab24` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-offline-sync-reviewer.md` | 4684 | 65 | `fb3723331a7bb292fa711c1d2ffe874e2d4f3ec0c4b2fb9cb9bf32696859db2d` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-pr-reviewer.md` | 6025 | 70 | `a2c14b3686fbf3c776189d3bc1e821d5eeffed6188c7cbd3ae01f361993901f0` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-recovery-operator.md` | 5050 | 54 | `9d387141421a053791d113a4153845cfa9bf755b4486eeb6e3cfb30e2852518f` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |
| `.claude/agents/fixflow-selfhost-architect.md` | 4380 | 43 | `32a434bca9c58e9cba7b89ef7b930ef02c0a76ffbc7ad537cee128bf8b6b8337` | 2026-11-13T14:19:48Z | f2b7a5e8 2026-11-13 [S9] chore(agents): 13 skill packages + 11 agent definitions per design §9 (reviewed against main on 2026-11-13) (#185) | clean |


Pinned values read from the frontmatter: `fixflow-android-background-analyst` opus/xhigh; `fixflow-appsec-reviewer`, `fixflow-migration-reviewer`, `fixflow-odoo-analyst`, `fixflow-offline-sync-reviewer`, `fixflow-pr-reviewer` opus/high; `fixflow-device-debugger`, `fixflow-device-smoke-runner`, `fixflow-eas-release-operator` sonnet/medium; `fixflow-recovery-operator`, `fixflow-selfhost-architect` sonnet/high; `fixflow-explorer` haiku (no effort).

#### 3.2.6 Other

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/launch.json` | 179 | 11 | `235f6e40eeae3ab17007ab7536548f2c485b183a070e276f24f899adc2166215` | 2026-11-12T20:21:19Z | 8f0da52c 2026-05-31 Add FixFlow workshop technician management prototype | clean |
| `.github/claude-md-paths-allowlist.txt` | 864 | 32 | `df059f5d2800e7d79717e82c94d861ad576adad658398c6e188325a4a2540b9b` | 2026-11-13T14:19:49Z | 87bbe88a 2026-11-13 [P1] Backend first-boot gate, PIN policy, origin marker, deep-health exposure, legacy verifier (#187) | clean |
| `.github/workflows/ci.yml` | 7195 | 198 | `98d641e0f99e1cfc0d51d9bcb89f23b07ca17d9b65050fa22f63849c3a018fcf` | 2026-11-13T14:19:49Z | 90ea88d6 2026-11-13 [P3a] Self-host stack: prod compose, hang stub, heartbeat, backup parameters, runbook (#195) | clean |


## 4. How the canonical documents relate

`harness-kit/ORCHESTRATION.md` descends from the EMS design: `tier-routes.json` says its source is "docs/ORCHESTRATION-DESIGN-2026-10.md section 3 (tier guide), whose tier rows ran and worked on 2026-11-01 (library record r57-0201)", and library record r57-0207 describes the effort levels as "section 3 of the orchestration design". The canonical `harness-engineering` document then replaced the EMS prose with measured numbers and per-rule status marks (`[measured]`, `[observed]`, `[quoted]`, `[hypothesis]`). Newer side for every topic they share: `harness-engineering` (2026-12-04 against 2026-10-31/2026-11-13). EMS is newer only in SHIP-PLAN section 7 (2026-11-13) on lane/coordinator roles, which `harness-engineering` does not address.

## 5. Section-by-section comparison

Left column = canonical `harness-kit/ORCHESTRATION.md` (HE); EMS = `docs/ORCHESTRATION-DESIGN-2026-10.md` plus its operative amendments where noted. **Authority rule (user clarification): `harness-engineering` is authoritative wherever the two disagree; EMS text is imported only as the orchestration document itself and yields in every conflict listed in 5.3.**

### 5.1 Identical or near-identical content

| Topic | HE | EMS | Note |
|---|---|---|---|
| Haiku = extraction into a fixed schema, no inference, nothing across files | section 1 rows `locate`, `extract` | design section 3 row Haiku ("typed schema with `additionalProperties:false`"; "never for any inference; anything cross-file") | same rule; HE adds `locate` |
| Sonnet = reading across files, collection, running checks, ordinary build | section 1 rows `read`, `collect`, `run`, `build` | design section 3 row Sonnet | same; EMS names "never for ... invariant-sensitive code (outbox, lifecycle, ledger, migrations)", HE expresses it as `build-invariant` = Opus |
| Opus = deep analysis, refute in a fresh context, invariant-sensitive code | rows `build-invariant`, `analyse`, `refute` | design section 3 row Opus; SHIP-PLAN section 0 "Routing" | same |
| "Raise effort on the current tier before moving up a tier" | section 8 bullet "Designed, never run" (hypothesis r57-0207) | design section 3 first line (stated as a routing rule) | same rule; HE labels it unproven, EMS states it as a rule |
| Effort values per tier | `tier-routes.json`: Haiku low/medium; Sonnet medium/high; Opus and Fable high/xhigh | design section 3: Haiku low/medium; Sonnet medium (high cross-referencing); Opus high (xhigh for the geofence analyst and P0 skeptics) | same numbers |
| Tiny tasks are done inline, not by a fresh helper | section 1: one-command job in your own session | design section 3 and 7: "tiny tasks are inline commands" | same principle; numbers differ (C-note in 5.2) |
| A brief holds goal, files, what is settled, what "done" returns | section 4 | design section 5.3 | same core |
| A done claim is not evidence; verify with a stronger check | section 5 last bullet (measured 7/20, 84/183) | design section 4.6 verification policy (citation check, fresh-context skeptic) | same intent, different mechanism |
| Fresh-context refuter gets only the claim | section 1 `refute` ("in a fresh context") | design 4.6 item 2 and 5.3 | same |
| Resume from a file, not memory | section 5 state file; helpers write a file with the done line last | SHIP-PLAN section 0 "Resume" (draft PR checklist, `Plan @ <sha>`, decisions journal) | same intent, different carrier |

### 5.2 Sections that differ (HE newer unless stated)

| Topic | HE (canonical) | EMS | Which is newer / how |
|---|---|---|---|
| Who orchestrates | `orchestrate` = Opus for a coordinator whose helpers have no helpers; `orchestrate-deep` = Fable for a session whose children have children (r57-0035); `design` = Fable (owner approval); never mythos | design "Who decides what": the main session (Fable) is orchestrator, architect and judge; Fable is "never for subagent work"; a Fable subagent is "a last resort" | HE newer; see C1 |
| How the model is passed | pass `model` on the call itself, the call beats the agent file; hook refuses a start without a kind label and explicit model | SKILL 1.3: when a task passes `agentType`, omit `model` and `effort` (the definition pins it) | HE newer; see C6 |
| Overhead of a fresh helper | 56-60 K tokens before any work [measured hc1-0104] | "CLAUDE.md about 7.5k tokens plus the CONTEXT block" | HE newer and measured; EMS figure is an estimate of CLAUDE.md only |
| Width | start together all that can run together; at most 20 helpers incl. helpers of helpers; test queue of 4 slots; no middle helper | W1 readers in slices of five with a circuit breaker on session-limit; W2 skeptic cap 12; SHIP-PLAN 7: several lane sessions at once, one worktree each | different mechanisms; HE measured, EMS designed |
| Token governance | per-helper limit line with a recorded basis, a cap agreed with the person, usage meter read before each wave, measured cost table | cost envelope in order of magnitude only (section 7); "This stage will cross the harness's agent/token warnings; that is deliberate" (4.6) | HE only; see C4 |
| Return contract | return under 2 K tokens, work in one output file, never named `report.md` | return the structured object only, schemas in section 5.2, CONTEXT block prepended | different; see C5 |
| Reviews and tests | at most one blind review per deliverable; no review of a review; no panel; repair round only for breaking findings; test only if the result can change what is done next | citation check per analyst, up to 12 Opus skeptics, a web re-check; every PR gets an Opus refute-by-default reviewer, plus a coordinator-dispatched binding review (SHIP-PLAN 7.1) | different; see C2 |
| Shell timeouts and waiting | shell calls under 240 s, never a 300,000 ms timeout; run long work in the background; do not poll; `sleep N` is refused | design section 8: `timeout: 600000` per command, on timeout re-check state and never re-issue a mutating command | see C3 |
| Effort | section 8: cost of effort and whether a lower one gives the same output "not recorded"; only the effort named on the start is checkable (on trial, kit mode) | stated per role as a rule (xhigh for geofence analyst and P0 skeptics) | HE newer; same numbers, opposite epistemic status |
| Hand-over of the coordinator | W* = F + sqrt(2 R g), measured 247-273 K; state file `.harness/<NAME>-STATE.md`; checkpoint at about 330 K; app compacts Opus at 368 K | not in the design; SHIP-PLAN 7.1 says the coordinator window was the largest token cost of the program and uses journals in PR bodies | HE only for the mechanism |
| Machine/harness constraints | one Windows PC, Ryzen 9 7900X, kit programs in `harness-kit/rust/target/release/` | Docker engine up before W1, Node 22 vs 24, no `expo prebuild`, Postgres 17 restore stack, Expo sources cache path | each specific to its project |

### 5.3 Direct contradictions

| ID | Topic | harness-engineering says (AUTHORITATIVE) | EMS says (yields) | Which side is newer / measured |
|---|---|---|---|---|
| C1 | Fable | Fable is for `orchestrate-deep` (children with children), `design`, and (working-tree `tier-routes.json` only) `analyse`; plain `orchestrate` is Opus | Fable is the main-session orchestrator; "a Fable subagent only when Opus xhigh demonstrably cannot settle it" | HE newer (owner ruling r57-0035, refines r57-0005) |
| C2 | Reviews | one review per deliverable at most, no panel, no review of a review (`CLAUDE.md` rule 8, enforced by `creep-gate.mjs`) | every PR gets an Opus reviewer, plus a second binding review dispatched by the coordinator, plus up to 12 skeptics per analysis run | HE newer; EMS describes a different program with higher stakes (money, fleet data) |
| C3 | Shell timeout | never set 300,000 ms; keep calls under 240 s [measured t9-0102: 296 cache lapses, 46.2 M tokens] | `timeout: 600000` per command | HE newer and measured |
| C4 | Token warnings and caps | agree a cap; a hook refuses a start past it | crossing the harness's agent/token warnings "is deliberate" | HE newer; different posture |
| C5 | Return contract | under 2 K tokens, results in a file | structured object only, as the result | HE newer; EMS is shaped for the Workflow `agent()` schema |
| C6 | `model` on a start | always pass it; the call overrides the agent file | omit it when `agentType` pins it, or it would "silently re-tier" the definition | consistent mechanism (call beats file), opposite advice; HE newer |
| C7 | Middle coordinators | no middle helper between coordinator and leaves (hypothesis r57-0418; polling cost 1.5-3.5 M tokens) | SHIP-PLAN 7.1: Fable coordinator, Opus lane lead per phase, Sonnet subagents under the lead | the EMS tree fits HE routing (Fable above children with children) but contradicts r57-0418, which HE marks as an unmeasured hypothesis |
| C8 | `analyse` on Fable | document table and `CLAUDE.md` rule 5 say `analyse` = Opus; working-tree `tier-routes.json` (the file the hook enforces) allows Opus or Fable | n/a | internal inconsistency in HE; the hook is ahead of the prose; uncommitted |
| C9 | Hand-over line | document section 5: 247-273 K measured; "the design figure of 133 K was too low" | n/a (`research-tree/ORCHESTRATION.md` section 0 item 4 still says 129 K) | internal: canonical doc supersedes the build plan |
| C10 | Main session never implements | `CLAUDE.md`: the coordinating session only coordinates | SKILL section 4 and SHIP-PLAN section 0: same; **SHIP-PLAN 7.1 reverses it for lane sessions** (an Opus lead implements) | internal to EMS; section 7 wins by its own statement; the SKILL is stale on this |

Authoritative outcome for My Driver: in C1-C7 the harness-engineering text governs and the EMS passage is to be read as superseded history. C8-C9 are inside harness-engineering: the user named that repo as the source of truth, but its own prose and its enforced `tier-routes.json` disagree, so the orchestrator should settle C8 (which wins: the hook data or the prose) before the import. C10 is inside EMS and does not arise for My Driver if only the design document is imported, but the design document's "main session (Fable) ... never decide" wording is the EMS side of C1.

Also noted, not contradictions: the EMS skill is dated against plan v8 (Alembic head 0046, "fixflow-explorer on PR #182 only"), while `CLAUDE.md` of EMS says head 0047 and SHIP-PLAN ruling R6 says no pre-assigned numbers; the SKILL section 1.8 lists these itself.

### 5.4 Sections present on only one side

Only in HE `harness-kit/ORCHESTRATION.md`: evidence marks and the "one repository, one Windows PC, November 2026" basis statement; section 2 widths and the 20-helper limit; section 3 per-helper token limit line, job cap, meter-before-wave rule, measured cost table; section 5 window arithmetic and hand-over; section 5 record-keeping bullet (journal, `No record:`); section 6 test splitting numbers; section 7 prompt-cache timings (5 minutes helper, 1 hour session); section 8 effort-not-measured; the closing list of ten mistakes that cost tokens.

Only in the EMS design: section 1 ground truth about production and the phones; section 2 questions Q1-Q8 and hypotheses H1-H18; section 4 workflow W0 owner pre-flight, W1 discovery, G1, W2 deep-dive, G2 and 4.3 script contract with the JS skeleton, 4.6 verification policy and bucket rules; section 5.1 CONTEXT block, 5.2 output schemas; section 6 why this shape; section 7 cost envelope per stage; section 8 machine constraints; appendices A-C (gate recipe, dump queries, restore stack); section 9 skills wish-list; section 10 exclusions; section 11 change log. SKILL section 2 (36-step procedure from session start to close), section 3 checks and section 4 forbidden actions. SHIP-PLAN section 0 standing rules 1-7 and section 7 lanes, build-ahead, the machine, waves, merging.

### 5.5 What is specific to the source project (needs adapting for a Rust driver-management app)

EMS (all of it is FixFlow-specific except the generic patterns listed after): repo path `C:\Users\User\Documents\projects\EMS_workshop1`; Railway/Supabase/R2/Cloudflare; Karachi workshop, technicians, phones, Xiaomi/Oppo/Vivo fleet, geofencing, drain protocol, `drain-image`, `T_close`; Odoo "pakka khata"; Alembic/FastAPI/Expo/React; `fixflow-*` agent names; register ids `O01-F04`, `H1`-`H18`, `S-07b`, phases P0a-P14; Docker container names `fixflow-w1-*`; Expo source cache path; the CONTEXT block text; the `[owner]` steps. **Generic and reusable patterns:** the tier guide (section 3), the script contract (4.3: stable labels, slices of five, circuit breaker, tail retries, no `Date.now()`), the verification policy (4.6: citation check, capped fresh-context skeptics, three buckets), the briefing and reading rules (5.3), "why this shape" (6), SKILL steps 1-6 (resume from draft PR, `Plan @ <sha>`, journal), SHIP-PLAN 7.1 roles.

HE: owner name "Bilal" and branch names `bilal/build`, `main`; record ids `r57-*`, `r58-*`, `t7-*`, `t8-*`, `t9-*`, `hc1-*`, `a1-*` and `library/lookup.sh -f <id>`; the claim that the record book is "on the branch `bilal/build`, not on `main`"; `.harness/<NAME>-STATE.md` and `.harness/basis.json`; the kit's Rust programs under `harness-kit/rust/target/release/` (`kit-tokens` etc.); `tools/journal.mjs` and `tools/git-hooks/commit-msg`; the measured numbers (they come from one repository on one PC in November 2026; the document says to treat them as a basis, not a law); `Fable`/`mythos` model names; `research-tree/ORCHESTRATION.md section 13` references. **Generic and reusable:** sections 1-8 as rules, the token-limit line, the cap and meter discipline, the brief contents. For a Rust app the kit (`harness-kit/rust`, crates: kit-check, kit-core, kit-count-gate, kit-creep-gate, kit-fanout-gate, kit-queue, kit-setup, kit-start, kit-tier-hook, kit-tokens, kit-unit, kit-window-ceiling) is already Rust and Windows-ready, but its hook paths in `settings.json` are absolute to `harness-engineering` and must be re-pointed.

## 6. What enforces the document (hooks, guards, settings)

### 6.1 harness-engineering

All wired in `C:\Users\User\Documents\projects\harness-engineering\.claude\settings.json` (working-tree version; HEAD has a shorter, differently formatted one). Every command path in it is absolute to `C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/`.

**Directly enforce the canonical document (and `RULES.md` K-rules):**

| Rule in the document | Hook (event) | What it refuses | Path |
|---|---|---|---|
| section 1: kind decides the model; K1 | `tier-hook.mjs` (PreToolUse, all tools; acts on Agent/Task/start_session) | start without a kind prefix, without explicit `model`, or on a model the kind's route does not allow; reads `tier-routes.json` | `.claude/hooks/tier-hook.mjs`, `.claude/hooks/tier-routes.json` |
| section 2: width, 20 at once | `count-gate.mjs` (PreToolUse Agent/Task/SendMessage) | a 21st helper, helpers of helpers counted; start past a width in `WIDTHS.md`; revival of an ended helper | `.claude/hooks/count-gate.mjs` |
| section 3: limit line, cap, meter | `fanout-gate.mjs` (PreToolUse Agent/Task) | limit line missing or without a measured basis; start past the cap; no usage reading under 26 minutes old | `.claude/hooks/fanout-gate.mjs` |
| section 5: window and hand-over | `window-ceiling.mjs` (PreToolUse, all tools) | past the window line every call except the hand-over | `.claude/hooks/window-ceiling.mjs` |
| section 6 and `CLAUDE.md` rule 8: no procedural creep | `creep-gate.mjs` (PreToolUse Agent/Task) | review of unchanged work, review of a review, third review, repair round on non-breaking findings | `.claude/hooks/creep-gate.mjs` |
| section 5 record bullet | `tools/git-hooks/commit-msg` -> `tools/check-record.mjs`; `tools/git-hooks/pre-commit` -> `tools/check-commit.mjs`; `journal-watch.mjs` (PostToolUse) | commit adding a result document no record names, unless `No record: <reason>`; writes to `library/journal` not made by `tools/journal.mjs` | `tools/git-hooks/*`, `tools/check-*.mjs`, `tools/journal*.mjs`, `.claude/hooks/journal-watch.mjs` |
| agent types | `lean-<kind>.md` agent files pin `model:` and trim tools | not a refusal; the hook still demands the kind prefix and explicit model | `.claude/agents/lean-*.md` |
| kit mode (another machine) | the same rules as Rust programs: `kit-tier-hook`, `kit-count-gate`, `kit-fanout-gate`, `kit-window-ceiling`, `kit-creep-gate`, `kit-start`, plus `kit-unit`, `kit-check`, `kit-queue`, `kit-tokens`, `kit-setup` | same refusals, ported case for case from the JavaScript hooks; effort is checked "on trial" | `harness-kit/rust/crates/*`, `harness-kit/setup.sh`, `harness-kit/setup.cmd`, `harness-kit/check-clone.mjs`; the table is in `harness-kit/README.md` ("What holds your sessions after set-up") |

**Enforce planned-build orchestration (the last sentence of `CLAUDE.md` rule 5, "A planned multi-session build follows its orchestration document"); build-specific:** `plan-gate.mjs` (PreToolUse and PostToolUse Agent/Task/SendMessage, SubagentStart, SubagentStop; holds the build root to `research-tree/build/plan.json`, i.e. `research-tree/ORCHESTRATION.md` sections 2, 3, 6, 9 as data), `unit-gate.mjs` and `floor-gate.mjs` (units U1-U6 of `research-tree/build/RUST-RUN.md`; act only while `research-tree/build/rust-plan/` exists), `migration-gate.mjs` (the Rust migration; SessionStart-compact, SubagentStart, PreToolUse and PostToolUse). `unit-gate.mjs`, `floor-gate.mjs`, `design-gate.mjs`, `design-skills.json` and `builds.json` are **untracked** at collection.

**Enforce other `CLAUDE.md` rules, not the orchestration document:** `record-guard.mjs` (rule 1, evidence and journal), `owner-guard.mjs` with `OWNERS.json` (branches and owners), `hypothesis-gate.mjs` (rule 9), `got-reminder.mjs` (rule 10), `owner-report.mjs` (rule 6; PreToolUse wrap_up and Artifact, Stop, PostToolUse wrap_up), `design-gate.mjs` (the owner's design-skills table), `library-start.mjs` (SessionStart).

**Settings entries about the EMS orchestration material itself** (in `.claude/settings.json`): `"skillOverrides"` sets `fixflow-orchestration` and the other 12 FixFlow skills to `"off"`; `permissions.deny` lists all 12 `Agent(fixflow-*)` types; `"skillListingMaxDescChars": 1`; `env.CLAUDE_CODE_FORK_SUBAGENT = "0"` (fork mode off, so helpers' own helpers run in the background, `research-tree/ORCHESTRATION.md` section 13).

Hash table for the enforcing files:

| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/settings.json` | 8280 | 281 | `3c938d7d5845768c5c83119d3e94557000cdc095aeb98eb76235aed941255e18` | 2026-12-01T16:10:36Z | 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates | MODIFIED vs HEAD (uncommitted) |
| `OWNERS.json` | 1456 | 29 | `b3388f44f802319327ecf5d738b4b5b35f4bd9790d01b125fd047ad46d8cbf63` | 2026-11-25T13:59:08Z | a7c18263 2026-11-25 Two people in one repository: owners file, owner guard hook, promotion script, branch rules | clean |


| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `.claude/hooks/tier-hook.mjs` | 4641 | 88 | `289111ea21e96beb3f20568cdd7cb26a8e3afa86f8620d56db2ae34028bbeebe` | 2026-11-25T19:56:20Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `.claude/hooks/count-gate.mjs` | 24106 | 413 | `627b98923bc6f48440042d149d39fcc058836849f5cfd143535c58da0cbbc8be` | 2026-11-25T19:55:46Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `.claude/hooks/fanout-gate.mjs` | 20454 | 332 | `f925184f7c283e31c83736a8d37db99c9cf98e7f2e28737fbe0c723823310553` | 2026-12-02T13:32:44Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | MODIFIED vs HEAD (uncommitted) |
| `.claude/hooks/window-ceiling.mjs` | 28520 | 444 | `6f9da587e5fc8071023c6b2b0291414962bae00b68f72370f6f40e885b7f6d48` | 2026-12-02T13:33:31Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | MODIFIED vs HEAD (uncommitted) |
| `.claude/hooks/plan-gate.mjs` | 25770 | 497 | `73fd4143e5b0f3c24fca4dea4c11d4ed3f452443452508a39c3d89cfb1f750ae` | 2026-11-19T16:24:45Z | 6a391755 2026-11-19 Review fixes: record guard, commit check and plan gate version 2 | clean |
| `.claude/hooks/creep-gate.mjs` | 21262 | 291 | `02f0bcd0b67d3c7c07e76c6d47aff6ea875a8e7d7e8f14c56575bf12e5365493` | 2026-11-25T19:55:46Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `.claude/hooks/floor-gate.mjs` | 21598 | 360 | `a596caaa5af948a9b16a28e8920f63a762ff80f52fa2904b56ef580ec79b32a2` | 2026-12-02T08:15:55Z | (none: not in git history) | UNTRACKED |
| `.claude/hooks/unit-gate.mjs` | 46557 | 777 | `a81bd44f7a6c0d4cb3e3902430f27b04b52d3e4643b522493c7f7ba621ecfd39` | 2026-12-02T08:15:39Z | (none: not in git history) | UNTRACKED |
| `.claude/hooks/hypothesis-gate.mjs` | 27500 | 433 | `60916009371dd8b4f408347265453b179762650f7fc8a9444356e0b6f4abe928` | 2026-12-02T07:47:29Z | 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates | MODIFIED vs HEAD (uncommitted) |
| `.claude/hooks/design-gate.mjs` | 27619 | 396 | `4f817617e73797956c66afb4303d2f029a6ed339f4c8bbe2e780272adf4143bb` | 2026-12-01T16:10:08Z | (none: not in git history) | UNTRACKED |
| `.claude/hooks/design-skills.json` | 2227 | 52 | `f161cba5af1ab3aecfad1685d92074e2c3972456e7ab9b933fe053b3d8dcf9d8` | 2026-12-01T16:06:14Z | (none: not in git history) | UNTRACKED |
| `.claude/hooks/builds.json` | 2559 | 30 | `538461784f9343c76fe5eeaad42c023f816d0782e9e9946762564368c08ded20` | 2026-12-02T08:15:22Z | (none: not in git history) | UNTRACKED |
| `.claude/hooks/migration-gate.mjs` | 48786 | 609 | `45963ac2326d22aa6be8931f3eb3a1cf47b591ee671b1ba98b4c625d55213170` | 2026-12-01T17:50:35Z | d054e661 2026-11-25 Working tree saved: hooks, settings and project rules as they stood on 2026-11-25 | MODIFIED vs HEAD (uncommitted) |
| `.claude/hooks/owner-guard.mjs` | 66558 | 1176 | `1884f77e3b4af0f7a955ffafb9d223be7508177886db437463270a52ebf7696f` | 2026-11-25T14:05:01Z | a7c18263 2026-11-25 Two people in one repository: owners file, owner guard hook, promotion script, branch rules | clean |
| `.claude/hooks/record-guard.mjs` | 65805 | 1095 | `194022d7a4f567fec8917c2a404107f15e4025b5417c1015e87fc79fe41a97bc` | 2026-11-23T19:37:55Z | 92b49ab3 2026-11-24 Top session 8: the method enforced by hooks and one journal tool | clean |
| `.claude/hooks/owner-report.mjs` | 16847 | 293 | `38ec827f45667ad2a09df0fce6eb9fded48ad9b2439775af7019e109cd8ce8d1` | 2026-11-23T19:33:38Z | 92b49ab3 2026-11-24 Top session 8: the method enforced by hooks and one journal tool | clean |
| `.claude/hooks/journal-watch.mjs` | 6147 | 94 | `2eb38a6213dafc2dd688e4ac56b246d7484b6033b903b8d14f9d72fc87589877` | 2026-11-23T20:17:23Z | 92b49ab3 2026-11-24 Top session 8: the method enforced by hooks and one journal tool | clean |
| `.claude/hooks/library-start.mjs` | 3173 | 44 | `0f2ec1bd128ad3c4e59f3faca20b9570a8a6902203b642c59fc5aa5d9c93c434` | 2026-11-19T06:53:14Z | 372d5b97 2026-11-19 Build start: hooks, plan gate, orchestration plan, measurements | clean |
| `.claude/hooks/got-reminder.mjs` | 2475 | 33 | `1d6dcb60101e7d553f68bcb5a27e0d4ebd86a3061b1efe8cc8adb900801797bb` | 2026-11-25T20:41:20Z | 32d23298 2026-11-26 Method rule: graph of thoughts run in the open, with its check and gates | clean |


| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `tools/check-commit.mjs` | 11042 | 165 | `a474cea5af12067dafb6da5bf7fa7760b01ae2c0b6c339a5b8cba9c13c95397a` | 2026-12-04T13:57:56Z | 9441e2ad 2026-12-04 Library round 2, R3: the journal tool closes tasks, bounds claims, needs handles; the commit check reads the journal once | clean |
| `tools/check-record.mjs` | 14598 | 208 | `21e142992fa387441d99f2fc744e0d9e4ba985ed0e6d125261a95011d87562e9` | 2026-12-04T13:58:00Z | 3da5c66c 2026-12-04 Library round 2, R1: the record check by place and role, whole-segment names, the landing report | clean |
| `tools/journal.mjs` | 23272 | 377 | `5c1e202861f7a0be926a77b095bd21fd1276db6aa53fa64ba27333bfe4be6888` | 2026-12-04T14:34:34Z | 9441e2ad 2026-12-04 Library round 2, R3: the journal tool closes tasks, bounds claims, needs handles; the commit check reads the journal once | MODIFIED vs HEAD (uncommitted) |
| `tools/journal-rules.mjs` | 25522 | 383 | `13e8ab9b8d28f6a0007c23e4a6ce7f3c7d6699305b0bae4918c2049a4944b272` | 2026-12-04T13:56:24Z | 9441e2ad 2026-12-04 Library round 2, R3: the journal tool closes tasks, bounds claims, needs handles; the commit check reads the journal once | clean |
| `tools/git-hooks/commit-msg` | 527 | 6 | `710c9f9f38b79a30c936d188aca6d74842a3d04ed043376571402c47a65dc1d6` | 2026-12-04T09:44:21Z | b47b09a5 2026-12-04 Library L02: the record check on commits, sharing its rule with the coverage measure | clean |
| `tools/git-hooks/pre-commit` | 905 | 11 | `63d6af3b35b282e5eacbc70d082cb83a4685becd8df4ce374e06726b68665d83` | 2026-11-24T15:22:54Z | d054e661 2026-11-25 Working tree saved: hooks, settings and project rules as they stood on 2026-11-25 | clean |


| Path (relative to project root) | Bytes | Lines | SHA-256 | Modified (UTC) | Last commit | State |
|---|---:|---:|---|---|---|---|
| `harness-kit/setup.sh` | 1498 | 23 | `d517eb0b8f4f9435fed1aafa477c61648c55971f4aaf0fe80fc5a7d2ca8bc8eb` | 2026-11-25T20:07:09Z | 9e429ed8 2026-11-26 Harness kit: setup.sh carries the executable bit | clean |
| `harness-kit/setup.cmd` | 1435 | 23 | `3a2457f76f80ac637d640ce4551b670e07a6d7331d8f6c9fc35b0578a4f9b8e1` | 2026-11-25T20:07:09Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean; CRLF |
| `harness-kit/check-clone.mjs` | 31383 | 391 | `08e180778988a32bc30460ff3246e14182a35a927d7e4b818846d0ede4d98363` | 2026-11-25T20:14:03Z | 4dcae68d 2026-11-26 Harness kit: the check gives its sample helper start an effort; the round's records and state | clean |
| `harness-kit/hooks/kit-start.test.mjs` | 3814 | 50 | `026bc969a1f52e3c1141015aafb22cc7770d56e92efcfa6a7f87f34df59396ca` | 2026-11-25T19:55:47Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |
| `harness-kit/rust/DESIGN.md` | 10485 | 126 | `61344044a2862cc12229f62d56424d9df9ab37e3a3d6f4ad96a7530e691e582e` | 2026-11-25T18:21:27Z | c6e138e7 2026-11-25 Harness kit: the Rust workspace, its core, and the tier hook and start hook in Rust | clean |
| `harness-kit/rust/Cargo.toml` | 1659 | 62 | `fb1265558e0cd1ece66cef09fbb24df905aeef628483e6cfbdeed4634fd43fdc` | 2026-11-25T18:19:43Z | c6e138e7 2026-11-25 Harness kit: the Rust workspace, its core, and the tier hook and start hook in Rust | clean |
| `harness-kit/rust/crates/kit-tier-hook/src/main.rs` | 20629 | 504 | `8cefc4b3aa4530dd26e6feda444fbad2bd2f06c4b9dcae5f5a64000bc3ee7e21` | 2026-11-25T19:57:21Z | 19d85582 2026-11-26 Harness kit: everything she runs is Rust; the JavaScript built for the kit is removed | clean |


What none of it sees (stated by the repo itself): a job given the wrong kind; the effort a helper really runs at; child sessions for the fan-out and creep gates; a review that uses none of the review words; writes made through a shell command; the document's rules about waiting, polling and briefs are "no hook sees" (`RULES.md` K11-K16).

### 6.2 EMS_workshop1 — informational only, not to be ported

Everything in this subsection is recorded so the reviewer can see it was looked for; per the user's clarification none of EMS's rules, hooks, guards or settings is taken into My Driver.

None. There is no `.claude\settings.json`, no `settings.local.json`, no `.claude\hooks\` directory. Enforcement is by convention (briefs, the skill's procedure, human review). The only mechanical routing is the `model:` and `effort:` frontmatter of the 12 `fixflow-*` agent files (table 3.2.5) and their `tools:` lists, which apply only when a script or session calls them by `agentType`/`subagent_type`. Adjacent, not orchestration: `.github/workflows/ci.yml` step "CLAUDE.md facts (Alembic head, named paths)" running `.github/scripts/check_claude_md.py` with `.github/claude-md-paths-allowlist.txt`. The design document itself lists what is "enforced" only as script contracts inside Workflow scripts (stable labels, circuit breaker, `coverage` N/N), which are not in the repo as files.

## 7. Facts and caveats for the importing session

1. **Import sources.** Design doc and ship plan: EMS checkout on branch `docs/orchestration-design-2026-10` (neither is on `main`). Kit document: `harness-engineering` branch `bilal/build` (older on `main`). Do not import the `handover/` or `docs/ORCHESTRATION-DESIGN-2026-10.md` copies in place of the originals unless the hash matches; two of them do (design, skill), the handover `ORCHESTRATION.md` does not.
2. **"In its entirety" decision for the orchestrator.** The smallest defensible verbatim set is: HE `harness-kit/ORCHESTRATION.md` + EMS `docs/ORCHESTRATION-DESIGN-2026-10.md`. The documents pull in by reference (so "in its entirety" arguably extends to them): HE `harness-kit/RULES.md`, `.claude/hooks/tier-routes.json`, `.claude/agents/lean-*.md`, `harness-kit/basis.json`, `research-tree/ORCHESTRATION.md`; EMS SHIP-PLAN section 0 and 7 (whole file is 358,496 bytes; copy whole file or exact line ranges, never a rewrite), and the SKILL + 3 references. This report does not decide that.
3. **Dirty source trees.** Other sessions are editing `harness-engineering` while this runs (hooks and settings changed in the working tree; HEAD was 131a78c6 at collection). The orchestration document and the EMS files were clean, but re-hash immediately before copying and compare to section 3.
4. **Encoding.** Every file hashed here uses LF line endings with a final newline, except `harness-kit/setup.cmd` (CRLF). `harness-engineering/.gitattributes` keeps bytes as they are, so copy byte-for-byte (for example `Copy-Item`), not through an editor or `Set-Content`.
5. **EMS references to other paths.** The design and ship plan cite `docs/program/lab/ff-gates.sh`, `docs/program/w2/*`, `docs/program/notices/*`, `docs/program/evidence/*` and PR numbers; the importer should know a verbatim copy will carry dangling references to a repo that will not exist in `My Driver`.
6. **What the document says about the owner.** The canonical HE document and `CLAUDE.md` are written for one named owner ("Bilal", "he"); rules 6-7 (plain words, results as a page, no design questions put to the owner) are personal working agreements, not technical rules. Flagged for adaptation, not changed.
7. **Not verified:** that the `kit-*` Rust programs and `harness-kit/rust/target/release/` binaries currently run (nothing was executed); the exact byte equality of the SKILL `references/` files with the design line ranges (only their own "verbatim" headers were read); the contents of the many other evidence files in either repo that merely mention orchestration (a content search listed them; only the ones named in this report were opened or hashed).

## 8. Reviewer's quick check

Recompute the SHA-256 of any file in section 3 with `Get-FileHash -Algorithm SHA256 -LiteralPath <absolute path>`. Expected for the two canonical documents: HE `harness-kit\ORCHESTRATION.md` (SHA-256 in 3.1.1); EMS `docs\ORCHESTRATION-DESIGN-2026-10.md` (SHA-256 in 3.2.1); the latter equals `harness-engineering\docs\ORCHESTRATION-DESIGN-2026-10.md`.
