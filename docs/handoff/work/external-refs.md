# External references of the My Driver repo

Kind read, Sonnet. Facts only: no severity, no fix proposals. Searched: every text file in the repo except `.git\` and `docs\orchestration\source\` (939 text files at scan time, 4 binaries: `.harness\bin\kit-queue.exe`, `.harness\bin\kit-unit.exe` and their copies under `docs\plan\staged\build-kit\.harness\bin\`). Read in full first: `docs\orchestration\ORCHESTRATION.md` (358 lines). Counts come from a regex scan of all files (script outside the repo); quotes are cut at about 140 characters. "In repo" below means a file in this repo holds the needed content.

Scope notes (facts that apply to every category):
- `.claude\logs\` and `docs\orchestration\work\` are listed in `.gitignore` (`.gitignore:1`, `.gitignore:6`); `.claude\logs\` holds runtime logs written on this PC. They are counted separately where they hit; they are not part of a clone.
- Many findings sit in `docs\plan\staged\` copies of files that also exist live (for example `docs\plan\staged\build-kit\.claude\hooks\*`); each copy is counted as its own file.
- `.harness\basis.json` named in the brief and in `ORCHESTRATION.md:23` does not exist; the repo's own basis records are in `.harness\journal\basis.jsonl` (18 lines, same 18 ids as the HE `basis.json` copy; staged copy `docs\plan\staged\build-kit\.harness\journal\basis.jsonl`).

## A. Names or paths of the ems-workshop-1 / harness-engineering repositories

What is inside the repo for these names (checked): `docs\orchestration\source\harness-engineering\harness-kit\{ORCHESTRATION.md,RULES.md,basis.json}`, `...\research-tree\ORCHESTRATION.md`, `...\.claude\agents\lean-{analyse,build,collect,extract,locate,read,refute,run}.md`; `docs\orchestration\source\ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md`, `...\docs\program\SHIP-PLAN-2026-11.md` (`docs\orchestration\source\MANIFEST.md`). Not in repo (listed as "Not copied" in `MANIFEST.md`, and by name in `ORCHESTRATION.md:23`): HE `library/` and `library/lookup.sh`, HE `CLAUDE.md`, HE `.claude/hooks/tier-routes.json` and the other HE hooks, `tools/journal.mjs`, `harness-kit/rust` (source of `kit-*` programs), `harness-kit/parallel/kit.example.json`, `RUST-RUN.md`, `RUST-PHASE-A.md`, EMS `docs/RUNBOOK-*.md`, the rest of EMS `docs/program/`. No GitHub URL naming the HE or EMS repositories was found (0 matches of `github.com/...harness|ems`); the 22 distinct github.com repository URLs in the repo point to public projects (listed in E).

Totals (matches outside in-repo `source\` path references): 64 for EMS_workshop1 / ems-workshop-1 / "EMS Workshop 1", 295 for `harness-engineering`, 650 for `library/` / `lookup.sh` / "HE library", 0 GitHub URLs; 79 files. The `library/` count is 504 matches in `docs\scout\harness-inventory.md` alone (that report describes HE's record book). Bare "HE" and "EMS" used as names without a path are not counted here (for example 486 lines with "EMS" in `docs\orchestration\ORCHESTRATION-LEDGER.md`, 38 in `ORCHESTRATION.md`).

Per file: counts (EMS / harness-engineering / library-lookup), then up to 2 quotes. In repo? Content of the named sources is in repo only for the files listed above; every other thing a quote points at is not in repo.

- `docs\scout\harness-inventory.md` — ems 0, he 7, lib 504
  - docs\scout\harness-inventory.md:4 — Scope: the agent-harness machinery in REPO ('C:\Users\User\Documents\projects\harness-engineering'): settings entries, hooks and guards, the...
  - docs\scout\harness-inventory.md:73 — 2. Every hook command in REPO's '.claude/settings.json' and 'library/.claude/settings.json' is 'node "C:/Users/User/Documents/projects/harne...
- `docs\orchestration\ORCHESTRATION-LEDGER.md` — ems 4, he 55, lib 4
  - docs\orchestration\ORCHESTRATION-LEDGER.md:417 — ### ED: ems-workshop-1 ORCHESTRATION-DESIGN-2026-10.md (295 rows)
  - docs\orchestration\ORCHESTRATION-LEDGER.md:573 — / E153 / L366-367 / item §5.1 line: PROJECT CONTEXT header; Repo C:\Users\User\Documents\projects\EMS_workshop / omitted / FixFlow CONTEXT b...
- `docs\scout\orchestration-doc-sources.md` — ems 25, he 32, lib 4
  - docs\scout\orchestration-doc-sources.md:7 — 1. **EMS Workshop 1 = 'C:\Users\User\Documents\projects\EMS_workshop1'** (the FixFlow repo; the only candidate found, section 1). No blocker...
  - docs\scout\orchestration-doc-sources.md:9 — 3. **Canonical in EMS Workshop 1: 'C:\Users\User\Documents\projects\EMS_workshop1\docs\ORCHESTRATION-DESIGN-2026-10.md'** (825 lines, v3 of ...
- `docs\harness\reviews\work\audit-hashes.md` — ems 0, he 45, lib 0
  - docs\harness\reviews\work\audit-hashes.md:25 — 'C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\count-gate.mjs', LF will be replaced by CRLF the
  - docs\harness\reviews\work\audit-hashes.md:35 — diff --git "a/C:\\Users\\User\\Documents\\projects\\harness-engineering\\.claude\\hooks\\count-gate.mjs" "b/C:\\Users\\User\\OneDrive\\Docum...
- `.harness\units\pa-hooks-b.md` — ems 0, he 4, lib 40
  - .harness\units\pa-hooks-b.md:3 — HE = C:\Users\User\Documents\projects\harness-engineering. All paths below are relative to HE. Method: verified-in-code (read/grep) unless m...
  - .harness\units\pa-hooks-b.md:8 — - HE settings.json is a user-wide absolute-path file: every command is 'node "C:/Users/User/Documents/projects/harness-engineering/.claude/h...
- `docs\orchestration\reviews\work\headings-ems.md` — ems 0, he 30, lib 0
  - docs\orchestration\reviews\work\headings-ems.md:56 — / ORCHESTRATION-DESIGN-2026-10.md / L98 / row: **Fable** (main session) / E51 (ledger L471, L98) "row §3: Fable (main session)" / superseded...
  - docs\orchestration\reviews\work\headings-ems.md:88 — / ORCHESTRATION-DESIGN-2026-10.md / L198 / heading ### 4.3 W1 script contract / E102 (ledger L522, L198) "heading §4.3: ### 4.3 W1 script co...
- `.harness\units\pa-hooks-a.md` — ems 0, he 3, lib 26
  - .harness\units\pa-hooks-a.md:3 — HE root = C:\Users\User\Documents\projects\harness-engineering. Paths below are relative to it. Read ORCHESTRATION.md of My Driver in full f...
  - .harness\units\pa-hooks-a.md:8 — Every hook entry (all '"type": "command"', 'node "C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/<x>.mjs"'; only one ent...
- `docs\plan\briefs\01-orch-doc-author.md` — ems 3, he 15, lib 2
  - docs\plan\briefs\01-orch-doc-author.md:32 — 2. From EMS Workshop 1 the only rule material taken is its actual orchestration document, imported in full. Where it conflicts with harness-...
  - docs\plan\briefs\01-orch-doc-author.md:49 — 6. 'ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md' (825 lines; canonical EMS)
- `docs\orchestration\ORCHESTRATION.md` — ems 3, he 7, lib 4
  - docs\orchestration\ORCHESTRATION.md:7 — **Precedence.** (1) The user's binding decisions (§1). (2) harness-engineering (HE), the single source of truth. (3) EMS Workshop 1 (EMS), o...
  - docs\orchestration\ORCHESTRATION.md:18 — / ED / 'ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md' /
- `docs\plan\session-timeline.md` — ems 0, he 12, lib 1
  - docs\plan\session-timeline.md:16 — / HK / 'docs\orchestration\source\harness-engineering\harness-kit\ORCHESTRATION.md' / canonical (harness-engineering) /
  - docs\plan\session-timeline.md:35 — Meanwhile the plan follows the user's routing rules (part A) and harness-engineering (part B), and uses the interim default stated on each r...
- `docs\plan\briefs\05-orch-doc-review.md` — ems 3, he 9, lib 0
  - docs\plan\briefs\05-orch-doc-review.md:30 — 2. From EMS Workshop 1 only its orchestration document is imported, in full; where it conflicts with harness-engineering, harness-engineerin...
  - docs\plan\briefs\05-orch-doc-review.md:52 — 6. 'ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md' (canonical EMS)
- `docs\scout\ems-feature-inventory.md` — ems 11, he 0, lib 0
  - docs\scout\ems-feature-inventory.md:1 — # EMS Workshop 1 → My Driver: feature inventory and portability
  - docs\scout\ems-feature-inventory.md:3 — Scout report, read-only, written 2026-12-05. No code was copied and nothing in EMS Workshop 1 was changed.
- `.harness\units\pa-lanes-agents.md` — ems 1, he 4, lib 3
  - .harness\units\pa-lanes-agents.md:52 — No header describing it as a lane/queue program. Contents by header line 1: ladder_watch.js "waits for the ladder to end (or a time limit), ...
  - .harness\units\pa-lanes-agents.md:1 — # pa-lanes-agents: facts from harness-engineering (HE), no verdict
- `docs\plan\staged\build-kit\merge-note.md` — ems 0, he 2, lib 5
  - docs\plan\staged\build-kit\merge-note.md:3 — Written 2026-12-05 by the 'build-kit-port' session (kind build-invariant, Sonnet, high), on the user's "Yes, all three" of the same day. Del...
  - docs\plan\staged\build-kit\merge-note.md:14 — / 'kit-unit.exe', 'kit-queue.exe' / **COPY** of HE's already-built programs, not built / 'C:\Users\User\Documents\projects\harness-engineeri...
- `.claude\hooks\fanout-gate.test.mjs` — ems 0, he 0, lib 5
  - .claude\hooks\fanout-gate.test.mjs:1 — // My Driver port (2026-12-05, C5): the fake root's folders are .harness/journal, .harness/briefs and .harness/ (HE: library/journal and res...
  - .claude\hooks\fanout-gate.test.mjs:177 — // the kit's measured costs) and her project, with no library/: state, briefs and her own basis under .harness/.
- `.claude\logs\creep-gate.jsonl` — ems 0, he 0, lib 5 (untracked)
  - .claude\logs\creep-gate.jsonl:178 — {"t":1796460903751,"session":"e861ff70","agent_id":null,"tu":"toolu_01UCDuEWKGK2TyND1pS6DwDT","desc":"collect: Apple iOS location energy gui...
  - .claude\logs\creep-gate.jsonl:201 — {"t":1796460948390,"session":"cc3076bf","agent_id":null,"tu":"toolu_013F5fXk9Yh8mq8qvg5DhBzg","desc":"collect: time-and-attendance pay rules...
- `.harness\units\pa-inventory.md` — ems 0, he 1, lib 4
  - .harness\units\pa-inventory.md:169 — ### B1. Installed (INSTALL-RECORD.md:13-26 items table; source root 'C:\Users\User\Documents\projects\harness-engineering\.claude', INSTALL-...
  - .harness\units\pa-inventory.md:18 — / plan-gate / PROVEN / "benefit: unmeasured"; "bad part: ld6-0129 (reasoned, unfixed per the library): the lock goes stale after a >5 s paus...
- `.harness\units\pa-rustkit.md` — ems 0, he 2, lib 3
  - .harness\units\pa-rustkit.md:1 — # pa-rustkit: facts about the harness-engineering (HE) Rust kit
  - .harness\units\pa-rustkit.md:3 — HE root: 'C:\Users\User\Documents\projects\harness-engineering'. Kit root: 'harness-kit\' (paths below relative to HE root unless shown). No...
- `docs\plan\staged\build-kit\.claude\hooks\fanout-gate.test.mjs` — ems 0, he 0, lib 5
  - docs\plan\staged\build-kit\.claude\hooks\fanout-gate.test.mjs:1 — // My Driver port (2026-12-05, C5): the fake root's folders are .harness/journal, .harness/briefs and .harness/ (HE: library/journal and res...
  - docs\plan\staged\build-kit\.claude\hooks\fanout-gate.test.mjs:177 — // the kit's measured costs) and her project, with no library/: state, briefs and her own basis under .harness/.
- `.harness\units\pa-parallel-research.md` — ems 0, he 1, lib 3
  - .harness\units\pa-parallel-research.md:3 — Root: C:\Users\User\Documents\projects\harness-engineering\harness-kit\parallel\research\ (abbreviated 'R/'). Line counts: BUILD-IN 518, a1 ...
  - .harness\units\pa-parallel-research.md:149 — ## PART C. Lookups (bash library/lookup.sh -f <id> from HE root; 20 ids)
- `docs\harness\GIT-INIT.md` — ems 0, he 4, lib 0
  - docs\harness\GIT-INIT.md:6 — Commit identity: copied from the user's harness-engineering repository config (user.name and user.email, local scope) into this repository's...
  - docs\harness\GIT-INIT.md:49 — .../harness-engineering/.claude/agents/lean-run.md /    8 +
- `docs\harness\PARALLEL-AUDIT.md` — ems 0, he 2, lib 2
  - docs\harness\PARALLEL-AUDIT.md:1 — # Parallelisation and token audit: harness-engineering parts not installed in My Driver
  - docs\harness\PARALLEL-AUDIT.md:3 — Deliverable of the 'analyse: parallel-audit' session, 2026-12-05. Nothing was installed, staged, built or run. HE = 'C:\Users\User\Documents...
- `docs\plan\briefs\03-harness-install.md` — ems 0, he 3, lib 1
  - docs\plan\briefs\03-harness-install.md:27 — You are a fresh session with no other context. 'My Driver' is a new Rust project for households that employ a driver. Its sessions will run ...
  - docs\plan\briefs\03-harness-install.md:33 — 1. The 'harness-engineering' repo is the single source of truth. Only components its inventory marks PROVEN are installed. No experimentatio...
- `.claude\hooks\fanout-gate.mjs` — ems 0, he 0, lib 3
  - .claude\hooks\fanout-gate.mjs:2 — // the record book is the .harness/journal/*.jsonl lines (not library/journal); a bare brief name is looked up in .harness/.
  - .claude\hooks\fanout-gate.mjs:3 — // The comments below are HE's original text and still say research-tree/build and library/journal.
- `.claude\hooks\window-ceiling.test.mjs` — ems 0, he 0, lib 3
  - .claude\hooks\window-ceiling.test.mjs:157 — ['Read', { file_path: ROOT + '/library/INDEX.md' }],
  - .claude\hooks\window-ceiling.test.mjs:161 — ['Edit', { file_path: ROOT + '/library/journal/2026-11-24/r57.jsonl', old_string: 'a', new_string: 'b' }],
- `.harness\units\replan-briefs-b.md` — ems 3, he 0, lib 0
  - .harness\units\replan-briefs-b.md:12 — 3. Inputs (L35-48). EMS root (L37): 'C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\' (the live main code EI us...
  - .harness\units\replan-briefs-b.md:109 — 3. Inputs (L99-106): five deliverables in full: 'EMS-PORT-LEDGER.md', 'EMS-GAP-SCAN.md', 'design\MOVEMENT-INTEGRITY.md', 'design\WORK-PAY-RE...
- `CLAUDE.md` — ems 0, he 3, lib 0
  - CLAUDE.md:11 — - The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation.
  - CLAUDE.md:12 — - From EMS only its orchestration document is taken; where it conflicts with harness-engineering, harness-engineering wins.
- `docs\harness\INSTALL-RECORD.md` — ems 0, he 2, lib 1
  - docs\harness\INSTALL-RECORD.md:11 — SHA-256. Source root 'C:\Users\User\Documents\projects\harness-engineering\.claude'; destination root 'C:\Users\User\OneDrive\Documents\My D...
  - docs\harness\INSTALL-RECORD.md:172 — / 15 / '.harness\bin\kit-unit.exe' / 2162176 / '03026163C0ABF5635037AEE021BB1743438085B1555EE8391BDB50158809A83C' / source = copy of HE's bu...
- `docs\harness\reviews\install-audit.md` — ems 0, he 2, lib 1
  - docs\harness\reviews\install-audit.md:25 — / 7 skills, source repo, WIDTHS / clean / 'git status --short .claude/skills' empty and 'git diff HEAD --stat' empty for skills. Source repo...
  - docs\harness\reviews\install-audit.md:67 — - O4. The folder 'C:\Users\User\Documents\projects\onrecord-blind-sealed' has a directory timestamp of 2026-12-05 00:07 (+0500 local); it is...
- `docs\harness\reviews\work\audit-blocks.md` — ems 0, he 2, lib 1
  - docs\harness\reviews\work\audit-blocks.md:3 — Source = 'C:\Users\User\Documents\projects\harness-engineering\.claude\' (inventory block text: 'docs\scout\harness-inventory.md'). Destinat...
  - docs\harness\reviews\work\audit-blocks.md:95 — / Ref / Source ('harness-engineering\.claude\hooks\record-guard.mjs') / Destination /
- `docs\learning\P31-learning-record.md` — ems 0, he 0, lib 3
  - docs\learning\P31-learning-record.md:25 — / 12 / H3 documentation: overview, indexing, resolution table, aggregation (Uber / H3 project); S2 Geometry: overview, cell hierarchy, cell ...
  - docs\learning\P31-learning-record.md:29 — / 16 / Apple Location and Maps Programming Guide (archived 2016): Region Monitoring; Getting the User's Location (Apple); Wikipedia "Point i...
- `docs\plan\briefs\02-git-init.md` — ems 0, he 3, lib 0
  - docs\plan\briefs\02-git-init.md:27 — You are a fresh session with no other context. 'My Driver' is a new Rust project for households that employ a driver. Its harness (Claude Co...
  - docs\plan\briefs\02-git-init.md:49 — 5. Commit with message 'Initial commit: My Driver before harness install' and this trailer line: 'Co-Authored-By: Claude Haiku 5.5 <noreply@...
- `docs\plan\briefs\04-install-audit.md` — ems 0, he 3, lib 0
  - docs\plan\briefs\04-install-audit.md:27 — You are a fresh session with no other context. 'My Driver' ('C:\Users\User\OneDrive\Documents\My Driver') is a new Rust project. An installe...
  - docs\plan\briefs\04-install-audit.md:31 — 1. The 'harness-engineering' repo is the single source of truth; only components its inventory marks PROVEN may be installed. No experimenta...
- `docs\plan\briefs\09-handover-feed.md` — ems 0, he 3, lib 0
  - docs\plan\briefs\09-handover-feed.md:25 — You are a fresh session with no other context. 'My Driver' ('C:\Users\User\OneDrive\Documents\My Driver') is a new Rust project run by singl...
  - docs\plan\briefs\09-handover-feed.md:33 — 1. The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation. **This hook is no...
- `docs\plan\staged\build-kit\.claude\hooks\fanout-gate.mjs` — ems 0, he 0, lib 3
  - docs\plan\staged\build-kit\.claude\hooks\fanout-gate.mjs:2 — // the record book is the .harness/journal/*.jsonl lines (not library/journal); a bare brief name is looked up in .harness/.
  - docs\plan\staged\build-kit\.claude\hooks\fanout-gate.mjs:3 — // The comments below are HE's original text and still say research-tree/build and library/journal.
- `docs\plan\staged\enforce\CLAUDE.md` — ems 0, he 3, lib 0
  - docs\plan\staged\enforce\CLAUDE.md:11 — - The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation.
  - docs\plan\staged\enforce\CLAUDE.md:12 — - From EMS only its orchestration document is taken; where it conflicts with harness-engineering, harness-engineering wins.
- `docs\plan\staged\handover\CLAUDE.md` — ems 0, he 3, lib 0
  - docs\plan\staged\handover\CLAUDE.md:11 — - The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation.
  - docs\plan\staged\handover\CLAUDE.md:12 — - From EMS only its orchestration document is taken; where it conflicts with harness-engineering, harness-engineering wins.
- `docs\plan\staged\harness\.claude\hooks\window-ceiling.test.mjs` — ems 0, he 0, lib 3
  - docs\plan\staged\harness\.claude\hooks\window-ceiling.test.mjs:157 — ['Read', { file_path: ROOT + '/library/INDEX.md' }],
  - docs\plan\staged\harness\.claude\hooks\window-ceiling.test.mjs:161 — ['Edit', { file_path: ROOT + '/library/journal/2026-11-24/r57.jsonl', old_string: 'a', new_string: 'b' }],
- `docs\plan\work\product\digest-rules.md` — ems 0, he 3, lib 0
  - docs\plan\work\product\digest-rules.md:204 — - L11 harness-engineering is single source of truth; only PROVEN components installed; no experimentation.
  - docs\plan\work\product\digest-rules.md:225 — Copy this file's body into the briefs folder the orchestrator names ('docs\plan\briefs\' for the setup phase; '.harness\briefs\' is harness-...
- `docs\scout\rust-skills-evaluation.md` — ems 0, he 3, lib 0
  - docs\scout\rust-skills-evaluation.md:5 — **Scope limit applied (from the user, relayed by the orchestrator):** only Rust language and engineering guidance is imported. Process, work...
  - docs\scout\rust-skills-evaluation.md:168 — Kept deliberately: the technical "Trace Down" sections (design choice to Rust construct), "Thinking Prompt" questions (Rust design heuristic...
- `.harness\ORCHESTRATOR-STATE.md` — ems 1, he 1, lib 0
  - .harness\ORCHESTRATOR-STATE.md:19 — "I'm not going to be building this app by myself ... we're only going to be doing the part of planning everything out, making everything cle...
  - .harness\ORCHESTRATOR-STATE.md:39 — 2. When the scan is DONE: a self-containment pass (Sonnet helpers or one Opus planner session, by size): copy into the repo, or rewrite, any...
- `.harness\units\pa-parallel.md` — ems 0, he 1, lib 1
  - .harness\units\pa-parallel.md:3 — HE = C:\Users\User\Documents\projects\harness-engineering. SP = harness-kit\parallel\SPEEDUPS.md. DR = harness-kit\parallel\DECISION-RULE-v2...
  - .harness\units\pa-parallel.md:168 — - Did not run PT or any HE program other than lookup.sh.
- `docs\harness\ENFORCEMENT-MATRIX.md` — ems 0, he 1, lib 1
  - docs\harness\ENFORCEMENT-MATRIX.md:47 — / §1.D1 / HE single source of truth; only PROVEN installed; no experimentation / C / 'CLAUDE.md' line (the harness-engineering bullet of "Th...
  - docs\harness\ENFORCEMENT-MATRIX.md:32 — 4. CR's owner escape ('owner: r57-NNNN', CR:219-227) reads 'library/journal', which is absent: the escape never fires. Its refusal text says...
- `docs\harness\reviews\enforce-review.md` — ems 0, he 1, lib 1
  - docs\harness\reviews\enforce-review.md:69 — **3.3 Mechanical gaps: does a PROVEN harness-engineering component exist that was simply not installed?**
  - docs\harness\reviews\enforce-review.md:74 — / 77 M cap, limit line, meter read before a wave (C11, §5, C20) / **Yes: fanout-gate** (HI §2.2, status PROVEN), left out by decision C6. Po...
- `docs\plan\briefs\06-enforce-wire.md` — ems 0, he 2, lib 0
  - docs\plan\briefs\06-enforce-wire.md:27 — You are a fresh session with no other context. 'My Driver' ('C:\Users\User\OneDrive\Documents\My Driver') is a new Rust project run by singl...
  - docs\plan\briefs\06-enforce-wire.md:33 — 1. The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation. You add no hook, ...
- `docs\plan\briefs\07-enforce-review.md` — ems 0, he 2, lib 0
  - docs\plan\briefs\07-enforce-review.md:25 — You are a fresh session with no other context. 'My Driver' ('C:\Users\User\OneDrive\Documents\My Driver') is a new Rust project run by singl...
  - docs\plan\briefs\07-enforce-review.md:29 — 1. The 'harness-engineering' repo is the single source of truth; only PROVEN components are installed; no experimentation (so no new hook ma...
- `docs\plan\briefs\P06-ems-gap-scan.md` — ems 2, he 0, lib 0
  - docs\plan\briefs\P06-ems-gap-scan.md:37 — The EMS code, **read only**, at 'C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\' (the live main code EI used, ...
- `docs\plan\product-timeline.md` — ems 2, he 0, lib 0
  - docs\plan\product-timeline.md:71 — > First countries Pakistan and English and Urdu should both be available, but English will be the primary language. Most of the people are o...
- `docs\plan\staged\worker-skills\merge-note.md` — ems 0, he 2, lib 0
  - docs\plan\staged\worker-skills\merge-note.md:3 — Written by session 'build: worker-skills', 2026-12-05. Read first: 'docs\orchestration\ORCHESTRATION.md' in full (357 lines). Hook read: '.c...
  - docs\plan\staged\worker-skills\merge-note.md:43 — HE's log shows U1 doing both ('C:\Users\User\Documents\projects\harness-engineering\.claude\logs\unit-gate.jsonl', deny lines for U1 skill f...
- `docs\scout\context-pruning.md` — ems 0, he 2, lib 0
  - docs\scout\context-pruning.md:58 — All from the official docs under 'https://code.claude.com/docs/en/' (settings-reference, permissions, mcp, managed-mcp, plugins/loading, ski...
  - docs\scout\context-pruning.md:67 — / 'skillListingMaxDescChars' / Positive integer, default 1536, cuts each listing entry. 'skillOverrides' does **not** apply to plugin skills...
- `.claude\hooks\creep-gate.mjs` — ems 0, he 0, lib 1
  - .claude\hooks\creep-gate.mjs:82 — const isContext = (p) => /^library\//.test(norm(p)) // /(^/\/)(claude/agents/start-here/index)\.md$/.test(norm(p));
- `.claude\hooks\read-gate.mjs` — ems 0, he 1, lib 0
  - .claude\hooks\read-gate.mjs:2 — // harness-engineering that is rated PROVEN refuses a session's calls until it has read its rules (library-start and
- `.claude\hooks\tier-routes.json` — ems 0, he 1, lib 0
  - .claude\hooks\tier-routes.json:4 — "source": "docs/orchestration/ORCHESTRATION.md section 3 (routing as applied) and section 16 A1-A11; finalised by session 06 (enforce-wire)....
- `.claude\hooks\unit-gate.test.mjs` — ems 0, he 1, lib 0
  - .claude\hooks\unit-gate.test.mjs:157 — deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: 'C:/Users/User/Documents/projects/harness-engineering' }), 'op...
- `.claude\skills\rust-security-audit\SKILL.md` — ems 0, he 0, lib 1
  - .claude\skills\rust-security-audit\SKILL.md:462 — '--all-targets' covers the library, binaries, examples, tests, and benches.
- `.harness\units\P26-R4-ems-money.md` — ems 1, he 0, lib 0
  - .harness\units\P26-R4-ems-money.md:3 — EMS root: 'C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\' (from 'docs\product\EMS-GAP-SCAN.md' line 3). Paths...
- `docs\harness\BRIEF-TEMPLATE.md` — ems 0, he 1, lib 0
  - docs\harness\BRIEF-TEMPLATE.md:3 — Copy this file's body into the briefs folder the orchestrator names ('docs\plan\briefs\' for the setup phase; '.harness\briefs\' is harness-...
- `docs\harness\reviews\build-kit-review.md` — ems 0, he 1, lib 0
  - docs\harness\reviews\build-kit-review.md:81 — - I did not run 'kit-unit' or 'kit-queue' at all. No process I started is still running. Nothing was placed or edited under '.claude\', in t...
- `docs\learning\P21-learning-record.md` — ems 0, he 0, lib 1
  - docs\learning\P21-learning-record.md:26 — / 16 / Apple Energy Efficiency Guide for iOS Apps: Reduce Location Accuracy and Duration; Core Location articles: Handling location updates ...
- `docs\learning\P38-learning-record.md` — ems 0, he 0, lib 1 (untracked)
  - docs\learning\P38-learning-record.md:25 — / 11 / Energy Efficiency Guide for iOS Apps (archived, updated 2016-09-13): Location best practices; Motion best practices; Work less in the...
- `docs\orchestration\reviews\work\headings-harness.md` — ems 0, he 1, lib 0
  - docs\orchestration\reviews\work\headings-harness.md:148 — / research-tree/ORCHESTRATION.md / L27-29 / numbered rule: 4. Hand-over. The root at W about 129 K / H4-8 (ledger L191) / superseded by harn...
- `docs\orchestration\work\checklist-ems-design.md` — ems 1, he 0, lib 0 (untracked)
  - docs\orchestration\work\checklist-ems-design.md:154 — - E153 L366-367 / item / §5.1 line / PROJECT CONTEXT header; Repo C:\Users\User\Documents\projects\EMS_workshop1
- `docs\orchestration\work\checklist-harness.md` — ems 0, he 1, lib 0 (untracked)
  - docs\orchestration\work\checklist-harness.md:1 — # Checklist: harness-engineering (ids and line ranges only)
- `docs\orchestration\work\checklist-ship-plan.md` — ems 1, he 0, lib 0 (untracked)
  - docs\orchestration\work\checklist-ship-plan.md:96 — - L1725-1738 / item / §7.4 / S92 **Gates.** 'bash C:/Users/User/Documents/projects/EMS_workshop1/docs/program/lab/ff-gates.sh
- `docs\plan\staged\build-kit\.claude\hooks\unit-gate.test.mjs` — ems 0, he 1, lib 0
  - docs\plan\staged\build-kit\.claude\hooks\unit-gate.test.mjs:157 — deny(run(fx, start(fx, 'build-invariant: Rust relay', relayPrompt(fx, { copy: 'C:/Users/User/Documents/projects/harness-engineering' }), 'op...
- `docs\plan\staged\build-kit\tools\landing-check.mjs` — ems 0, he 1, lib 0
  - docs\plan\staged\build-kit\tools\landing-check.mjs:2 — // NEW CODE, written 2026-12-05 for this project; NOT a port of harness-engineering. HE's own check
- `docs\plan\staged\enforce\.claude\hooks\tier-routes.json` — ems 0, he 1, lib 0
  - docs\plan\staged\enforce\.claude\hooks\tier-routes.json:4 — "source": "docs/orchestration/ORCHESTRATION.md section 3 (routing as applied) and section 16 A1-A11; finalised by session 06 (enforce-wire)....
- `docs\plan\staged\enforce\tier-routes.rollback.json` — ems 0, he 1, lib 0
  - docs\plan\staged\enforce\tier-routes.rollback.json:4 — "source": "docs/plan/session-timeline.md Part 1 §1.1 (interim; finalised by session 06). Shape copied from harness-engineering .claude/hooks...
- `docs\plan\staged\harness\.claude\hooks\tier-routes.json` — ems 0, he 1, lib 0
  - docs\plan\staged\harness\.claude\hooks\tier-routes.json:4 — "source": "docs/plan/session-timeline.md Part 1 §1.1 (interim; finalised by session 06). Shape copied from harness-engineering .claude/hooks...
- `docs\plan\staged\harness\PLACEMENT.md` — ems 0, he 0, lib 1
  - docs\plan\staged\harness\PLACEMENT.md:53 — - **State files.** count-gate reads '.harness\WIDTHS.md' (L47, edited path) and Claude Code's own transcript layout ('<projects dir>\<sessio...
- `docs\plan\staged\read-gate\merge-note.md` — ems 0, he 1, lib 0
  - docs\plan\staged\read-gate\merge-note.md:7 — **New code, not a PROVEN port.** Searched 'docs\scout\harness-inventory.md' (by search, not whole) and the source repo 'C:\Users\User\Docume...
- `docs\plan\staged\read-gate\read-gate.mjs` — ems 0, he 1, lib 0
  - docs\plan\staged\read-gate\read-gate.mjs:2 — // harness-engineering that is rated PROVEN refuses a session's calls until it has read its rules (library-start and
- `docs\plan\work\product\digest-ems-inventory.md` — ems 1, he 0, lib 0
  - docs\plan\work\product\digest-ems-inventory.md:3 — All numbers are line numbers in the source file ("L"). "§" = section number in the source. "B1.x" etc = Part B entry ids. Facts only. EMS = ...
- `docs\product\design\PAY-LEDGER.md` — ems 1, he 0, lib 0
  - docs\product\design\PAY-LEDGER.md:13 — The user's answer A5 is "Yes, the app will hold and pay money ... The EMS workshop 1, the pay releasing and the payrolls, etc. They're part ...
- `docs\product\EMS-GAP-SCAN.md` — ems 1, he 0, lib 0
  - docs\product\EMS-GAP-SCAN.md:3 — Author: session 'build: ems-gap-scan' (Sonnet, high), 2026-12-05. Read-only scan of the EMS repository at 'C:\Users\User\Documents\projects\...
- `docs\product\EMS-PORT-LEDGER.md` — ems 0, he 0, lib 1
  - docs\product\EMS-PORT-LEDGER.md:75 — / S1-04 / §1 Mobile / L96 / Expo/React Native Android-only app with expo-location, task-manager, battery, netinfo, image-picker, compressor,...
- `docs\product\work\P01\part1.md` — ems 0, he 0, lib 1
  - docs\product\work\P01\part1.md:8 — / S1-04 / §1 Mobile / L96 / Expo/React Native Android-only app with expo-location, task-manager, battery, netinfo, image-picker, compressor,...
- `docs\research\market-landscape.md` — ems 0, he 0, lib 1
  - docs\research\market-landscape.md:325 — - **iOS:** up to 20 monitored regions per app https://developer.apple.com/tutorials/data/documentation/corelocation/cllocationmanager/startm...
- `tools\landing-check.mjs` — ems 0, he 1, lib 0
  - tools\landing-check.mjs:2 — // NEW CODE, written 2026-12-05 for this project; NOT a port of harness-engineering. HE's own check

## B. Absolute paths to this PC

Pattern: drive letter plus `\Users\` or `/Users/` followed by a path; also checked `%USERPROFILE%`, `$env:USERPROFILE`, `$HOME`, `~\.claude`, `os.homedir`. Results: 138 files outside `.claude\logs\` with 602 matches (123 tracked, 15 untracked); in the ignored `.claude\logs\`: 545 files with 631 matches (not counted further).

Distinct path prefixes (tracked + untracked files, outside `.claude\logs\`), matches / files:
- `C:\Users\User\OneDrive` — 420 matches in 109 files
- `C:\Users\User\Documents\projects\harness-engineering` — 84 matches in 22 files
- `C:\Users\User\Documents\projects\EMS_workshop1` — 21 matches in 9 files
- `C:\Users\User\Documents\projects\` — 16 matches in 15 files
- `C:\Users\User\AppData` — 13 matches in 6 files
- `C:\Users\User\.claude\projects` — 11 matches in 9 files
- `C:\Users\User\.fixflow-cache` — 7 matches in 6 files
- `C:\Users\User\.claude\skills` — 6 matches in 2 files
- `C:\Users\User\.claude\settings.json` — 6 matches in 4 files
- `C:\Users\User\Documents\projects\harness-engineering.` — 4 matches in 4 files
- `C:\Users\User\.claude\plugins` — 2 matches in 2 files
- `C:\Users\x\OneDrive` — 2 matches in 2 files
- `C:\Users\...` — 1 matches in 1 files
- `C:\Users\User\Documents\projects\hb` — 1 matches in 1 files
- `C:\Users\User\Documents\projects\onrecord-blind-sealed` — 1 matches in 1 files
- `C:\Users\User\.cargo` — 1 matches in 1 files
- `C:\Users\User\Documents\projects\EMS_workshop` — 1 matches in 1 files
- `C:\Users\User\.fixflo…` — 1 matches in 1 files
- `C:\Users\User\Docum…` — 1 matches in 1 files
- `C:\Users\User\.claude\` — 1 matches in 1 files
- `C:\Users\User\Documents` — 1 matches in 1 files
- `C:\Users\User\Downloads` — 1 matches in 1 files

Reading the prefixes. (a) `C:\Users\User\OneDrive\Documents\My Driver` (the regex cuts at the space, shown as `...OneDrive` / `...\My`): this repo's own root written as an absolute path; the content it points at is in the repo under the same relative path. (b) `C:\Users\User\Documents\projects\harness-engineering` and `...\EMS_workshop1`: the two outside repositories; content not in repo except the copies under `docs\orchestration\source\`. (c) `C:\Users\User\.claude\projects` (Claude Code transcripts on this PC), `C:\Users\User\.claude\skills`, `...\plugins`, `...\settings.json` (user-level), `C:\Users\User\.fixflow-cache`, `C:\Users\User\AppData`, `C:\Users\User\.cargo`: this PC only; not in repo. (d) Truncated or example forms (`C:\Users\...`, `C:\Users\x\OneDrive`, `C:\Users\U`): placeholders in tests or prose. Other absolute paths without `\Users\`: `C:/my-driver-work/units`, `C:/my-driver-work/target-landing` (kit.json:10, landing-check.mjs:20,30, unit-gate.mjs:99), `C:/rust-work/*` and `C:/model-build/repo` (HE test fixtures: `.claude\hooks\builds.he-fixture.json:22`, unit-gate tests).

Env / home forms: `os.homedir()` is used at `.claude\hooks\count-gate.mjs:92`, `.claude\hooks\creep-gate.mjs:233`, `.claude\hooks\window-ceiling.mjs:184`, `tools\count-tokens.mjs:15` (see D). `%USERPROFILE%` / `$HOME` / `~\.claude` text: 16 files, e.g. `docs\orchestration\ORCHESTRATION-LEDGER.md:502` (`$USERPROFILE/.fixflow-cache/...`, EMS content, omitted from the document).

Per file (tracked or untracked, outside `.claude\logs\`), sorted by count: file — matches (lines); quotes (max 3 for outside-repo prefixes, max 2 otherwise).

- `docs\harness\reviews\work\audit-hashes.md` — 72; C:\Users\User\Documents\projects\harness-engineering x44, C:\Users\User\AppData x6, this-repo-abs x22
  - docs/harness/reviews/work/audit-hashes.md:25 — C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\count-gate.mjs
  - docs/harness/reviews/work/audit-hashes.md:27 — C:\Users\User\AppData\Local\Temp\claude\s\367272989171\scratchpad\audit.ps1:50
  - docs/harness/reviews/work/audit-hashes.md:33 — C:\Users\User\OneDrive\Documents\My
- `docs\scout\orchestration-doc-sources.md` — 23; C:\Users\User\Documents\projects\EMS_workshop1 x10, C:\Users\User\Documents\projects\harness-engineering x9, this-repo-abs x1, C:\Users\User\Documents x1, C:\Users\User\Documents\projects\ x1, C:\Users\User\Downloads x1
  - docs/scout/orchestration-doc-sources.md:7 — C:\Users\User\Documents\projects\EMS_workshop1
  - docs/scout/orchestration-doc-sources.md:8 — C:\Users\User\Documents\projects\harness-engineering\harness-kit\ORCHESTRATION.md
  - docs/scout/orchestration-doc-sources.md:9 — C:\Users\User\Documents\projects\EMS_workshop1\docs\ORCHESTRATION-DESIGN-2026-10.md
- `docs\plan\briefs\03-harness-install.md` — 16; this-repo-abs x11, C:\Users\User\Documents\projects\harness-engineering x1, C:\Users\User\.claude\settings.json x3, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/03-harness-install.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/03-harness-install.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/03-harness-install.md:37 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\06-enforce-wire.md` — 16; this-repo-abs x15, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/06-enforce-wire.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/06-enforce-wire.md:27 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/06-enforce-wire.md:35 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\07-enforce-review.md` — 15; this-repo-abs x14, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/07-enforce-review.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/07-enforce-review.md:25 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/07-enforce-review.md:42 — C:\Users\User\OneDrive\Documents\My
- `docs\scout\harness-inventory.md` — 15; C:\Users\User\Documents\projects\harness-engineering x7, this-repo-abs x3, C:\Users\User\.claude\skills x4, C:\Users\User\.fixflow-cache x1
  - docs/scout/harness-inventory.md:4 — C:\Users\User\Documents\projects\harness-engineering
  - docs/scout/harness-inventory.md:4 — C:\Users\User\OneDrive\Documents\My
  - docs/scout/harness-inventory.md:73 — C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/
- `docs\plan\briefs\04-install-audit.md` — 14; this-repo-abs x11, C:\Users\User\Documents\projects\harness-engineering x1, C:\Users\User\Documents\projects\ x2
  - docs/plan/briefs/04-install-audit.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/04-install-audit.md:27 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/04-install-audit.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\08-smoke-test.md` — 13; this-repo-abs x10, C:\Users\User\.claude\projects x1, C:\Users\User\.claude\plugins x1, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/08-smoke-test.md:3 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/08-smoke-test.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/08-smoke-test.md:37 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\09-handover-feed.md` — 12; this-repo-abs x10, C:\Users\User\Documents\projects\harness-engineering x1, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/09-handover-feed.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/09-handover-feed.md:25 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/09-handover-feed.md:37 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\10-handover-check.md` — 12; this-repo-abs x10, C:\Users\User\.claude\projects x1, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/10-handover-check.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/10-handover-check.md:25 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/10-handover-check.md:43 — C:\Users\User\OneDrive\Documents\My
- `.claude\settings.json` — 11; this-repo-abs x11
  - .claude/settings.json:88 — C:/Users/User/OneDrive/Documents/My
  - .claude/settings.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\build-kit\settings.proposed.json` — 11; this-repo-abs x11
  - docs/plan/staged/build-kit/settings.proposed.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/build-kit/settings.proposed.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\briefs\01-orch-doc-author.md` — 10; this-repo-abs x9, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/01-orch-doc-author.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/01-orch-doc-author.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/01-orch-doc-author.md:25 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\05-orch-doc-review.md` — 10; this-repo-abs x9, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/05-orch-doc-review.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/05-orch-doc-review.md:25 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/05-orch-doc-review.md:43 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\S1-token-counter.md` — 9; this-repo-abs x4, C:\Users\User\.claude\projects x3, C:\Users\User\Documents\projects\ x1, C:\Users\User\.claude\ x1
  - docs/plan/briefs/S1-token-counter.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/S1-token-counter.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/S1-token-counter.md:23 — C:\Users\User\OneDrive\Documents\My
- `CLAUDE.md` — 8; this-repo-abs x8
  - CLAUDE.md:7 — C:\Users\User\OneDrive\Documents\My
  - CLAUDE.md:33 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\product-timeline.md` — 8; this-repo-abs x8
  - docs/plan/product-timeline.md:144 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/product-timeline.md:324 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\handover\CLAUDE.md` — 8; this-repo-abs x8
  - docs/plan/staged/handover/CLAUDE.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/handover/CLAUDE.md:33 — C:\Users\User\OneDrive\Documents\My
- `.harness\units\pa-lanes-agents.md` — 7; C:\Users\User\Documents\projects\harness-engineering. x1, C:\Users\User\Documents\projects\harness-engineering x2, C:\Users\User\Documents\projects\hb x1, C:\Users\User\AppData x2, C:\Users\User\.claude\projects x1
  - .harness/units/pa-lanes-agents.md:3 — C:\Users\User\Documents\projects\harness-engineering.
  - .harness/units/pa-lanes-agents.md:40 — C:\\Users\\User\\Documents\\projects\\harness-engineering\\research-tree\\build\\landings\\20261124T083152Z-PC2-45712\\land-runner.
  - .harness/units/pa-lanes-agents.md:45 — C:/Users/User/Documents/projects/hb
- `docs\plan\staged\build-kit\merge-note.md` — 7; C:\Users\User\Documents\projects\harness-engineering x1, this-repo-abs x6
  - docs/plan/staged/build-kit/merge-note.md:14 — C:\Users\User\Documents\projects\harness-engineering\harness-kit\rust\target\release\
  - docs/plan/staged/build-kit/merge-note.md:22 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/build-kit/merge-note.md:22 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\build-kit\settings.before-placement.json` — 7; this-repo-abs x7
  - docs/plan/staged/build-kit/settings.before-placement.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/build-kit/settings.before-placement.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\enforce\CLAUDE.md` — 7; this-repo-abs x7
  - docs/plan/staged/enforce/CLAUDE.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/enforce/CLAUDE.md:33 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\read-gate\settings.proposed.json` — 7; this-repo-abs x7
  - docs/plan/staged/read-gate/settings.proposed.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/read-gate/settings.proposed.json:94 — C:/Users/User/OneDrive/Documents/My
- `.harness\units\pa-hooks-b.md` — 6; C:\Users\User\Documents\projects\harness-engineering. x1, C:\Users\User\Documents\projects\harness-engineering x3, C:\Users\User\.claude\skills x2
  - .harness/units/pa-hooks-b.md:3 — C:\Users\User\Documents\projects\harness-engineering.
  - .harness/units/pa-hooks-b.md:8 — C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/
  - .harness/units/pa-hooks-b.md:17 — C:/Users/User/.claude/skills/
- `docs\plan\briefs\02-git-init.md` — 6; this-repo-abs x4, C:\Users\User\Documents\projects\harness-engineering x1, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/02-git-init.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/02-git-init.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/02-git-init.md:36 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\handover\rollback\settings.v0.json` — 6; this-repo-abs x6
  - docs/plan/staged/handover/rollback/settings.v0.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/handover/rollback/settings.v0.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\read-gate\settings.before.json` — 6; this-repo-abs x6
  - docs/plan/staged/read-gate/settings.before.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/read-gate/settings.before.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\settings-merge-note.session03.md` — 6; this-repo-abs x5, C:\Users\User\.claude\settings.json x1
  - docs/plan/staged/settings-merge-note.session03.md:3 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/settings-merge-note.session03.md:7 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/settings-merge-note.session03.md:8 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\settings.proposed.json` — 6; this-repo-abs x6
  - docs/plan/staged/settings.proposed.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/settings.proposed.json:94 — C:/Users/User/OneDrive/Documents/My
- `.harness\units\pa-inventory.md` — 5; this-repo-abs x4, C:\Users\User\Documents\projects\harness-engineering x1
  - .harness/units/pa-inventory.md:3 — C:\Users\User\OneDrive\Documents\My
  - .harness/units/pa-inventory.md:52 — C:\Users\User\OneDrive\Documents\My
  - .harness/units/pa-inventory.md:169 — C:\Users\User\Documents\projects\harness-engineering\.claude
- `.harness\units\replan-briefs-b.md` — 5; C:\Users\User\Documents\projects\EMS_workshop1 x3, C:\Users\User\Documents\projects\ x1, this-repo-abs x1
  - .harness/units/replan-briefs-b.md:12 — C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\
  - .harness/units/replan-briefs-b.md:12 — C:\Users\User\Documents\projects\EMS_workshop1\
  - .harness/units/replan-briefs-b.md:37 — C:\Users\User\Documents\projects\
- `docs\plan\briefs\P21-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P21-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P21-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P22-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P22-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P22-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P23-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P23-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P23-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P24-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P24-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P24-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P25-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P25-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P25-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P26-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P26-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P26-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P27-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P27-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P27-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P28-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P28-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P28-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P29-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P29-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P29-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P30-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P30-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P30-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P31-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P31-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P31-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P32-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P32-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P32-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P33-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P33-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P33-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P34-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P34-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P34-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P35-step2.md` — 5; this-repo-abs x5
  - docs/plan/briefs/P35-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P35-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\HANDOVER-FEED.md` — 4; C:\Users\User\AppData x2, C:\Users\User\Documents\projects\ x1, C:\Users\User\.claude\projects x1
  - docs/harness/HANDOVER-FEED.md:74 — C:\Users\User\AppData\Local\Temp\claude\s\471860353218\scratchpad\logs\test1.log
  - docs/harness/HANDOVER-FEED.md:78 — C:\Users\User\AppData\Local\Temp\claude\s\471860353218\scratchpad\mutate.mjs
  - docs/harness/HANDOVER-FEED.md:104 — C:\Users\User\Documents\projects\
- `docs\harness\INSTALL-RECORD.md` — 4; C:\Users\User\Documents\projects\harness-engineering x2, this-repo-abs x2
  - docs/harness/INSTALL-RECORD.md:11 — C:\Users\User\Documents\projects\harness-engineering\.claude
  - docs/harness/INSTALL-RECORD.md:11 — C:\Users\User\OneDrive\Documents\My
  - docs/harness/INSTALL-RECORD.md:84 — C:/Users/User/OneDrive/Documents/My
- `docs\orchestration\ORCHESTRATION-LEDGER.md` — 4; C:\Users\User\Documents\projects\EMS_workshop x1, C:\Users\User\.fixflow-cache x2, C:\Users\User\Documents\projects\EMS_workshop1 x1
  - docs/orchestration/ORCHESTRATION-LEDGER.md:573 — C:\Users\User\Documents\projects\EMS_workshop
  - docs/orchestration/ORCHESTRATION-LEDGER.md:624 — C:\Users\User\.fixflow-cache\expo-src
  - docs/orchestration/ORCHESTRATION-LEDGER.md:809 — C:/Users/User/.fixflow-cache/android
- `docs\plan\briefs\P06-ems-gap-scan.md` — 4; this-repo-abs x1, C:\Users\User\Documents\projects\EMS_workshop1 x2, C:\Users\User\Documents\projects\ x1
  - docs/plan/briefs/P06-ems-gap-scan.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P06-ems-gap-scan.md:37 — C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\
  - docs/plan/briefs/P06-ems-gap-scan.md:37 — C:\Users\User\Documents\projects\EMS_workshop1\
- `docs\plan\briefs\P36-step2.md` — 4; this-repo-abs x4
  - docs/plan/briefs/P36-step2.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P36-step2.md:38 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\session-timeline.md` — 4; this-repo-abs x2, C:\Users\User\.claude\settings.json x1, C:\Users\User\Documents\projects\harness-engineering x1
  - docs/plan/session-timeline.md:3 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/session-timeline.md:85 — C:\Users\User\.claude\settings.json
  - docs/plan/session-timeline.md:254 — C:\Users\User\Documents\projects\harness-engineering
- `docs\plan\staged\enforce\settings.rollback.json` — 4; this-repo-abs x4
  - docs/plan/staged/enforce/settings.rollback.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/enforce/settings.rollback.json:94 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\handover\rollback\PLACEMENT.v1.md` — 4; this-repo-abs x4
  - docs/plan/staged/handover/rollback/PLACEMENT.v1.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/handover/rollback/PLACEMENT.v1.md:8 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\handover\settings.rollback.json` — 4; this-repo-abs x4
  - docs/plan/staged/handover/settings.rollback.json:88 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/handover/settings.rollback.json:94 — C:/Users/User/OneDrive/Documents/My
- `.harness\P21-STATE.md` — 3; this-repo-abs x3
  - .harness/P21-STATE.md:7 — C:\Users\User\OneDrive\Documents\My
  - .harness/P21-STATE.md:8 — C:\Users\User\OneDrive\Documents\My
- `.harness\units\pa-hooks-a.md` — 3; C:\Users\User\Documents\projects\harness-engineering. x1, C:\Users\User\Documents\projects\harness-engineering x2
  - .harness/units/pa-hooks-a.md:3 — C:\Users\User\Documents\projects\harness-engineering.
  - .harness/units/pa-hooks-a.md:8 — C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/
  - .harness/units/pa-hooks-a.md:48 — C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/...
- `docs\orchestration\reviews\work\headings-ems.md` — 3; C:\Users\User\.fixflo… x1, C:\Users\User\.fixflow-cache x1, C:\Users\User\Docum… x1
  - docs/orchestration/reviews/work/headings-ems.md:20 — C:\Users\User\.fixflo…
  - docs/orchestration/reviews/work/headings-ems.md:413 — C:/Users/User/.fixflow-cache/android
  - docs/orchestration/reviews/work/headings-ems.md:416 — C:/Users/User/Docum…
- `docs\plan\staged\handover\rollback\PLACEMENT.v0.md` — 3; this-repo-abs x3
  - docs/plan/staged/handover/rollback/PLACEMENT.v0.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/handover/rollback/PLACEMENT.v0.md:8 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\harness\PLACEMENT.md` — 3; this-repo-abs x2, C:\Users\User\.claude\settings.json x1
  - docs/plan/staged/harness/PLACEMENT.md:3 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/harness/PLACEMENT.md:3 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/harness/PLACEMENT.md:46 — C:\Users\User\.claude\settings.json
- `docs\plan\staged\read-gate\merge-note.md` — 3; C:\Users\User\Documents\projects\harness-engineering x1, this-repo-abs x2
  - docs/plan/staged/read-gate/merge-note.md:7 — C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\
  - docs/plan/staged/read-gate/merge-note.md:35 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/read-gate/merge-note.md:110 — C:\Users\User\OneDrive\Documents\My
- `.harness\kit.json` — 2; this-repo-abs x2
  - .harness/kit.json:4 — C:/Users/User/OneDrive/Documents/My
  - .harness/kit.json:6 — C:/Users/User/OneDrive/Documents/My
- `.harness\units\P09-r1-machinery.md` — 2 (untracked); this-repo-abs x2
  - .harness/units/P09-r1-machinery.md:3 — C:\Users\User\OneDrive\Documents\My
  - .harness/units/P09-r1-machinery.md:92 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\reviews\install-audit.md` — 2; this-repo-abs x1, C:\Users\User\Documents\projects\onrecord-blind-sealed x1
  - docs/harness/reviews/install-audit.md:38 — C:/Users/User/OneDrive/Documents/My
  - docs/harness/reviews/install-audit.md:67 — C:\Users\User\Documents\projects\onrecord-blind-sealed
- `docs\harness\reviews\read-gate-review.md` — 2; C:\Users\User\.claude\projects x1, this-repo-abs x1
  - docs/harness/reviews/read-gate-review.md:17 — C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\
  - docs/harness/reviews/read-gate-review.md:22 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\reviews\smoke-test.md` — 2; C:\Users\User\.claude\projects x1, C:\Users\User\.claude\plugins x1
  - docs/harness/reviews/smoke-test.md:5 — C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My
  - docs/harness/reviews/smoke-test.md:17 — C:\Users\User\.claude\plugins\
- `docs\harness\reviews\work\brief-probe-executor.md` — 2; this-repo-abs x2
  - docs/harness/reviews/work/brief-probe-executor.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/harness/reviews/work/brief-probe-executor.md:12 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\reviews\work\brief-probe-planner.md` — 2; this-repo-abs x2
  - docs/harness/reviews/work/brief-probe-planner.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/harness/reviews/work/brief-probe-planner.md:12 — C:\Users\User\OneDrive\Documents\My
- `docs\orchestration\work\checklist-ems-design.md` — 2 (untracked); C:\Users\User\Documents\projects\EMS_workshop1 x1, C:\Users\User\.fixflow-cache x1
  - docs/orchestration/work/checklist-ems-design.md:154 — C:\Users\User\Documents\projects\EMS_workshop1
  - docs/orchestration/work/checklist-ems-design.md:205 — C:\Users\User\.fixflow-cache\expo-src
- `docs\orchestration\work\checklist-ship-plan.md` — 2 (untracked); C:\Users\User\.fixflow-cache x1, C:\Users\User\Documents\projects\EMS_workshop1 x1
  - docs/orchestration/work/checklist-ship-plan.md:93 — C:/Users/User/.fixflow-cache/android
  - docs/orchestration/work/checklist-ship-plan.md:96 — C:/Users/User/Documents/projects/EMS_workshop1/docs/program/lab/ff-gates.sh
- `docs\plan\briefs\P01-ems-port-ledger.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P01-ems-port-ledger.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P01-ems-port-ledger.md:28 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P21-learn-location-presence.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P21-learn-location-presence.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P21-learn-location-presence.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P22-learn-location-device-integrity.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P22-learn-location-device-integrity.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P22-learn-location-device-integrity.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P23-learn-fuel-mileage.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P23-learn-fuel-mileage.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P23-learn-fuel-mileage.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P24-learn-face-checks.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P24-learn-face-checks.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P24-learn-face-checks.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P25-learn-workflow-sop.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P25-learn-workflow-sop.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P25-learn-workflow-sop.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P26-learn-pay-ledger.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P26-learn-pay-ledger.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P26-learn-pay-ledger.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P27-learn-rewards-competition.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P27-learn-rewards-competition.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P27-learn-rewards-competition.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P28-learn-privacy-law.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P28-learn-privacy-law.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P28-learn-privacy-law.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P29-learn-client-technology.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P29-learn-client-technology.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P29-learn-client-technology.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P30-learn-local-first-data.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P30-learn-local-first-data.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P30-learn-local-first-data.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P31-learn-offline-maps.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P31-learn-offline-maps.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P31-learn-offline-maps.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P32-learn-small-server.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P32-learn-small-server.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P32-learn-small-server.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P33-learn-notifications.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P33-learn-notifications.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P33-learn-notifications.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P34-learn-money-movement.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P34-learn-money-movement.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P34-learn-money-movement.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P35-learn-identity-keys.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P35-learn-identity-keys.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P35-learn-identity-keys.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P36-learn-rust-architecture.md` — 2; this-repo-abs x2
  - docs/plan/briefs/P36-learn-rust-architecture.md:1 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/briefs/P36-learn-rust-architecture.md:47 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\build-kit\.harness\kit.json` — 2; this-repo-abs x2
  - docs/plan/staged/build-kit/.harness/kit.json:4 — C:/Users/User/OneDrive/Documents/My
  - docs/plan/staged/build-kit/.harness/kit.json:6 — C:/Users/User/OneDrive/Documents/My
- `docs\plan\staged\enforce\PLACEMENT.md` — 2; this-repo-abs x2
  - docs/plan/staged/enforce/PLACEMENT.md:11 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/enforce/PLACEMENT.md:12 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\handover\PLACEMENT.md` — 2; this-repo-abs x2
  - docs/plan/staged/handover/PLACEMENT.md:7 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/handover/PLACEMENT.md:8 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\settings-merge-note.md` — 2; this-repo-abs x2
  - docs/plan/staged/settings-merge-note.md:5 — C:\Users\User\OneDrive\Documents\My
  - docs/plan/staged/settings-merge-note.md:8 — C:/Users/User/OneDrive/Documents/My
- `docs\product\work\P08\assemble.mjs` — 2; this-repo-abs x2
  - docs/product/work/P08/assemble.mjs:3 — C:/Users/User/OneDrive/Documents/My
  - docs/product/work/P08/assemble.mjs:4 — C:/Users/User/OneDrive/Documents/My
- `docs\scout\ems-feature-inventory.md` — 2; C:\Users\User\Documents\projects\EMS_workshop1 x1, C:\Users\User\.fixflow-cache x1
  - docs/scout/ems-feature-inventory.md:74 — C:\Users\User\Documents\projects\EMS_workshop1
  - docs/scout/ems-feature-inventory.md:76 — C:\Users\User\.fixflow-cache\lab\l3a\src\app-a31924a3818f
- `.claude\hooks\unit-gate.test.mjs` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - .claude/hooks/unit-gate.test.mjs:157 — C:/Users/User/Documents/projects/harness-engineering
- `.claude\hooks\window-ceiling.test.mjs` — 1; C:\Users\User\AppData x1
  - .claude/hooks/window-ceiling.test.mjs:124 — C:\\Users\\User\\AppData\\Local\\Claude-Data\\claude_x\\side-session-notes\\local_y\\note.md
- `.harness\ORCHESTRATOR-STATE.md` — 1; C:\Users\... x1
  - .harness/ORCHESTRATOR-STATE.md:39 — C:\Users\...
- `.harness\P29-STATE.md` — 1 (untracked); this-repo-abs x1
  - .harness/P29-STATE.md:14 — C:\Users\User\OneDrive\Documents\My
- `.harness\P31-STATE.md` — 1 (untracked); this-repo-abs x1
  - .harness/P31-STATE.md:140 — C:\Users\User\OneDrive\Documents\My
- `.harness\P33-STATE.md` — 1 (untracked); this-repo-abs x1
  - .harness/P33-STATE.md:5 — C:\Users\User\OneDrive\Documents\My
- `.harness\P35-STATE.md` — 1 (untracked); this-repo-abs x1
  - .harness/P35-STATE.md:135 — C:\Users\User\OneDrive\Documents\My
- `.harness\units\github-push.md` — 1 (untracked); this-repo-abs x1
  - .harness/units/github-push.md:1 — C:\Users\User\OneDrive\Documents\My
- `.harness\units\P09-r3-definition.md` — 1 (untracked); this-repo-abs x1
  - .harness/units/P09-r3-definition.md:3 — C:\Users\User\OneDrive\Documents\My
- `.harness\units\P26-R4-ems-money.md` — 1; C:\Users\User\Documents\projects\EMS_workshop1 x1
  - .harness/units/P26-R4-ems-money.md:3 — C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\
- `.harness\units\pa-parallel-research.md` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - .harness/units/pa-parallel-research.md:3 — C:\Users\User\Documents\projects\harness-engineering\harness-kit\parallel\research\
- `.harness\units\pa-parallel.md` — 1; C:\Users\User\Documents\projects\harness-engineering. x1
  - .harness/units/pa-parallel.md:3 — C:\Users\User\Documents\projects\harness-engineering.
- `.harness\units\pa-rustkit.md` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - .harness/units/pa-rustkit.md:3 — C:\Users\User\Documents\projects\harness-engineering
- `.harness\units\replan-briefs-a.md` — 1; this-repo-abs x1
  - .harness/units/replan-briefs-a.md:10 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\adr\ADR-001-client-technology.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/adr/ADR-001-client-technology.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\adr\ADR-003-offline-maps.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/adr/ADR-003-offline-maps.md:3 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\adr\ADR-008-driving-telematics.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/adr/ADR-008-driving-telematics.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\adr\ADR-010-device-integrity.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/adr/ADR-010-device-integrity.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\ARCHITECTURE.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/ARCHITECTURE.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\architecture\work\P36\source-lines.md` — 1 (untracked); this-repo-abs x1
  - docs/architecture/work/P36/source-lines.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\HANDOVER-TEMPLATE.md` — 1; this-repo-abs x1
  - docs/harness/HANDOVER-TEMPLATE.md:3 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\PARALLEL-AUDIT.md` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - docs/harness/PARALLEL-AUDIT.md:3 — C:\Users\User\Documents\projects\harness-engineering
- `docs\harness\reviews\handover-check.md` — 1; this-repo-abs x1
  - docs/harness/reviews/handover-check.md:24 — C:/Users/User/OneDrive/Documents/My
- `docs\harness\reviews\read-gate-live-check.md` — 1; this-repo-abs x1
  - docs/harness/reviews/read-gate-live-check.md:27 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\reviews\work\audit-blocks.md` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - docs/harness/reviews/work/audit-blocks.md:3 — C:\Users\User\Documents\projects\harness-engineering\.claude\
- `docs\harness\reviews\work\probe-executor.md` — 1; this-repo-abs x1
  - docs/harness/reviews/work/probe-executor.md:5 — C:\Users\User\OneDrive\Documents\My
- `docs\harness\TOKEN-COUNT-SELFCHECK.md` — 1; C:\Users\User\.claude\projects x1
  - docs/harness/TOKEN-COUNT-SELFCHECK.md:4 — C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\b2ef41a1-37ec-48e9-99ac-364de2c495df\subagents\agent-a
- `docs\harness\TOOLS-INVENTORY.md` — 1; C:\Users\User\.cargo x1
  - docs/harness/TOOLS-INVENTORY.md:36 — C:\Users\User\.cargo\bin\cargo-tauri.exe
- `docs\learning\P36-learning-record.md` — 1; C:\Users\User\AppData x1
  - docs/learning/P36-learning-record.md:82 — C:\Users\User\AppData\Local\Temp\claude\s\244877894943\scratchpad\ddd.txt
- `docs\orchestration\ORCHESTRATION.md` — 1; this-repo-abs x1
  - docs/orchestration/ORCHESTRATION.md:23 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P08-product-definition.md` — 1; this-repo-abs x1
  - docs/plan/briefs/P08-product-definition.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P11-ledger-gap-review.md` — 1; this-repo-abs x1
  - docs/plan/briefs/P11-ledger-gap-review.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P12-design-review-all.md` — 1; this-repo-abs x1
  - docs/plan/briefs/P12-design-review-all.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\briefs\P19-final-and-adr-review.md` — 1; this-repo-abs x1
  - docs/plan/briefs/P19-final-and-adr-review.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\plan\staged\build-kit\.claude\hooks\unit-gate.test.mjs` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - docs/plan/staged/build-kit/.claude/hooks/unit-gate.test.mjs:157 — C:/Users/User/Documents/projects/harness-engineering
- `docs\plan\staged\build-kit\tools\landing-check.test.mjs` — 1; C:\Users\x\OneDrive x1
  - docs/plan/staged/build-kit/tools/landing-check.test.mjs:174 — C:/Users/x/OneDrive/Documents/target
- `docs\plan\staged\harness\.claude\hooks\window-ceiling.test.mjs` — 1; C:\Users\User\AppData x1
  - docs/plan/staged/harness/.claude/hooks/window-ceiling.test.mjs:124 — C:\\Users\\User\\AppData\\Local\\Claude-Data\\claude_x\\side-session-notes\\local_y\\note.md
- `docs\plan\staged\worker-skills\merge-note.md` — 1; C:\Users\User\Documents\projects\harness-engineering x1
  - docs/plan/staged/worker-skills/merge-note.md:43 — C:\Users\User\Documents\projects\harness-engineering\.claude\logs\unit-gate.jsonl
- `docs\plan\work\product\digest-rules.md` — 1; this-repo-abs x1
  - docs/plan/work/product/digest-rules.md:298 — C:\Users\User\OneDrive\Documents\My
- `docs\product\design\PRIVACY.md` — 1; this-repo-abs x1
  - docs/product/design/PRIVACY.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\product\EMS-GAP-SCAN.md` — 1; C:\Users\User\Documents\projects\EMS_workshop1 x1
  - docs/product/EMS-GAP-SCAN.md:3 — C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\
- `docs\product\reviews\P12-design-review-all.md` — 1; this-repo-abs x1
  - docs/product/reviews/P12-design-review-all.md:1 — C:\Users\User\OneDrive\Documents\My
- `docs\scout\rust-skills-evaluation.md` — 1; this-repo-abs x1
  - docs/scout/rust-skills-evaluation.md:126 — C:\Users\User\OneDrive\Documents\My
- `tools\landing-check.test.mjs` — 1; C:\Users\x\OneDrive x1
  - tools/landing-check.test.mjs:174 — C:/Users/x/OneDrive/Documents/target
- `tools\wake-on-idle.ps1` — 1; C:\Users\User\.claude\projects x1
  - tools/wake-on-idle.ps1:17 — C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver

`.claude\logs\` (ignored, runtime): 545 files, 631 matches; prefixes `C:\Users\User\.claude\projects` (transcript paths) and `C:\Users\User\OneDrive\Documents\My Driver`. Example: `.claude\logs\read-gate-state\*` and `.claude\logs\*.jsonl` (written by the hooks on this PC).

## C. Citations whose content may live only outside the repo

### C1. Record ids

Pattern: `(r57|r58|t7|t8|t9|hc1|lb7|a1|b1|lf|wk1|fp1)-NNNN`. Found 382 distinct ids in 159 files, 3081 occurrences. In-repo basis files: `docs\orchestration\source\harness-engineering\harness-kit\basis.json` (110 lines, 18 distinct ids), `.harness\journal\basis.jsonl` (18 lines; the same 18 ids), staged copy `docs\plan\staged\build-kit\.harness\journal\basis.jsonl`. (`.harness\basis.json` does not exist.) The HE record book that holds the other records (`library/`, `bash library/lookup.sh -f <id>`) is not in the repo (`ORCHESTRATION.md:21` says so).

Per prefix: distinct ids / of those in a basis file / also named in a `source\` copy / also named in `docs\scout\harness-inventory.md` / total occurrences:
- a1-: 4 distinct; in basis 0; named in source copies 2; named in harness-inventory.md 1; 7 occurrences
- b1-: 9 distinct; in basis 0; named in source copies 1; named in harness-inventory.md 8; 19 occurrences
- fp1-: 7 distinct; in basis 0; named in source copies 0; named in harness-inventory.md 6; 67 occurrences
- hc1-: 17 distinct; in basis 2; named in source copies 3; named in harness-inventory.md 17; 391 occurrences
- lb7-: 18 distinct; in basis 0; named in source copies 0; named in harness-inventory.md 18; 107 occurrences
- lf-: 15 distinct; in basis 0; named in source copies 0; named in harness-inventory.md 15; 47 occurrences
- r57-: 161 distinct; in basis 9; named in source copies 67; named in harness-inventory.md 124; 1396 occurrences
- r58-: 93 distinct; in basis 2; named in source copies 2; named in harness-inventory.md 88; 575 occurrences
- t7-: 34 distinct; in basis 3; named in source copies 9; named in harness-inventory.md 34; 192 occurrences
- t8-: 20 distinct; in basis 1; named in source copies 3; named in harness-inventory.md 20; 214 occurrences
- t9-: 3 distinct; in basis 1; named in source copies 1; named in harness-inventory.md 3; 61 occurrences
- wk1-: 1 distinct; in basis 0; named in source copies 0; named in harness-inventory.md 1; 5 occurrences
- Total: 382 distinct; in basis 18; NOT in any basis file 364.
- Of the 364 ids not in a basis file: 70 are named in the `source\` copies (as citations such as `[observed, r57-0008]`), 317 are named in `docs\scout\harness-inventory.md` (the HI scout report; it carries the id and the scout's rating or restatement, not the record text), 26 are named in neither.
- `docs\orchestration\ORCHESTRATION.md` itself cites 79 distinct ids; 17 are in a basis file (t9-0102, hc1-0104, r57-0210, r57-0115, t7-0602, r58-0102, r57-0173, r58-0104, hc1-0110, r57-0614, r57-0184, r57-0171, r57-0139, t8-0107, r57-0170, r57-0604, t7-0608); 62 are not.

Ids IN a basis file (claim text in repo): hc1-0104, hc1-0110, r57-0115, r57-0139, r57-0170, r57-0171, r57-0173, r57-0184, r57-0210, r57-0604, r57-0614, r58-0102, r58-0104, t7-0111, t7-0602, t7-0608, t8-0107, t9-0102.

Ids NOT in a basis file (claim text not in repo; the in-repo trace is a citation only), by prefix:
- a1- (4): a1-0327, a1-0410, a1-0500, a1-0501
- b1- (9): b1-0102, b1-0103, b1-0104, b1-0105, b1-0106, b1-0107, b1-0108, b1-0123, b1-0125
- fp1- (7): fp1-0002, fp1-0003, fp1-0004, fp1-0011, fp1-0013, fp1-0014, fp1-0600
- hc1- (15): hc1-0100, hc1-0101, hc1-0102, hc1-0103, hc1-0105, hc1-0106, hc1-0107, hc1-0108, hc1-0109, hc1-0111, hc1-0112, hc1-0500, hc1-0501, hc1-0502, hc1-0503
- lb7- (18): lb7-0103, lb7-0104, lb7-0117, lb7-0118, lb7-0119, lb7-0120, lb7-0122, lb7-0123, lb7-0132, lb7-0134, lb7-0135, lb7-0136, lb7-0137, lb7-0503, lb7-0507, lb7-0509, lb7-0600, lb7-0601
- lf- (15): lf-0101, lf-0102, lf-0103, lf-0104, lf-0105, lf-0107, lf-0600, lf-0800, lf-0801, lf-0802, lf-0803, lf-0804, lf-0805, lf-0806, lf-0807
- r57- (152): r57-0001, r57-0002, r57-0003, r57-0004, r57-0005, r57-0006, r57-0007, r57-0008, r57-0009, r57-0014, r57-0015, r57-0017, r57-0018, r57-0019, r57-0021, r57-0024, r57-0025, r57-0026, r57-0027, r57-0028, r57-0029, r57-0030, r57-0032, r57-0033, r57-0034, r57-0035, r57-0036, r57-0037, r57-0038, r57-0039, r57-0040, r57-0041, r57-0042, r57-0055, r57-0056, r57-0062, r57-0063, r57-0066, r57-0071, r57-0072, r57-0082, r57-0083, r57-0084, r57-0087, r57-0089, r57-0091, r57-0092, r57-0095, r57-0096, r57-0098, r57-0099, r57-0102, r57-0103, r57-0104, r57-0105, r57-0106, r57-0107, r57-0108, r57-0109, r57-0110, r57-0116, r57-0118, r57-0119, r57-0120, r57-0122, r57-0123, r57-0126, r57-0127, r57-0128, r57-0130, r57-0134, r57-0135, r57-0150, r57-0151, r57-0152, r57-0154, r57-0155, r57-0156, r57-0157, r57-0158, r57-0159, r57-0160, r57-0161, r57-0164, r57-0165, r57-0166, r57-0167, r57-0168, r57-0172, r57-0175, r57-0176, r57-0177, r57-0178, r57-0179, r57-0182, r57-0183, r57-0185, r57-0188, r57-0190, r57-0191, r57-0193, r57-0201, r57-0206, r57-0207, r57-0208, r57-0305, r57-0323, r57-0401, r57-0403, r57-0404, r57-0405, r57-0408, r57-0413, r57-0414, r57-0415, r57-0416, r57-0417, r57-0418, r57-0421, r57-0422, r57-0424, r57-0504, r57-0507, r57-0511, r57-0515, r57-0516, r57-0517, r57-0518, r57-0535, r57-0602, r57-0603, r57-0605, r57-0606, r57-0607, r57-0608, r57-0609, r57-0610, r57-0611, r57-0615, r57-0617, r57-0618, r57-0619, r57-0620, r57-0621, r57-0707, r57-0710, r57-0813, r57-0838, r57-0841, r57-0842, r57-0843, r57-9999
- r58- (91): r58-0001, r58-0004, r58-0005, r58-0006, r58-0008, r58-0009, r58-0010, r58-0013, r58-0016, r58-0017, r58-0019, r58-0020, r58-0021, r58-0022, r58-0024, r58-0025, r58-0027, r58-0028, r58-0029, r58-0030, r58-0031, r58-0037, r58-0038, r58-0040, r58-0041, r58-0044, r58-0045, r58-0046, r58-0047, r58-0048, r58-0049, r58-0050, r58-0051, r58-0052, r58-0053, r58-0054, r58-0055, r58-0056, r58-0057, r58-0058, r58-0059, r58-0060, r58-0062, r58-0063, r58-0064, r58-0065, r58-0069, r58-0071, r58-0072, r58-0073, r58-0074, r58-0075, r58-0076, r58-0077, r58-0080, r58-0081, r58-0082, r58-0083, r58-0084, r58-0085, r58-0086, r58-0087, r58-0088, r58-0089, r58-0091, r58-0097, r58-0098, r58-0099, r58-0101, r58-0105, r58-0108, r58-0109, r58-0110, r58-0111, r58-0112, r58-0114, r58-0116, r58-0117, r58-0119, r58-0200, r58-0500, r58-0600, r58-0602, r58-0603, r58-0604, r58-0605, r58-0606, r58-0800, r58-0801, r58-0802, r58-0803
- t7- (31): t7-0100, t7-0101, t7-0102, t7-0103, t7-0104, t7-0105, t7-0108, t7-0112, t7-0114, t7-0115, t7-0116, t7-0118, t7-0119, t7-0120, t7-0121, t7-0122, t7-0123, t7-0124, t7-0125, t7-0126, t7-0130, t7-0400, t7-0401, t7-0501, t7-0603, t7-0604, t7-0605, t7-0606, t7-0607, t7-0800, t7-0801
- t8- (19): t8-0100, t8-0101, t8-0102, t8-0103, t8-0104, t8-0105, t8-0106, t8-0108, t8-0109, t8-0110, t8-0111, t8-0112, t8-0113, t8-0114, t8-0115, t8-0116, t8-0117, t8-0500, t8-0501
- t9- (2): t9-0100, t9-0101
- wk1- (1): wk1-0001

Files with the most id occurrences (outside `.claude\logs\`): `docs\scout\harness-inventory.md` 1263; `.harness\units\pa-inventory.md` 312; `docs\orchestration\ORCHESTRATION.md` 125; `.harness\units\pa-rustkit.md` 113; `docs\plan\product-timeline.md` 90; `.harness\units\pa-hooks-a.md` 80; `.harness\units\pa-hooks-b.md` 64; `docs\plan\session-timeline.md` 59; `.harness\units\pa-parallel-research.md` 50; `.harness\units\pa-parallel.md` 49.

### C2. Line and section citations into sources

- HK / RT / KR / LA line or section citations (`HK L83`, `RT §13`, `KR K13`, `LA ...`): 435 in 24 files; top: `docs\plan\session-timeline.md` 158, `docs\orchestration\ORCHESTRATION.md` 145, `docs\orchestration\ORCHESTRATION-LEDGER.md` 65, `docs\orchestration\reviews\orch-doc-review.md` 23, `.harness\units\replan-tl-partD.md` 10. Cited files are in repo: HK = `docs\orchestration\source\harness-engineering\harness-kit\ORCHESTRATION.md`, KR = `...\RULES.md`, BJ = `...\basis.json`, RT = `...\research-tree\ORCHESTRATION.md`, LA = `...\.claude\agents\lean-*.md` (`ORCHESTRATION.md:9-19`). "HI 4.x" cites `docs\scout\harness-inventory.md` (in repo).
- ED / SP line or section citations (`ED L16-19`, `SP L1575-1582`, `SP §7`): 140 in 10 files: `.harness\units\pa-inventory.md` 1, `.harness\units\replan-tl-partD.md` 2, `docs\harness\ENFORCEMENT-MATRIX.md` 1, `docs\orchestration\ORCHESTRATION-LEDGER.md` 23, `docs\orchestration\ORCHESTRATION.md` 57, `docs\orchestration\reviews\orch-doc-review.md` 12, `docs\orchestration\reviews\work\headings-ems.md` 1, `docs\plan\briefs\01-orch-doc-author.md` 6, `docs\plan\session-timeline.md` 35, `docs\plan\work\replan\timeline-partD.md` 2. ED = `docs\orchestration\source\ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md` (in repo, 825 lines); SP = `docs\orchestration\source\ems-workshop-1\docs\program\SHIP-PLAN-2026-11.md` (in repo, 2354 lines). Both cited files are in `docs\orchestration\source\`. Whether each cited line number matches the copy was not checked (not asked).

### C3. EMS file paths (matches of `docs\program\...`, `docs\RUNBOOK...`, `docs\ORCHESTRATION-DESIGN...`)

156 matches, 65 distinct strings, 30 files.
- In repo (copy under `docs\orchestration\source\ems-workshop-1\`): `docs\ORCHESTRATION-DESIGN-2026-10.md` (25 matches, 9 files); `docs\program\SHIP-PLAN-2026-11.md` (10 matches, 6 files).
- Not in repo (only the path, or the scout's description of it, is in repo). Path — matches / files / first place:
  - `docs\RUNBOOK-BACKUPS.md` — 3 / 3 / docs\orchestration\ORCHESTRATION-LEDGER.md:671
  - `docs\RUNBOOK-SELFHOST.md` — 7 / 6 / .harness\units\replan-briefs-b.md:14
  - `docs\program\` — 4 / 3 / .harness\units\replan-briefs-b.md:18
  - `docs\program\*` — 1 / 1 / docs\scout\orchestration-doc-sources.md:29
  - `docs\program\G1-discovery-gate-2026-11-01.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:442
  - `docs\program\G2-deep-dive-gate-2026-11-01.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:443
  - `docs\program\HARNESS-*-DESIGN` — 1 / 1 / docs\scout\orchestration-doc-sources.md:69
  - `docs\program\HARNESS-BOTTLENECKS-2026-11.md` — 1 / 1 / docs\scout\harness-inventory.md:911
  - `docs\program\HARNESS-REVIEW-2026-11-01.md` — 2 / 1 / docs\scout\orchestration-doc-sources.md:68
  - `docs\program\OWNER-VIEW.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:441
  - `docs\program\RESEARCH-METHOD-RULES-2026-11-25.md` — 4 / 2 / .harness\units\pa-hooks-b.md:29
  - `docs\program\W0-results.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:444
  - `docs\program\WHAT-IS-LEFT-2026-12-01.md` — 1 / 1 / docs\scout\harness-inventory.md:1290
  - `docs\program\evidence` — 2 / 2 / .harness\units\pa-hooks-a.md:77
  - `docs\program\evidence\` — 6 / 3 / .harness\units\pa-hooks-a.md:74
  - `docs\program\evidence\*` — 1 / 1 / docs\scout\orchestration-doc-sources.md:642
  - `docs\program\evidence\harness-compile\data\metrics\block-orchestration.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:255
  - `docs\program\evidence\harness-method-status-2026-11-18\` — 1 / 1 / .harness\units\pa-hooks-b.md:103
  - `docs\program\evidence\harness-method-status-2026-11-18\orchestration-design-status.md` — 1 / 1 / docs\scout\orchestration-doc-sources.md:254
  - `docs\program\evidence\harness-v2-design\read\orchestration-doc.md` — 2 / 1 / docs\scout\orchestration-doc-sources.md:51
  - `docs\program\evidence\pc-freezes-2026-11-17\build-watch.md:3-4` — 1 / 1 / .harness\units\pa-lanes-agents.md:60
  - `docs\program\evidence\resume-trial-P1\expected.json` — 3 / 3 / docs\orchestration\ORCHESTRATION-LEDGER.md:1068
  - `docs\program\evidence\resume-trial-P1\expe…` — 1 / 1 / docs\orchestration\reviews\work\headings-ems.md:234
  - `docs\program\harness-kit-2026-11-25\` — 1 / 1 / docs\scout\harness-inventory.md:579
  - `docs\program\harness-kit-2026-11-25\briefs\HOOKS.md` — 1 / 1 / .claude\hooks\tier-hook.test.mjs:1
  - `docs\program\harness-kit-2026-11-25\in\*-report.md` — 1 / 1 / docs\scout\harness-inventory.md:1315
  - `docs\program\harness-kit-2026-11-25\in\coverage-rule-orchestration.md` — 2 / 1 / docs\scout\orchestration-doc-sources.md:51
  - `docs\program\hypotheses` — 1 / 1 / .harness\units\pa-hooks-b.md:29
  - `docs\program\hypotheses\` — 1 / 1 / docs\scout\harness-inventory.md:360
  - `docs\program\hypotheses\*-HYPOTHESIS-*.md` — 2 / 2 / .harness\units\pa-hooks-b.md:26
  - `docs\program\hypotheses\KIT-ARCHITECTURE-*-HYPOTHESIS-2026-12-02.md` — 1 / 1 / docs\scout\harness-inventory.md:1015
  - `docs\program\hypotheses\one-model\COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` — 1 / 1 / .harness\units\pa-hooks-b.md:29
  - `docs\program\hypotheses\search-model` — 1 / 1 / docs\scout\harness-inventory.md:1362
  - `docs\program\la` — 1 / 1 / docs\orchestration\ORCHESTRATION-LEDGER.md:812
  - `docs\program\lab\` — 2 / 2 / docs\orchestration\ORCHESTRATION-LEDGER.md:792
  - `docs\program\lab\ff-gates.sh` — 4 / 4 / docs\orchestration\ORCHESTRATION-LEDGER.md:632
  - `docs\program\la…` — 1 / 1 / docs\orchestration\reviews\work\headings-ems.md:398
  - `docs\program\learning\MECHANISMS-DATA.md` — 1 / 1 / .harness\units\pa-hooks-b.md:29
  - `docs\program\learning\MECHANISMS-NEURAL.md` — 1 / 1 / .harness\units\pa-hooks-b.md:29
  - `docs\program\learning\MECHANISMS-{NEURAL,DATA}.md` — 1 / 1 / docs\scout\harness-inventory.md:360
  - `docs\program\library-coverage-2026-12-04\audit-2\audit3.mjs` — 1 / 1 / .harness\units\pa-hooks-b.md:113
  - `docs\program\monitor\NEXT-ROUND-8.md` — 2 / 2 / .harness\units\pa-hooks-b.md:18
  - `docs\program\monitor\app\server.mjs` — 2 / 1 / docs\scout\harness-inventory.md:728
  - `docs\program\monitor\build\snapshot.mjs` — 1 / 1 / docs\scout\harness-inventory.md:559
  - `docs\program\monitor\round9` — 2 / 2 / .harness\units\pa-hooks-a.md:66
  - `docs\program\monitor\round9\migration\checks\FIN-RESULT.md` — 1 / 1 / docs\scout\harness-inventory.md:1290
  - `docs\program\monitor\round9\migration\skills\RSK1.md` — 2 / 1 / docs\scout\harness-inventory.md:710
  - `docs\program\monitor\round9\migration\skills\vendor\` — 1 / 1 / docs\scout\harness-inventory.md:715
  - `docs\program\monitor\round9\migration\skills\vendor\ms-rust-guidelines\` — 1 / 1 / docs\scout\harness-inventory.md:710
  - `docs\program\monitor\round9\migration\skills\vendor\rust-best-practices\SKILL.md` — 1 / 1 / docs\scout\harness-inventory.md:703
  - `docs\program\monitor\round9\rust` — 16 / 7 / .claude\hooks\builds.he-fixture.json:13
  - `docs\program\monitor\round9\rust-notes` — 2 / 2 / .claude\hooks\unit-gate.test.mjs:191
  - `docs\program\monitor\round9\rust\` — 2 / 2 / .claude\hooks\unit-gate.test.mjs:29
  - `docs\program\monitor\round9\rust\Cargo.toml` — 1 / 1 / docs\scout\harness-inventory.md:601
  - `docs\program\monitor\round9\rust\crates` — 2 / 2 / .claude\hooks\unit-gate.test.mjs:181
  - `docs\program\monitor\round9\rust\crates\hooks` — 1 / 1 / docs\scout\harness-inventory.md:1256
  - `docs\program\monitor\round9\rust\crates\relay\src\lib.rs` — 4 / 2 / .claude\hooks\unit-gate.test.mjs:187
  - `docs\program\monitor\round9\rust\src\x.rs` — 2 / 2 / .claude\hooks\unit-gate.test.mjs:503
  - `docs\program\monitor\round9\{rust,migration}` — 1 / 1 / docs\scout\harness-inventory.md:342
  - `docs\program\notices\*` — 1 / 1 / docs\scout\orchestration-doc-sources.md:642
  - `docs\program\repo-organisation-2026-11-25\briefs\GUARD.md` — 2 / 1 / .harness\units\pa-hooks-a.md:85
  - `docs\program\w2\*` — 1 / 1 / docs\scout\orchestration-doc-sources.md:642
  - `docs\program\x.md` — 2 / 2 / .claude\hooks\unit-gate.test.mjs:505

### C4. Citations into EMS code and documents (EMS source, not in repo)

- `docs\scout\ems-feature-inventory.md` (EI) is in repo and is the cited text for `EI L..` citations in `docs\product\EMS-PORT-LEDGER.md`, `docs\plan\product-timeline.md` and other product files. EI itself cites EMS files relative to `EMS_workshop1\.claude\worktrees\coord-main` (`ems-feature-inventory.md:7`, `:652`) with abbreviations BR, HOW, GAP, ERD, FG, LAF, PRR (`:652-660`: `docs/BACKEND-REQUIREMENTS-2026-07.md`, `docs/HANDOFF-2026-07-28-open-work.md`, `docs/requirements-2026-07-gap-analysis.md`, `docs/fixflow-erd-specification.md`, `docs/frontend-gaps-2026-07.md`, `docs/lifecycle-audit-followups-2026-07.md`, `docs/PRODUCT-READINESS-REVIEW.md`). Those EMS files are not in repo.
- `docs\product\EMS-GAP-SCAN.md` cites EMS code as `file.ext:line` (`.py`, `.tsx`, `.jsx`, `.sql`): 90 lines (for example `EMS-GAP-SCAN.md:41` — "`attendance/service.py:480-486`; `main.py:156-162`; `core/scheduler.py:56-68`"), plus EMS documents `RUNBOOK-SELFHOST.md:2263-2265` (`:259`), `SOLUTION-ARCHITECT-GUIDE.md:331-334, 529` (`:90`), `docs/archive/REMEDIATION-PLAN.md` (`:20`). Base path in `EMS-GAP-SCAN.md:3`. EMS code is not in repo.
- `docs\scout\ems-feature-inventory.md`: 37 lines with `file.ext:line` EMS-code citations; `docs\plan\work\replan\domains-ei.md`: 2.
- `docs\scout\ems-feature-inventory.md:36` states a source it could not find in EMS either: the "July 2026 strategy review" is "not in the repository".
- docs\plan\briefs\P06-ems-gap-scan.md:37 — "The EMS code, **read only**, at `C:\Users\User\Documents\projects\EMS_workshop1\.claude\worktrees\coord-main\`" (a brief that needs the EMS repo to be re-run).

## D. Hooks, tools and scripts that call programs, files or settings outside the repo

Facts, with place:
1. `.claude\settings.json:88,94,100,106,112,118,124,132,140,146,153` — every hook command is `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/<name>.mjs"` (11 commands: read-gate, window-ceiling, tier-hook, count-gate, creep-gate, fanout-gate, unit-gate x2, handover-feed x2, floor-gate). Absolute to this PC; the hook files exist in repo at the same relative paths (`.claude\hooks\`). Needs `node` on PATH.
2. `.claude\settings.json:3-7` — `enabledPlugins`: `plugin_0155zZVATbJU3jHUmPP9NvMC@claude_ai`, `plugin_01AYHYqVLaZRH2Vi6aHgDwEw@claude_ai`, `plugin_01FTLa86dhbVJ3HB1LdHdhN7@claude_ai`, `plugin_01VTbvGZYaCVU2CNSvhDCnkg@claude_ai`, `onrecord@skills-dir`, all `false`: ids of plugins installed in the user's account or `skills-dir`; plugin content not in repo (set false; the file only switches them off). `.claude\settings.json:9-51` `disableClaudeAiConnectors` and 41 `deniedMcpServers` names; `:55-58` three `mcp__<uuid>` deny entries (account-specific connector ids); `:53` `skillListingMaxDescChars: 1`. `docs\scout\context-pruning.md` and `context-pruning-verification.md` (12 mentions of `onrecord` each) describe them.
3. `.claude\hooks\window-ceiling.mjs:184-185` — reads `modelSettings[<model>].autoCompactWindow` from `os.homedir()/.claude/settings.json` (user-level) first, then the project `settings.json` and `settings.local.json`. The repo `.claude\settings.json` has no `modelSettings`; `docs\harness\ENFORCEMENT-MATRIX.md:221` and `:257` say "the user's own settings carry `modelSettings.claude-opus-5-5.autoCompactWindow = 400000`". Not in repo.
4. `.claude\hooks\count-gate.mjs:92` — `join(homedir(), '.claude', 'projects', root.replace(/[^A-Za-z0-9]/g, '-'))`; `.claude\hooks\creep-gate.mjs:233` — `join(homedir(), '.claude', 'projects')`; `tools\count-tokens.mjs:15` — `DEFAULT_PROJECTS = path.join(os.homedir(), '.claude', 'projects')`: all read Claude Code transcripts on this PC (outside the repo). `.claude\hooks\count-gate.mjs:194` reads env `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` (app setting). `.claude\hooks\read-gate.mjs:17,267,277` and `window-ceiling.mjs` use `transcript_path` supplied by the app in the hook input.
5. `.claude\hooks\window-ceiling.mjs:268` — pattern `/appdata/local/claude-data/<x>/side-session-notes/` (Claude app data folder on Windows).
6. `tools\wake-on-idle.ps1:17` — `$dir = "C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver"` (transcripts folder on this PC); it needs `powershell` (`:5`). `tools\sessions.txt` (19 lines): session ids of this PC's sessions, each matching a transcript under that folder.
7. `.harness\kit.json:4,6,10` — `check_one`/`check_all` use `node "C:/Users/User/OneDrive/Documents/My Driver/tools/landing-check.mjs"`; `copies_dir` = `C:/my-driver-work/units` (outside the project; not in repo, created on use). `.claude\hooks\unit-gate.mjs:99` `DEFAULT_COPIES = 'C:/my-driver-work/units'`; `tools\landing-check.mjs:20,30` default target `C:/my-driver-work/target-landing`. `tools\landing-check.mjs:111-139` runs `cargo clippy` and `cargo test` with `CARGO_NET_OFFLINE`; needs a Rust toolchain on PATH (`cargo`) and `git`. The repo has no `Cargo.toml` (find found none), so the landing check has not run on Rust code (`ORCHESTRATION.md:202`).
8. `kit-*` programs. In repo: `.harness\bin\kit-unit.exe` (2,162,176 B) and `.harness\bin\kit-queue.exe` (408,064 B), tracked in git, Windows `.exe`; copies under `docs\plan\staged\build-kit\.harness\bin\`. Origin: `docs\plan\staged\build-kit\merge-note.md:14` — "COPY of HE's already-built programs, not built", from `C:\Users\User\Documents\projects\harness-engineering\harness-kit\rust\target\release\`; their Rust source is not in repo. Named but not installed (no binary in repo): `kit-count-gate`, `kit-tokens`, `kit-tier-hook`, `kit-fanout-gate`, `kit-window-ceiling`, `kit-creep-gate`, `kit-start`, `kit-check`, `kit-setup`, `kit-core` (the names occur on 460 lines in 61 files, scan-time count).
9. Live files that mention `kit-*`: `.claude\hooks\floor-gate.mjs:11,13,242`; `.claude\hooks\unit-gate.mjs:50,70,291,703,717` (line 717 refuses with "moves only through kit-unit land (RUST-RUN.md section 4)"; `RUST-RUN.md` is an HE document, not in repo); `.claude\hooks\hook-under-test.mjs:3-28` (env `KIT_HOOK_BIN_DIR`, empty by default; if set it runs HE's Rust build `kit-<hook>.exe`; error text at `:28` says "build with: cargo build --offline --release in harness-kit/rust"); `.claude\hooks\read-gate.mjs:3` (mentions kit-start).
10. `.claude\hooks\tier-routes.json:4` — "Shape copied from harness-engineering .claude/hooks/tier-routes.json" (source path in a data file; the file itself is in repo). `.claude\hooks\builds.he-fixture.json:22` — `"project": "C:/model-build/repo"` (HE fixture). `.claude\hooks\unit-gate.test.mjs:157` and other `*.test.mjs` use `C:/Users/User/Documents/projects/harness-engineering` as test strings (`window-ceiling.test.mjs:124` uses `C:\Users\User\AppData\Local\Claude-Data\...`).
11. `.claude\hooks\fanout-gate.mjs:1`, `unit-gate.mjs:1`, `floor-gate.test.mjs:1`, `unit-gate.test.mjs:1`, `fanout-gate.test.mjs:1` — header comments say "My Driver port (2026-12-05, C5)" of HE hooks and name HE folders (`research-tree/build`, `library/journal`); HE originals not in repo (change list: `docs\plan\staged\build-kit\merge-note.md:100-106`).
12. `.claude\agents\` holds `lean-read.md`, `lean-build.md`, `lean-run.md`; the other five lean types (analyse, collect, extract, locate, refute) exist only as copies under `docs\orchestration\source\harness-engineering\.claude\agents\` (`ORCHESTRATION.md:94`).
13. `.claude\skills\` holds the six Rust skills only. Skills named by docs and outside the repo, in the user's `~/.claude/skills`: `design-review`, `impeccable`, `ui-ux-pro-max`, `ux-audit`, `ux-designer`, `web-design-guidelines` (`docs\scout\context-pruning.md:45`; `docs\scout\harness-inventory.md:689`; `ORCHESTRATION.md:265` assigns them by case). Each Rust skill carries a provenance line naming a public GitHub project and commit (`.claude\skills\rust-ownership\SKILL.md:7`, same line in the other five; `rust-security-audit` from `scadastrangelove/rust-in-peace`, the other four from `actionbook/rust-skills`).
14. Hook logs: `.claude\logs\*` is written by the hooks on this PC and is in `.gitignore:1`; hooks default their log folder to `<root>\.claude\logs` (`read-gate.mjs:53`, `window-ceiling.mjs:87`).
15. `CLAUDE.md:11-12` — "The `harness-engineering` repo is the single source of truth ..."; `CLAUDE.md` also has 8 absolute this-repo paths (skill paths in its table, `After a clear` section). The user auto-memory (`MEMORY.md`, outside the repo, loaded by the app) is cited by `docs\scout\context-pruning.md:53` and `docs\plan\product-timeline.md:434`.

## E. Anything else that needs an outside resource to be read or run

1. Web sources: 728 distinct http(s) URLs in 45 files (785 occurrences; outside `.claude\logs\`); most in `docs\research\market-landscape.md`, `docs\learning\P*-learning-record.md`, `docs\scout\rust-skills-evaluation.md`. Top files: `docs\research\market-landscape.md` 422, `docs\learning\P21-learning-record.md` 41, `docs\learning\P26-learning-record.md` 35, `docs\learning\P35-learning-record.md` 33, `docs\learning\P27-learning-record.md` 30, `docs\learning\P25-learning-record.md` 27, `.claude\skills\rust-security-audit\SKILL.md` 26, `docs\learning\P30-learning-record.md` 25. The cited pages are fetched content outside the repo (the learning records and research notes are the in-repo summaries).
2. Public GitHub projects named by URL (22 distinct repository URLs, none is harness-engineering or EMS): actionbook/rust-skills, scadastrangelove/rust-in-peace (`docs\scout\rust-skills-evaluation.md:11-12`), and the OSRM, Valhalla, GraphHopper, Photon, OpenMapTiles, h3o, rstar, osmpbf, fast_paths, ferrostar, iFakeLocation, PlayIntegrityFix projects (`docs\research\market-landscape.md:162-321`), OWASP/masvs (`docs\learning\P22-learning-record.md:16`), cargo-ndk, min-sized-rust, diplomat (`P29-learning-record.md:23-43`), redb (`P30-learning-record.md:23`), jazzcash (`P34-learning-record.md:27`), camaraproject/NumberVerification (`P35-learning-record.md:21`), transistorsoft background-geolocation (`P21-learning-record.md:23`).
3. EMS product content that the product documents port from: `docs\product\EMS-PORT-LEDGER.md` (29 lines with "EMS"), `docs\product\EMS-GAP-SCAN.md` (26), `docs\scout\ems-feature-inventory.md` (25) and about 40 further product and design files use "EMS" (`docs\product\design\PAY-LEDGER.md` 71, `docs\product\DEFINITION.md` 57, `docs\product\work\P08\sections.md` 47). The scout reports (EI, gap scan) are in repo and are what these cite; the EMS code and documents behind them are not (see C4).
4. `docs\orchestration\ORCHESTRATION-LEDGER.md` — 486 lines with "EMS", 441 with FixFlow: rows that record EMS rules by line number into the `source\` copies (in repo) and EMS-only items marked "omitted".
5. EMS items named outside `source\` in the ledger: `docs/program/lab/ff-gates.sh` (`ORCHESTRATION-LEDGER.md` S92, `:812`: `bash C:/Users/User/Documents/projects/EMS_workshop1/docs/program/la...`), `C:\Users\User\.fixflow-cache\expo-src` (`:624`, E204), `$USERPROFILE/.fixflow-cache/expo-src/...` (`:502`, E82): not in repo; ledger marks them omitted.
6. Tools the repo needs on PATH: `node` (all hooks, `tools\*.mjs`, tests run as `node <x>.test.mjs`, `docs\harness\INSTALL-RECORD.md:71`), `git`, `powershell` (`tools\wake-on-idle.ps1`), `cargo` (`tools\landing-check.mjs`), Windows for the `.exe` programs. The Claude Code app supplies hook input fields and the transcripts the hooks read.
7. `docs\orchestration\work\` is ignored by git (`.gitignore:6`); the ledger and review files that cite `docs\orchestration\work\checklist-*.md` (for example `docs\orchestration\ORCHESTRATION-LEDGER.md`, `docs\orchestration\reviews\work\headings-ems.md`) point at files that are on this PC only. (Folder exists locally: `docs\orchestration\work\`.)
8. `docs\orchestration\source\MANIFEST.md` — table of 14 source files with their absolute origin paths on this PC (`C:\Users\User\Documents\projects\harness-engineering\...`, `...\EMS_workshop1\...`) and SHA-256 values; origin files not in repo; copies are.

## Counts per category

Scanned: 939 text files at scan time (the repo is being written to by other sessions; counts are a snapshot) outside `.git\` and `docs\orchestration\source\` (the 4 `.exe` binaries not scanned). Matches counted outside `.claude\logs\` unless noted.
- A (names/paths of HE and EMS repos, in-repo `source\` path references excluded): 79 files; 64 EMS-name matches, 295 harness-engineering matches, 650 library/lookup.sh matches; 0 GitHub URLs of HE or EMS.
- B (absolute PC paths): 138 files with 602 matches outside `.claude\logs\` (the files listed in B); a further 545 files in the ignored `.claude\logs\`. Home-folder forms (`%USERPROFILE%`, `$HOME`, `~\.claude`, `homedir`): 16 files.
- C1 (record ids): 382 distinct ids, 18 in an in-repo basis file, 364 not.
- C2 (line citations): 435 HK/RT/KR/LA citations in 24 files (cited files in repo); ED/SP 140 in 10 files (cited files in repo).
- C3 (EMS file paths): 65 distinct paths, 156 matches; 2 distinct paths in repo (ED, SP), 63 not.
- C4 (citations into EMS code/docs): about 129 `file.ext:line` lines in 3 files (EMS-GAP-SCAN 90, ems-feature-inventory 37, domains-ei 2); EMS code not in repo.
- D (hooks/tools/scripts): 15 numbered facts above; 11 hook commands with absolute paths in `.claude\settings.json`; 4 places reading `~/.claude`; 2 `kit-*` binaries in repo, 10+ `kit-*` names without a binary.
- E (other): 8 numbered facts above.

Files with the most findings (matches of A + B + C1 + C2/ED-SP + C3, outside `.claude\logs\`, counting regex matches):
- `docs\scout\harness-inventory.md` — 1818 (A 511, B 15, C ids 1263, ED/SP 0, EMS paths 29)
- `.harness\units\pa-inventory.md` — 323 (A 5, B 5, C ids 312, ED/SP 1, EMS paths 0)
- `docs\orchestration\ORCHESTRATION.md` — 199 (A 14, B 1, C ids 125, ED/SP 57, EMS paths 2)
- `docs\scout\orchestration-doc-sources.md` — 141 (A 61, B 23, C ids 22, ED/SP 0, EMS paths 35)
- `.harness\units\pa-hooks-b.md` — 133 (A 44, B 6, C ids 64, ED/SP 0, EMS paths 19)
- `docs\harness\reviews\work\audit-hashes.md` — 130 (A 45, B 72, C ids 11, ED/SP 0, EMS paths 2)
- `docs\orchestration\ORCHESTRATION-LEDGER.md` — 129 (A 63, B 4, C ids 34, ED/SP 23, EMS paths 5)
- `.harness\units\pa-rustkit.md` — 119 (A 5, B 1, C ids 113, ED/SP 0, EMS paths 0)
- `.harness\units\pa-hooks-a.md` — 117 (A 29, B 3, C ids 80, ED/SP 0, EMS paths 5)
- `docs\plan\session-timeline.md` — 113 (A 13, B 4, C ids 59, ED/SP 35, EMS paths 2)
- `docs\plan\product-timeline.md` — 100 (A 2, B 8, C ids 90, ED/SP 0, EMS paths 0)
- `.harness\units\pa-parallel-research.md` — 55 (A 4, B 1, C ids 50, ED/SP 0, EMS paths 0)
- `docs\harness\PARALLEL-AUDIT.md` — 54 (A 4, B 1, C ids 48, ED/SP 0, EMS paths 1)
- `.harness\units\pa-parallel.md` — 52 (A 2, B 1, C ids 49, ED/SP 0, EMS paths 0)
- `.claude\hooks\fanout-gate.test.mjs` — 48 (A 5, B 0, C ids 43, ED/SP 0, EMS paths 0)

DONE 2026-12-05 20:52
