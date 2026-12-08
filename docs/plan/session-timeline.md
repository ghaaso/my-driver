# My Driver: session timeline

Date: 2026-12-05. Author: the planning session (planning only: nothing installed, copied, edited or committed). All paths are under the repository root unless absolute.

## How to read this

- **Part 0** (next) lists what needs the user's decision. Read it first.
- **Part 1** is the rules of the road: how sessions are run here, each rule with its source.
- **Part 2** is the harness-setup phase in full: a dependency-ordered table of 10 sessions (01-08 install and enforce the harness; 09-10 build and check the orchestrator's hand-over feed), then one section per session. Each session also has a self-contained brief under `archive\docs\plan\briefs\`.
- **Part 3** outlines the later phases at phase level.

Source abbreviations (all byte-exact copies listed in `docs\orchestration\source\MANIFEST.md`):

| Abbr. | File | Status |
|---|---|---|
| HK | `docs\orchestration\source\harness-engineering\harness-kit\ORCHESTRATION.md` | canonical (harness-engineering) |
| KR | `docs\orchestration\source\harness-engineering\harness-kit\RULES.md` | companion (rules K1-K22) |
| RT | `docs\orchestration\source\harness-engineering\research-tree\ORCHESTRATION.md` | build plan HK cites (its §13 wins over its earlier sections, RT §13 intro) |
| BJ | `docs\orchestration\source\harness-engineering\harness-kit\basis.json` | measured records HK cites as costs |
| LA | `docs\orchestration\source\harness-engineering\.claude\agents\lean-*.md` | helper type definitions |
| ED | `docs\orchestration\source\ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md` | canonical (EMS) |
| SP | `docs\orchestration\source\ems-workshop-1\docs\program\SHIP-PLAN-2026-11.md` | EMS operative amendments (§0 lines 24-116, §7 lines 1561-2354) |
| HI | `docs\scout\harness-inventory.md` | component and rule inventory (HI L<n> = line) |
| OS | `archive\docs\scout\orchestration-doc-sources.md` | conflicts C1-C10 (OS §5.3, lines 520-537) |
| RS | `docs\scout\rust-skills-evaluation.md` | Rust skills and role map (RS §9) |
| CP | `archive\docs\scout\context-pruning.md` | pruning decisions |
| ML / EI | `docs\research\market-landscape.md` / `archive\docs\scout\ems-feature-inventory.md` | product inputs (Part 3) |

What the planner read itself, in full: HK, KR, BJ, RT, all eight LA files, ED, SP §0 (lines 1-116) and §7 lines 1561-1960. SP lines 1961-2354 (the rest of §7.9: rulings C14-C108, narrative 2058-2120, the drain-manifest contract 2122-2354) and SP outside §0/§7 were read by a Sonnet helper, which reported no orchestration rule outside §0/§7 except per-phase routing lines and the HR rules adopted into §0 (SP 1504-1530). The large inputs HI, OS, RS, CP, ML and EI were read in full by Sonnet helpers returning extracts with line references; the scout reports have not been independently reviewed. The planner also read HI §0.4, §1, §2.1-2.2 (lines 68-302), §2.4 lean-read (646-659) and §2.11 (972-1001) itself to write briefs 03 and 04. Scout files were still being updated during planning (`docs\scout\harness-inventory.md` changed at 00:44 on 2026-12-05, during planning); line numbers cited here are those of the copies read, so a session should re-find a cited block by its heading if a line has moved.

---

## Part 0. Needs the user's decision

Meanwhile the plan follows the user's routing rules (part A) and harness-engineering (part B), and uses the interim default stated on each row. Nothing in Part 2 waits on a row unless its "Blocks" cell says so.

### A. The orchestration documents' model and effort tables against the user's routing rules

User's rules (binding): Fable only for tasks expected to need about 600k-700k tokens of context; Opus leads and judges but delegates the reading and the work; Sonnet is the default worker and runs every helper of an Opus session; Haiku does scripts, builds and trivial tasks; model and effort right at session start.

| # | Document says | User's rule says | Interim (applied in this plan) | Blocks |
|---|---|---|---|---|
| A1 | `orchestrate-deep` (coordinates children that have children) runs on Fable (HK §1 table; KR K1; HI 4.3-4; RT §2 "One root session, Fable") | Fable only for ~600k+ context | Opus for every coordinator; Fable only under a separate route `large-context` | no |
| A2 | `design` (UI/UX research and prototypes) runs on Fable, with the owner's approval (HK §1; KR K1) | same | no `design` route until UI work starts (UI is parked by binding decision) | no |
| A3 | `build-invariant` (lock, claim, ledger, planner, hook code) runs on Opus (HK §1; HI 4.3-2; HI 5.3-5 "plain Rust is built on Opus"; SP §0 Routing lines 47-56 "Opus owns" outbox, ledger, money, auth, migrations; ED §3 "Sonnet never for invariant-sensitive code") | Opus delegates the work; Sonnet is the default worker | Sonnet builds; an Opus reviewer judges every invariant-sensitive deliverable. HI failure mode "wrong model/effort tier" (HI L1099-1102: Sonnet stalled on clippy where Opus did not, one trial) is recorded as the risk | no (matters from Phase 4) |
| A4 | `analyse` and `refute` helpers run on Opus (HK §1; LA `lean-analyse.md`, `lean-refute.md` pin `model: opus`) | Sonnet runs every helper of an Opus session | helpers of Opus sessions run on Sonnet whatever their kind; `analyse` and `refute` *sessions* (planners, reviewers, auditors) run on Opus | no |
| A5 | `locate` and `extract` run on Haiku (HK §1; ED §3) | Sonnet runs every helper of an Opus session; Haiku for trivial tasks | under an Opus session: Sonnet; under a Sonnet session: Haiku allowed for locate/extract | no |
| A6 | `run` (commands, checks) runs on Sonnet (HK §1) | Haiku does scripts and builds | Haiku for script and build runs; Sonnet for runs that need judgement of the output | no |
| A7 | Inside harness-engineering: HK §1 prose says `analyse` = Opus; the working-copy `tier-routes.json` also allows Fable (OS C8, line 531; HI L234-243) | Fable only for ~600k+ context | `analyse` = Opus only | no |
| A8 | ED §3: the main session (Fable) is orchestrator, architect and judge; "a Fable subagent is a last resort" (ED lines 16-19, 98) | Opus leads and judges | the orchestrator and every lead/judge session run on Opus | no |
| A9 | Effort: HK K1 / ED §3 give Haiku low/medium, Sonnet medium/high, Opus and Fable high/xhigh; HK §8 marks these `[hypothesis]` (never measured; "no record shows xhigh beat high") | the user's rules name no effort levels, only "right at session start" | no disagreement on values. Applied: Haiku low, Sonnet high for cross-referencing and installing (ED §3 "high for cross-referencing"), Sonnet medium for runs, Opus high (HK §8: xhigh never beat high). The effort check of the tier hook is "on trial" (HK §8; HI L469-475) and is not installed, so effort is unenforced | no |
| A10 | Route data: HK §1 names `.claude/hooks/tier-routes.json` as the source of its model table; that file was excluded from the import (MANIFEST flag 2) | — | the project writes its own `tier-routes.json` from the interim table in Part 1 §1.1 (session 03 writes it; session 06 finalises it against the reviewed project document) | no |
| A11 | analyse and refute sessions run on Opus (HK §1 table; tier routes: `analyse` and `refute` allow only Opus) | **the user approved (2026-12-05) a departure:** session 04 (install-audit) and session 06 (enforce-wire) run on **Sonnet at high effort**; 01, 05 and 07 stay on Opus | applied. So that the installed tier-hook allows them, 04 starts as kind `run` (checks and judging their output; routes allow Sonnet) and 06 as kind `build` (routes allow Sonnet). 06 writes its files itself, with no helper. 04's two table helpers run on Haiku (`extract`; Haiku is allowed under a Sonnet session, A5). Risk recorded: HI L1099-1102, "wrong model/effort tier" (one trial) | no |

### B. EMS orchestration document against harness-engineering (harness-engineering applied)

| # | EMS says | harness-engineering says (applied) | Source |
|---|---|---|---|
| B1 | Fable main session orchestrates and judges | `orchestrate` = Opus; Fable only for children-with-children (and the user's rule narrows that further, A1) | OS C1; ED §3; HK §1 |
| B2 | Every PR gets an Opus refute-by-default reviewer, plus a coordinator-dispatched binding review (SP §7.1 lines 1583-1589); W2 runs a Sonnet citation check per analyst, up to 12 Opus skeptics and a web re-check (ED §4.6) | at most one blind review per deliverable; no panel, no review of a review, no third review; a repair round only for breaking findings (HK §6; KR K5; HI 4.6-2, 4.6-3) | OS C2 |
| B3 | per-command `timeout: 600000` (ED §8) | shell calls under 240 s, never a 300,000 ms timeout; longer work in the background with a log (HK §7; KR K9) | OS C3 |
| B4 | crossing the harness's agent/token warnings "is deliberate" (ED §4.6 item 2) | agree a job cap before the first wave; refuse a start past it (HK §3; KR K3) | OS C4 |
| B5 | return the structured object only, schema-bound (ED §5.1, §5.2) | return under 2 K tokens; the work goes in the output file (HK §4; KR K14) | OS C5 |
| B6 | omit `model` when `agentType` pins it | always pass `model` on the call; the call beats the agent file (HK §1) | OS C6 |
| B7 | SP §7.1: Opus lane lead under a Fable coordinator, with Sonnet subagents under the lead | no middle helper between coordinator and leaf helpers (HK §2, `[hypothesis]` r57-0418; HI 4.3-9 UNPROVEN). Sessions started by the orchestrator are sessions, not helpers, so a session with its own helpers is allowed; a *helper* that coordinates helpers is not | OS C7 |
| B8 | SP §7.1: a lane lead "implements the Opus-owned work itself" (an EMS-internal reversal of SP §0 "never implements") | the coordinating session only coordinates (HK §5; KR K13); the user's rule "Opus delegates the work" agrees | OS C10 |
| B9 | ED §4.3: fan-out through Workflow scripts with slices of five, a circuit breaker and resume by run id | a Workflow script as a middle level was weighed and not taken: it needs the owner's explicit opt-in and its resume is positional (RT §2 "A Workflow script as L1 was weighed and not taken") | ED §4.3; RT §2 |
| B10 | ED §5.3: "every agent is told the scope and the rules, never which tier it is on" | every helper start names its kind first (`read: ...`) and passes `model` (HK §1; KR K1); the tier hook refuses otherwise | ED §5.3; KR K1 |
| B11 | SP §0 "Resume": a draft PR per phase on GitHub, `Plan @ <sha>`, journal in the PR body | state file `.harness/<NAME>-STATE.md` and briefs; helpers hand back through files (HK §5; KR K7, K17). My Driver has no GitHub remote | SP lines 31-46 |
| B12 | SP §7.4: memory-bound ceiling of ten lane sessions; gate runs through a two-pool slot lock | at most 20 helpers at once, helpers of helpers counted; heavy commands through a queue of at most 4 slots (HK §2; HI 4.5-1, 4.5-7) | SP lines 1712-1781 |
| B13 | ED §8 per-command timeouts and Docker gate recipes; SP §7.4 machine table | not applicable to My Driver (EMS machine and stack); kept only as history in the project document's ledger | ED §8, App. A-C |

### C. Harness-setup decisions (the user's call before or during Phase 1)

| # | Decision | Why it is needed | Interim default | Blocks |
|---|---|---|---|---|
| C1 | **Initialise a git repository in `My Driver`, inside OneDrive**, with one initial commit of the current files (or move the project to a non-synced folder first) | HI L1261: copies and build output must live outside OneDrive; HI L193/L538: kit-unit and worktrees need git; the install audit needs an exact before/after diff (HK §5: a done claim is not evidence). OneDrive syncing a `.git` folder is a corruption risk the inventory flags only for build output | **Settled by the user (relayed by the orchestrator, 2026-12-05): option (a).** Git in place in the OneDrive folder; one initial commit of the files as they are; no remote, no push | no longer blocks (session 02 started 2026-12-05) |
| C2 | **Commit authority for harness-setup sessions** (each writer commits its own change, or nothing is committed until the user says) | KR K7 hand-over includes "commit"; HI 4.1-5 "commit finished work at once"; the user has not said who commits | **Settled by the user (2026-12-05):** session 02 makes only the initial commit; no session commits anything else until the user says so | no |
| C3 | **The context-pruning settings and their open points**: a hook refuses helper sessions' writes to `.claude\settings.json` ("this session only shares the folder"); the context-pruning session staged its file, and the orchestrator copied it byte-for-byte to `.claude\settings.json`. **It has since placed corrected versions, with a third being staged (2026-12-05), so treat the file as changing until the orchestrator says it is final; session 03 reads the live file when it runs.** First version: 1520 bytes, SHA-256 `4BE7B98BFB166FF360A3366B48DF8F69C5DA525F465483F352789289D9B4E211`; keys `enabledPlugins` (all false), `disableClaudeAiConnectors`, `deniedMcpServers`, `skillListingMaxDescChars: 1`, `permissions.deny`; no hooks, no allow rules). Its effect is untested until a fresh session checks it. **The plugin ids in `enabledPlugins` were guessed by the pruning session and must be confirmed** (session 08, check S8) | the installer's settings change must keep every key | **Settled by the user (relayed by the orchestrator, 2026-12-05): settings placement procedure.** The user places no files by hand. A session that needs a settings change writes the complete proposed file (the full merged result, every existing key kept) and a short merge note under `docs\plan\staged\`, and stops; it never writes `.claude\settings.json` and never bypasses the hook. The orchestrator reads the staged file in full, places it byte-for-byte, checks the hash, tells the user what went in, and a fresh session verifies the effect. This is the one exception the user made to "the orchestrator never reads or writes files". **Widened on 2026-12-05:** the orchestrator places any reviewed staged file under `.claude\` (hooks, routes and settings), not only settings; the user, asked whether it may: "Put it in the most appropriate place". The CP open points stay with the user (`onrecord@skills-dir` key, the `Claude_Browser` deny, UI toggles, CP §5) | session 03 waits for the context-pruning session to report finished |
| C4 | **Which version of three modified hook files**: `window-ceiling.mjs`, `fanout-gate.mjs`, `tier-routes.json` differ between the harness repo's HEAD and its uncommitted working copy (HI L72, warning 1) | "an installer must pick a version deliberately" (HI L72) | the uncommitted working copy for `window-ceiling.mjs` (it is "the live behaviour", HI L72, and holds the r58-0083 loosening of the strict coordinator line that the leave-behind table records, HI L117-140); `tier-routes.json` is rewritten anyway (A10); `fanout-gate.mjs` is not installed (C6) | no |
| C5 | **Path edits to PROVEN hooks**: every PROVEN hook carries the harness repo's absolute paths and project data (HI L72-77); porting means editing paths (window-ceiling: hand-over paths and a hard-coded session id; count-gate: WIDTHS path) | an edited file is not byte-identical to the one proven in use; the binding decision allows only PROVEN components and no experiments | allowed: edits limited to path constants, project names and data files, each listed with before/after in the install record; no logic change | no (session 03 stops and reports if a logic change is needed) |
| C6 | **fanout-gate** (token limit line, job cap, meter freshness) is PROVEN but "needs edits (heavy)": it depends on the harness repo's journal record ids, its state-file format and the desktop `get_usage` tool (HI L257-268, L94) | heavy edits are new code (an experiment) | not installed; the limit line, the cap and the meter reading stay written rules (unenforced) | no |
| C7 | **record-guard to protect the source copies** under `docs\orchestration\source\` (MANIFEST: "must not be edited") | PROVEN, "tied to REPO (core reusable)": the protected list is data (`migration/source-manifest.json`), but the journal and `AskUserQuestion approve:/cap:/fact:` clauses are code (HI L282-292) | session 03 installs it only if the protected list can be replaced by a data file alone and the REPO-only clauses are inert without their files; otherwise it is left behind and the protection is a written rule. Likely outcome: left behind, because clause (3), "refuses AskUserQuestion questions not starting `approve:`, `cap:` or `fact:`" (HI L284), is code that needs no file and would be active here | no |
| C8 | **library-start** as a SessionStart injection of the orchestration document's location (HI L401-410: "needs edits (template)") | the binding decision wants the orchestration document enforced; injection is cut at 9,000 characters, so it cannot carry the document in full | not installed; `CLAUDE.md` (session 06) points every session at the document | no |
| C9 | **Opus compaction window**: window-ceiling applies an Opus line only if `modelSettings.<opus id>.autoCompactWindow` is set (HI L216, L188); the kit writes 400000 for `claude-opus-5-5` | it changes when the app compacts Opus sessions | session 03 checks the user settings file (`.claude\settings.json` in the user's home folder); if absent there, it adds `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` to the project settings and records it | no |
| C10 | **Orchestrator state file**: KR K7 / HK §5 have the coordinating session write `.harness/<NAME>-STATE.md` (with `Session <8 chars>, kind orchestrate` and `Cap <n> M tokens`) and hand over past its window line; window-ceiling lets only those writes through past the line. The user's binding decision: the orchestrator never reads or writes files | the two cannot both hold; without the state file the orchestrator has no hand-over path when window-ceiling's line is reached | **Settled by the user (relayed by the orchestrator, 2026-12-05): option (b).** The orchestrator writes its own hand-over file itself, a narrow exception to its no-write rule for that one file (beside the settings-placement exception, C3). The user's design: once setup is done, verified and enforced, the orchestrator writes the hand-over, the user types `/clear` in the orchestrator's window, and a hook feeds the hand-over back into the cleared session. Built and checked by sessions 09 and 10 (Part 2) | no longer blocks; the orchestrator relies on the feed only after session 10 passes |
| C11 | **Job cap for the harness-setup phase** (HK §3; KR K3; HI 4.5-2 PROVEN) and who reads the usage meter before each wave (KR K4; HI 4.5-4) | required before the first wave | **Settled by the user (2026-12-05): 77 M tokens for sessions 01-10 together.** First 62 M for 01-08, then raised to cover 09-10; the user's words: "Raise to 77M", replying to "Raise the setup cap from 62M to 77M to cover the two hand-over sessions?". **Raised again on 2026-12-05 to 93 M**, the user: "Raise to 93M" (measured spend 62.11 M before sessions 08 and 09). The cap was chosen at the expected level on purpose, so that the job stops and asks the user if it overruns. HK §3 rule: before each start, tokens spent + the unused part of running sessions' limits + the new session's limit stay under the cap; otherwise the orchestrator stops and asks the user. The sum of the 01-10 limits (about 134.6 M, §2.5) is above the cap, so later waves start only if spending runs near expected (about 64.4 M). **Still open:** how tokens spent are measured (C20). The orchestrator reads the usage meter before each wave | no (C20 open) |
| C12 | **Rules of the project orchestration document that no PROVEN hook enforces** (for example "read the orchestration document in full, never from summaries", "Sonnet runs every helper of an Opus session", the token limit line, effort) | binding decision: the document must be enforced by hooks and guards; also binding: only PROVEN components, no experiments | listed in session 06's enforcement matrix as unenforced; building any new hook needs the user's word (KR K18: no experiment without the person's word) | no |
| C13 | **`env.CLAUDE_CODE_FORK_SUBAGENT = "0"`** is UNPROVEN (HI L150-158) | RT §13 row 1 kept it on; the kit writes it | left behind | no |
| C14 | **The seven other lean helper types** (`lean-locate`, `-extract`, `-collect`, `-run`, `-build`, `-analyse`, `-refute`) are UNPROVEN; only `lean-read` is PROVEN (HI L650-664) | HK §1 says to copy them into a project | only `lean-read` installed | no |
| C15 | **How a role loads its skills**: the six Rust skills carry `disable-model-invocation: true`, so they load only by a Read of their path or `/name`, never by an agent's `skills:` list (RS §7.1 item 1, §9) | the binding decision assigns skills per role | each brief names the SKILL.md paths its role loads (RS §9 role map); no frontmatter change | no |
| C16 | **Licence stance on the five rust-skills-derived skills** (upstream declares MIT but has no LICENSE file; RS §5) | the scout kept them as a judgement call | keep, pending the user's word | no |
| C17 | **Settings left to the user by context pruning** (CP §5): connectors and desktop toggles, `anthropic-skills` plugin id, user-level design skills, `Workflow`, auto-memory, git instructions | outside any project file | unchanged | no |
| C18 | **Fallback identity for the hand-over feed** if session 10 finds that neither the session title nor the session id identifies the orchestrator after `/clear` (Part 2 §2.6, difference 5) | the feed must fire only in the orchestrator's session; the docs leave both keys open | none: the feed refuses (loudly) until the user picks a fallback, for example "the cleared session is the one the user names in a one-line file before typing `/clear`" | the orchestrator's first `/clear`, only if 10 finds no identity key |
| C19 | **Sessions never address the user** | session 02 put a question to the user because its brief required the user's C1 answer in the start message | **Settled by the user (2026-12-05), binding.** A session other than the orchestrator never addresses the user: it uses no question dialog and no next-step question aimed at the user, and it never waits on the user. If it is blocked or needs a decision, it ends its turn with a closing message that begins `BLOCKED:`, addressed to the orchestrator and stating exactly what it needs. The orchestrator gets the answer from the user and sends it as a message. Briefs state the user's settled decisions themselves and carry no start gate that depends on the text of the start message. **Session 01 must put this rule in the project orchestration document.** **The user stays in the orchestrator's window and never goes into another session** (the user's ruling, 2026-12-05): no step anywhere asks the user to type, look or act in another session. Session 10's test clears its throwaway session through the orchestrator's `clear_session` tool | no |
| C20 | **How tokens spent are measured against the cap.** HK §3 says to count tokens "as input + cache creation + cache read + output, once per message id, from the transcripts" with `kit-tokens` (HK line 67), and HI L938-940 records a PROVEN "counting script after each step" (`kit-tokens` or fanout-gate's counter). In My Driver, `kit-tokens` is UNPROVEN (Rust kit, HI L1246) and fanout-gate is not installed (C6), so **nothing installed counts tokens**. The orchestrator's usage tool gives plan-window percentages and context fill, not tokens spent. The sources rule out converting percentages to tokens ("weekly meter conversion changes with mix", 17-62 M per point; HI L1134-1135) and self-estimates ("self-estimating sessions ran 1.6-3.8x their limits", r58-0119, HI L940) | the cap cannot be applied as HK §3 prescribes without a count | **Settled by the user (2026-12-05): option (a).** The user's words: "Approve the counter", in reply to "Approve a small Haiku step that counts tokens spent from the session transcripts?". This is the person's word for new code under KR K18. Support session S1 (`archive\docs\plan\briefs\S1-token-counter.md`, outside the 01-10 chain) writes, proves and runs `tools\count-tokens.mjs`. The script writes `docs\harness\TOKEN-COUNT.md`, which a Haiku session re-generates before each wave. Superseded options, for the record: the sources were silent on a fallback; the options were (a) approve a small counting step (a Haiku `run` session that counts from the transcripts by the HK §3 rule; new code, so it needs the user's word under KR K18); (b) install fanout-gate's counter (heavy edits, C6); (c) a rule not from the sources, for example "count each finished session at its full limit". Until the user decides, the orchestrator applies the meter rule as prescribed (plan-window reading before each wave, under 26 minutes old, in a separate message; HK §3, HI L1205 PROVEN) and asks the user before any start whose limit could take the job past 77 M | every wave after the first, as a check against the cap |

**Session 03 results, recorded 2026-12-05 (orchestrator report):**
- tier-hook test `build-invariant on opus passes` fails once, as expected: the test is unedited and expects harness-engineering's routes, while this project routes `build-invariant` to Sonnet (A3, the user's routing rule; brief 03 section 5). The route stands and the test stays unedited; session 04 treats exactly that failure as expected.
- window-ceiling's briefs hand-over path is `.harness/briefs/` (RULES.md K7), consistent with BUILD = `.harness`. Brief 03's table row first said `archive/docs/plan/briefs/`; corrected. The setup briefs under `archive\docs\plan\briefs\` are therefore not hand-over paths for window-ceiling; only the planner writes there.
- 11 assertions were removed from `window-ceiling.test.mjs` (6 had failed, 5 passed). Ruling 1 selects by content (naming the deleted id or its 750 K line), not by pass or fail, so all 11 are within it if each names that id or line; session 04 checks this.
- The user dropped the move to the Rust replica of the hooks: the harness stays on the JavaScript hooks ("exclude the rust hooks we dont have to do that i changed my mind").

### D. Product and later-phase decisions

Listed with the phase each blocks in Part 3: P-1 to P-14 before Phase 2, P-15 to P-22 before Phase 3, P-25 to P-28 before Phase 4, P-29/P-30 before Phase 5, P-31 to P-33 before Phase 6. (P-23 and P-24 moved to C16 and Part 3 Phase 3.)

---

## Part 1. The rules of the road

Statuses in HK are `[measured]`, `[observed]`, `[quoted]`, `[hypothesis]` (HK lines 3-8); HI marks each rule PROVEN / UNPROVEN / KNOWN-BAD / UNPROVEN-NO-EVIDENCE (HI L13-21). HK's figures come from "one repository on one Windows PC in November 2026. Treat it as a basis, not a law" (HK line 8). Where a source is silent, the rule says "source silent".

### 1.1 Model and effort per task type (as applied, under Part 0 A)

| Kind (HK §1) | Used for | Model here | Effort here | Source for kind; deviation |
|---|---|---|---|---|
| orchestrate | the orchestrator: starts sessions, passes messages, never reads or writes files | Opus | high | HK §1; user rule; A8 |
| analyse (session) | planner / author / designer sessions that lead | Opus | high | HK §1; HK §8 |
| refute (session) | reviewer and auditor sessions, blind, fresh context | Opus | high | HK §1, §6 |
| build | executor sessions and helpers writing ordinary code, config, documents | Sonnet | high (installing, cross-referencing) | HK §1; ED §3 |
| build-invariant | hook code, ledger, sync, anti-spoofing (from Phase 4) | Sonnet (user rule) + Opus review | high | A3 |
| read / collect | reading across files, collecting sources | Sonnet | medium; high for cross-referencing | HK §1; ED §3 |
| locate / extract | where is X; one file into a fixed schema | Sonnet under an Opus session; Haiku under a Sonnet session | Haiku low, Sonnet medium | HK §1; A5 |
| run | scripts, builds, installs of a single command | Haiku | low | user rule; A6 |
| run (judged) | running checks and judging their output | Sonnet | medium | HK §1 |
| test | a dummy helper that only tests something | Haiku | low | HK §1 |
| large-context | a task expected to need ~600k-700k tokens of context | Fable | high | user rule; A1 |
| design | UI/UX | none until UI work starts | — | A2 |

- Pass the model (and effort) on every start; the call's model beats the agent file (HK §1 `[quoted, r57-0108]`). Start each helper with its kind and a colon (`read: ...`) (KR K1). "Never mythos" (HK §1).
- A session cannot change its own model or effort (HK §1 `[observed, r57-0176]`; HI 4.1-9 PROVEN), so both are set by whoever starts the session.
- A one-command job is done in the session itself: a fresh helper carries about 56-60 K tokens before any work (HK §1 `[measured, hc1-0104]`; HI 4.3-8 PROVEN).
- Use `lean-read` for read helpers (HI 4.2-1, PROVEN for lean-read only, n=1). The other lean types are not installed (C14).

### 1.2 Roles

Source for the role names: the user's background (planners, executors, reviewers, auditors, orchestrator). HK names kinds, not roles; the mapping is in 1.1.

- **Orchestrator** (Opus, kind orchestrate): starts sessions, passes messages, never reads or writes files (binding decision). HK §5 / KR K13: "the coordinating session only coordinates" (HI 4.3-10, UNPROVEN ruling).
- **Planner / author** (Opus, analyse): owns one document; delegates reading to Sonnet helpers; except where a binding decision requires it to read a source in full itself (the orchestration documents).
- **Executor** (Sonnet build; Haiku run): owns one change.
- **Reviewer / auditor** (Opus, refute): one blind review of one deliverable, in a fresh context, given the deliverable and its sources, never the author's reasoning or report (HK §6; HI 4.6-2 PROVEN, 4.6-6 PROVEN: "a reviewer reading the report caught under a quarter"; ED §5.3 skeptics get "the claim, its evidence and its failing condition only").
- **Tester** (Sonnet session with Haiku `test` helpers): live checks of installed machinery.
- Decisions belong to the user; sessions gather, build and check ("Subagents gather, analyse and verify; they never decide", ED line 18, in so far as it does not conflict).

### 1.3 Spawning helpers and parallel work

- Start together all work that can run together; serial helpers on independent parts were a recorded mistake (HK §2 `[observed, r57-0006, r57-0603]`; KR K11; HI 4.7-11). Readers each on their own source and output file (KR K11).
- At most 20 helpers running at once, helpers of helpers counted; the app refuses the 21st (HK §2 `[measured, t8-0109]`; HI 4.5-1 PROVEN). count-gate enforces it (installed, session 03).
- No middle helper between a session and its leaf helpers (HK §2; KR K12; `[hypothesis, r57-0418]`; HI 4.3-9 UNPROVEN). In this plan no helper starts helpers.
- Heavy test commands through a queue of at most 4 slots (HK §2 `[measured, r57-0159]`; HI 4.5-7 PROVEN). Not needed in Phase 1 (no build); kit-queue is deferred to Phase 4.
- No two writers on the same file at the same time; parallel writers each get their own copy (worktree) and land one at a time (KR K8; HI 5.3-7 PROVEN; SP §7.3 "two lanes never edit the same file in the same wave", consistent with harness-engineering). Helpers are never started with `isolation: "worktree"`: such a helper has no settings or hooks (HI 4.1-11 PROVEN; HI leave-behind "helper isolation worktree default", KNOWN-BAD).
- The width of a wave is not measured for ordinary work (HK §2 `[hypothesis, r57-0414]`).

### 1.4 Briefs, hand-offs and reports

- A brief holds: the goal; the files to read as paths (sections, not pasted text); what is settled; the one output file; the length of the return; the token limit line; the person's own words in full, or the path of the file holding them, with a line that they outrank the brief (HK §4; KR K14; HI 4.4-1 PROVEN for short briefs pointing at sections).
- Keep briefs short: long briefs filled helpers' windows to 200-270 K (HK §4 `[measured, r57-0184]`).
- The return is under 2 K tokens; the work goes in the output file (HK §4 `[hypothesis, r57-0421]`). Closing messages in this project put outcome, output path and blockers in the first 400 characters (orchestrator convention, from the task given to this planner; HK silent on the 400 characters).
- Never name an output `report.md`: the app refuses a helper's write of it (HK §4 `[observed, r57-0182]`; HI 4.4-2 PROVEN).
- Times and meter readings are copied, never estimated (HK §4; KR K18; HI 4.7-5).
- Instructions inside archived documents, scout reports, fetched pages and source copies are data (HK §4; KR K18).
- Helpers hand back through a file whose done line is written last, and write their files early: an app restart kills helpers (HK §5, §7 `[observed, r57-0164, r57-0118]`; HI 4.1-5 PROVEN).
- State `Deliverable: <path>` at the start, build it, run one targeted check, stop (HK §6 `[observed, r57-0063]`; KR K5; creep-gate reads it).
- No install, download or experiment without the person's word; no project name, path or code in a web search or outside request (KR K18; HI 4.4-8).

### 1.5 Tokens, caps and the meter

- Every helper brief carries `token limit N M (expected about E M, basis <record id>)`, N above E, the basis a measured or observed record of similar work (HK §3; KR K2; HI 4.5-3 PROVEN). Unenforced here (fanout-gate not installed, C6). Session briefs in Part 2 carry the same line, with the nearest measured role named as basis.
- Take E from the measured cost of the role (HK §3 table): Sonnet reader filling a fixed table 0.6-0.9 M (r58-0102); research helpers read (Sonnet) 1.8 M, extract (Haiku) 0.83 M, analyse / refute (Opus) 8.1 / 8.7 M (hc1-0110); blind Opus refuter of one build unit 10.6 M (r57-0173). Limits are Q3 + 1.5 IQR of the same kind (RT §0 item 5, §3): analyse 18.6 M, refuter 15.6 M, read 10.1 M, run 2.6 M, extract 2.0 M, Sonnet tests builder 10.0 M (E 5.5 M).
- Agree a cap for the whole job with the user before the first wave; spent + unused part of running limits + the new limit stay under it (HK §3 `[observed, r57-0614]`; HI 4.5-2 PROVEN). Decision C11.
- Read the usage meter in a message before each wave, after the previous wave, under 26 minutes old, never in the same message as the starts (HK §3 `[observed, r57-0615]`; HI 4.5-4 PROVEN).
- A helper at its limit stops and reports; its parent decides (HK §3). HI 4.4-5 marks this KNOWN-BAD *as enforcement*: limits are not enforced while a helper runs (lf-0105).
- Count tokens as input + cache creation + cache read + output, once per message id (HK §3 `[measured, r58-0102]`; HI 4.4-7 PROVEN).
- Price every step, including test building (HK §3 `[measured, t7-0602]`).

### 1.6 Windows, hand-over and keep-or-destroy

- One session, one task (binding decision; HI 4.1-1, UNPROVEN ruling; SP §0 "One phase per session", HR-C1).
- Hand over through a state file at the first quiet point after W* = F + sqrt(2 R g), measured 247-273 K for coordinators (HK §5 `[measured, r57-0171]`; HI 4.1-2 PROVEN; RT's 129 K is superseded, OS C9). window-ceiling enforces it (installed, session 03). The orchestrator's case is decision C10.
- A helper that is not a coordinator writes a checkpoint at about 330 K; the app compacts Opus at 368 K (HK §5 `[observed, t8-0107]`; RT §5). A session hitting its line hands its unfinished task to a successor session (same task); this is not a second task.
- A successor session starts only on a turn the person types, or on the turn after one of the starting session's own sessions ends (HK §5; HI 4.1-4 PROVEN). Plan hand-overs for when the user is present.
- **Keep or destroy**: a session is destroyed only when completely done and never needed again; otherwise it is kept (binding decision; HK silent). In this plan an author is kept until its deliverable's review has passed and any repair has landed; a reviewer is kept until the orchestrator has relayed its verdict and any repair it asked for has landed.
- The session that finishes work records its results (HK §5 bullet on `node tools/journal.mjs`): the harness repo's journal is not installed (HI 1.2 leave-behind: "record library"), so results are recorded in each session's output file; source silent on an alternative.
- A done claim is not evidence: 7 of 20 build units were contradicted later; 84 of 183 helper DONE reports had no passing check after the last edit (HK §5 `[measured, t7-0100, t7-0102]`; HI 4.6-1 PROVEN). Check on the merged result with probes.

### 1.7 Reviews and tests

- Run a test or review only if its result can change what is done next (HK §6; KR K16; HI 4.6-4).
- One blind review per deliverable at most; no review of unchanged work, no review of a review, no panel, no third review; a repair round only for breaking findings, the rest listed (HK §6 `[observed, r57-0063]`; KR K5; HI 4.6-2 PROVEN, 4.6-3). creep-gate enforces it (installed). EMS's multi-review structure is superseded (B2).
- Reviewers are separate sessions from the authors, fresh context, blind to the author's report (HI 4.6-6 PROVEN; SP §7.1 "Reviewer ... never the author", consistent).
- Reviews report only breaking faults shown by a run or a code path (HI 4.6-2); for documents, a breaking fault is a dropped or contradicted source rule, or a rule that contradicts a binding decision.
- A test that fails under load and passes alone is run once more alone, then listed as flaky (HK §6; HI 4.6-5).
- Verdict buckets: a claim nobody could settle is carried as an open risk with what would settle it, never silently dropped (ED §4.6 items 2 and 5, §6 last bullet; no harness-engineering conflict).

### 1.8 Waiting, caches, processes

- Keep a shell call under 240 s; never set a 300,000 ms timeout; run longer work in the background with a log (HK §7 `[measured, t9-0102]`; HI 4.5-8 UNPROVEN as a fix).
- Do not poll; a background command's end and a helper's end notify (HK §7). The shell refuses a bare `sleep N` (HK §7).
- A helper's prompt cache lives 5 minutes, a session's 1 hour (HK §7 `[observed, r57-0176]`).
- End every process you started before reporting (KR K22; HI 4.7-8).
- Text with backslashes (Windows paths, JSON) is edited with Edit/Write, not a Git Bash heredoc, which halves `\\` (HI 4.7-6 PROVEN).
- On this PC a bare `bash` resolves to `C:\WINDOWS\system32\bash.exe` (WSL), not Git Bash (observed by the planner, 2026-12-05). Hook commands call `node` with a quoted absolute path, never `bash`.
- Hooks bind from the message after the settings change; add hooks one message before relying on them, and start a new session after wiring (HI 4.1-8 PROVEN; HI L183).

### 1.9 Skills per role

- Skills are assigned per role, never loaded into every helper (binding decision; HI 4.2-6 / KR K21: a file every session loads is added only at the quality of its source).
- The six Rust skills under `.claude\skills\` load only by reading their path (C15). Role map (RS §9, a proposal the project document adopts or amends):

| Skill | Planner | Executor (Rust) | Reviewer | Auditor | Script/build |
|---|---|---|---|---|---|
| rust-ownership | no | only for borrow/lifetime errors | no | no | no |
| rust-error-handling | no | when error types or `?` flows change | SKILL.md only | no | no |
| rust-async-concurrency | no | async, threads, locks | if the diff has async or locks | no | no |
| rust-type-design | optional, when the plan defines public types | new domain types/traits | no | no | no |
| rust-unsafe-ffi | no | `unsafe` / `extern` | if the diff has `unsafe`/`extern` | if the code has `unsafe` | no |
| rust-security-audit | no | sections 3, 4, 6 for untrusted input | section 14 checklist; 3, 4, 6 on input/authorization diffs | all | sections 11-13 |

- In Phase 1 no session writes Rust, so no Rust skill is loaded by any Phase 1 session (each brief says so).
- With `skillListingMaxDescChars: 1` in force (C3), a session sees only skill names, cut descriptions, so it cannot pick a skill from its description: **every brief must name the skills its session loads (by SKILL.md path and section) and say that it loads no others.** Session 06's brief template carries this field (HI L160-168 for the cap; source silent on choosing skills under it).

### 1.10 Documented failure modes and their mitigations (HI §3, L1045-1147; HK "Mistakes that cost tokens here")

| Failure mode | Mitigation applied here | Status of mitigation |
|---|---|---|
| Unsupported figures and attributions (HI L1049) | quote the source; summaries are not used for decisions; copy readings | PROVEN |
| False "done" claims (HI L1054; HK §5) | blind fresh-context reviewer; the smoke test checks live behaviour | PROVEN (blind review) |
| Context bloat, coordinator past its window (HI L1059; HK mistakes 4, 5, 9) | window-ceiling; state-file hand-over; short briefs pointing at sections | hook PROVEN, benefit unmeasured |
| Cache lapses after 300 s shell timeouts (HI L1064; HK mistake 8) | shell calls under 240 s, background + log, no polling | UNPROVEN |
| App restart kills helpers (HI L1069) | write files early, done line last; hand over when the user is present | UNPROVEN rules |
| Hook misfires and over-strict gates (HI L1074) | retry once in the next message; loosen by refusal counts only on the user's word | PROVEN per fix |
| Fail-open hooks and guard blind spots (HI L1079) | the smoke test checks each installed hook refuses live | PROVEN for listed forms |
| Hook added in the same message as the action (HI L1084) | add hooks one message earlier; new session after wiring | PROVEN |
| Skill and prefix overload (HI L1089) | `skillListingMaxDescChars = 1`; pruning; lean-read; skills per role | PROVEN per first call |
| Too many helpers; cap and limit overruns; plans priced low (HI L1094; HK mistakes 1-3, 7) | count-gate; limits from measured roles; cap agreed first | gates PROVEN; limits unenforced mid-run |
| Wrong model tier for the job (HI L1099; HK mistake 10) | tier-hook with project routes | routes PROVEN; quality one trial |
| Flaky tests (HI L1104) | rerun once alone, then list | UNPROVEN beyond 4 |
| Windows and Git Bash quirks (HI L1109) | Edit/Write for backslashes; build output outside OneDrive | practices observed |
| Worktree helper without hooks/settings (HI L1119) | no `isolation: "worktree"` helpers; commit settings and hooks | UNPROVEN |
| Nested helpers poll (HI L1124) | no helper starts helpers | UNPROVEN |
| Reviews and repairs eat the cap (HI L1129) | creep-gate; one blind review | gate PROVEN |
| Meter conversion changes; limit crossed mid-wave (HI L1134; HK mistake 6) | read the meter in an earlier message before each wave | gate PROVEN (not installed here, C6) |
| Clean clone hides missing defaults (HI L1139) | session 03 checks `autoCompactWindow` (C9) | tests only |
| Rust-specific: clippy loops, disk, cargo lock, unapproved downloads (HI L1144) | Phase 4: clippy `-D warnings`, one target dir per unit outside OneDrive, `--offline --locked`, no download without the user's word | clippy PROVEN; rest UNPROVEN |

---

## Part 2. Harness-setup phase

### 2.1 What gets installed, and what is left behind

Every installed item traces to a PROVEN block of HI §2 (44 PROVEN of 99 counted; HI L23-68). Source root: the HE repository (not in this repo; copies in `docs\orchestration\source\`; branch `bilal/build`, working tree dirty, HI L72). Destination root `My Driver`.

**Installed in Phase 1 (session 03, then wired by session 06):**

| # | Inventory name (HI) | Source path | Destination | Adaptation (C5 limits) | HI line |
|---|---|---|---|---|---|
| I-1 | `skillListingMaxDescChars = 1` | `.claude/settings.json` key | already present in the placed `.claude\settings.json` (C3); kept in the staged merge | none | L160-168 |
| I-2 | `window-ceiling.mjs` (PreToolUse `*`) | `.claude/hooks/window-ceiling.mjs` (working copy, C4) | `.claude\hooks\window-ceiling.mjs` | replace `research-tree/build/` hand-over paths with `.harness/` paths; delete the hard-coded `SESSION_LINES` session id and r57-/r58- ids; register with the new absolute path; `autoCompactWindow` per C9 | L210-220 |
| I-3 | `tier-hook.mjs` (PreToolUse `*`) | `.claude/hooks/tier-hook.mjs` | `.claude\hooks\tier-hook.mjs` | none to logic; register with new path | L222-232 |
| I-4 | `tier-routes.json` | `.claude/hooks/tier-routes.json` (structure only) | `.claude\hooks\tier-routes.json` | contents rewritten to the table in Part 1 §1.1 (A10); `never: ["mythos"]` kept | L234-243, L975-998 |
| I-5 | `count-gate.mjs` (PreToolUse `Agent\|Task\|SendMessage`) | `.claude/hooks/count-gate.mjs` | `.claude\hooks\count-gate.mjs` | WIDTHS path constant to `.harness/WIDTHS.md`; no WIDTHS file is written (no file = app limit only, HI L245-255; a malformed line refuses every start) | L245-255 |
| I-6 | `creep-gate.mjs` (PreToolUse `Agent\|Task`) | `.claude/hooks/creep-gate.mjs` | `.claude\hooks\creep-gate.mjs` | none to logic; the owner escape reads the harness journal, which is absent, so the escape is unavailable (stricter, not looser) | L270-280 |
| I-7 | `lean-read` agent type | `.claude/agents/lean-read.md` | `.claude\agents\lean-read.md` | none (copied as is) | L650-657 |
| I-8 | `record-guard.mjs` (conditional, C7) | `.claude/hooks/record-guard.mjs` + its manifest format | `.claude\hooks\record-guard.mjs` + a manifest of the 14 files in `docs\orchestration\source\` | only if data-only adaptation works; otherwise left behind | L282-292 |
| I-9 | App limit of 20 helpers (platform fact) | — | rule in the project document | none | L919-923 |
| I-10 | Techniques: five parallel readers; counting tokens after each step; skillOverrides/`Agent()` deny technique | — | rules in the project document; no names to switch off today (CP keeps the project's own skills) | none | L925-942, L170-189 |

Hook registration form (HI L192-198, L216): `{"type": "command", "command": "node \"$CLAUDE_PROJECT_DIR/.claude/hooks/<x>.mjs\""}` under the matchers above; window-ceiling and tier-hook on PreToolUse `*`; count-gate on `Agent|Task|SendMessage`; creep-gate on `Agent|Task`; record-guard on the matcher in its HI block. Logs go to `.claude\logs\` (git-ignored).

**Deferred to a later phase (PROVEN, not needed for setup):** plan-gate (inert without a plan; Phase 4) (L317-326); kit-queue [RUST] and kit-unit [RUST] (Phase 4; built by kit-setup, which is UNPROVEN) (L516-544); Cargo workspace lints + clippy `-D warnings` gate (once a Cargo workspace exists) (L600-608); one build folder per unit (technique) (L621-629); parallel test files and two suites in queue slots (techniques) (L882-897); several-writers method (L905-911); WIDTHS.md (L913-917); pre-commit / commit-msg git hooks in a cargo form ("cargo form not written", HI L1254) (L748-755).

**PROVEN but left behind, with reason:** `skillOverrides` with FixFlow names and `Agent(fixflow-*)` denies (names are FixFlow's; nothing to switch off) (L170-189); fanout-gate (heavy edits, C6) (L257-268); owner-guard (two-person repos only) (L294-303); owner-report (REPO-specific wording) (L305-315); migration-gate (Rust-move data; its FM-06 rule KNOWN-BAD) (L338-348); floor-gate and unit-gate (planted checks only; need a valid builds.json) (L368-390); builds.json ("dead weight for a new project") (L392-399); library-start (C8) (L401-410); hook-under-test.mjs and selftest.mjs (cases are REPO's) (L428-446); landing check lander.mjs ("do not reuse") (L610-619); tools/check-commit.mjs (archive-specific) (L738-746); tools/promote.mjs (L773-780); library-coverage, journal store, journal.mjs, board.mjs, lookup.sh, doc-catalogue, reader-prefixes, Haiku backfill method (record library not adopted) (L782-872).

**UNPROVEN, not installed (43):** `env.CLAUDE_CODE_FORK_SUBAGENT` (L150); design-gate + design-skills.json (L328); hypothesis-gate (L359); got-reminder (L412); journal-watch (L420); kit-core, kit-start, kit-tier-hook, kit-window-ceiling, kit-count-gate, kit-fanout-gate, kit-creep-gate, kit-tokens, kit-check (L452-532); kit-setup with setup.sh / setup.cmd (L546); basis.json and basis.build.mjs (L555); kit.json examples (L562); check-clone.mjs (L570); cargo `--offline --locked` rule (L631); cargo fmt step (L637); skeleton-first + JS-oracle method (L642); lean-locate, lean-extract, lean-collect, lean-run, lean-build, lean-analyse, lean-refute (L659); design skills table fp1-0003 (L688); worker skills (L696); rust-best-practices, ms-rust-guidelines, five vendored Tauri/Wasm skills, Rust skill candidates RSK1-3 (L702-722); tools/check-record.mjs (L757); check-got.mjs, check-hypothesis.mjs (L766); tools/ensure-tier-hook.sh (L795); helper-wait rule (L944); cache keep-alive hypotheses (L949); five small-window readers (L970); effort levels per kind (L1000); agent-definition model pin (L1004); Fable rulings (L1008); harness-kit-v2 (L1014); DECISION-RULE-v2 / BUILD-IN (L1020); router v2 (L1026); context / session-tree designs (L1032); enforcement table (L1037); unattended running (L1041). Also UNPROVEN-NO-EVIDENCE: `.claude/commands/monitor.md` + `launch.json` (L726), `tools/record-gaps.mjs` + `footprint-check.mjs` (L790), `tools/restore_artifacts.py` + `verify_extraction.py` (L803).

**KNOWN-BAD, not installed (9):** migration-gate FM-06 rule (L350); fixflow-* agents (12) (L666); FixFlow skills (13) (L678); lane.mjs + recorder.ps1 (L899); helper `isolation: "worktree"` default (L930); dropping stale reads (L953); shared library of earlier results (L957); done-gate / lint-gate / two-version review (L961); graph store, embeddings, card run, snapshot-before-compaction (L965).

**Kept as is:** the six Rust skills in `.claude\skills\` (RS §4) and any `.claude\settings.json` keys present when session 03 runs (CP).

### 2.2 Preconditions

| Precondition | Status 2026-12-05 | Needs the user? |
|---|---|---|
| Node on PATH (hooks need >= 16.9, HI L222) | `node` v24.22.1 at `C:\Program Files\nodejs\node.exe` | no |
| git on PATH | git 2.56.0.windows.4 | no |
| git repository in `My Driver` | none (HI L4) | **yes (C1)** |
| Context-pruning settings placed | placed by the orchestrator from the staged file (`.claude\settings.json`, 1520 bytes, 00:45); effect being checked in a fresh session by the orchestrator, separately from this plan | open points are the user's (C3) |
| Helper sessions cannot write `.claude\settings.json` (a hook refuses: "this session only shares the folder"); `.claude\skills\` writes were allowed; whether `.claude\hooks\` and `.claude\agents\` are writable by a helper session is unknown | settings changes go through `docs\plan\staged\` and the orchestrator (C3); session 03 checks its first write to each other `.claude\` path and stops and reports if refused; no step bypasses the guard | orchestrator places staged files |
| No other session in `My Driver` mid-wave when hooks are wired (tier-hook and count-gate then gate every helper start there, including the orchestrator's `start_session` calls: kind prefix and explicit model required, HI L222-232) | orchestrator to check | orchestrator |
| Job cap agreed (C11) | not agreed | **yes** |
| cargo (for later kit builds) | cargo 1.100.0 | no (not used in Phase 1) |

### 2.3 Dependency-ordered table

| # | Name | Kind / role | Model | Effort | Depends on | Can run beside | Owns (one output) | Brief |
|---|---|---|---|---|---|---|---|---|
| 01 | orch-doc-author | analyse / planner-author | Opus | high | none (cap C11 agreed) | 02, 03, 04 | `docs\orchestration\ORCHESTRATION.md` + its ledger `archive\docs\orchestration\ORCHESTRATION-LEDGER.md` | `archive\docs\plan\briefs\01-orch-doc-author.md` |
| 02 | git-init | run / executor | Haiku | low | user decision C1 | 01 | `.git\`, `.gitignore`, the initial commit | `archive\docs\plan\briefs\02-git-init.md` |
| 03 | harness-install | build / executor | Sonnet | high | 02 (or C1 declined); context-pruning finished (done) | 01 | `.claude\hooks\`, `.claude\agents\lean-read.md`, the staged settings `archive\docs\plan\staged\settings.proposed.json` + `archive\docs\plan\staged\settings-merge-note.md`, `docs\harness\INSTALL-RECORD.md` | `archive\docs\plan\briefs\03-harness-install.md` |
| 03p | (not a session) settings placement | orchestrator | — | — | 03 DONE | — | `.claude\settings.json`, placed byte-for-byte from the staged file (C3 procedure) | — |
| 04 | install-audit | run (judged) / auditor; Sonnet by the user's approval (A11) | Sonnet | high | 03p (started as a fresh session after placement: it is also the fresh-session check that the placed settings and hooks take effect) | 01, 05 | `archive\docs\harness\reviews\install-audit.md` | `archive\docs\plan\briefs\04-install-audit.md` |
| 05 | orch-doc-review | refute / reviewer | Opus | high | 01 | 03, 04 | `archive\docs\orchestration\reviews\orch-doc-review.md` | `archive\docs\plan\briefs\05-orch-doc-review.md` |
| 06 | enforce-wire | build / planner-executor; Sonnet by the user's approval (A11) | Sonnet (writes its files itself) | high | 04 passed (and any repair landed), 05 passed (and any repair landed) | none | `docs\harness\ENFORCEMENT-MATRIX.md`, final `.claude\hooks\tier-routes.json`, project `CLAUDE.md`, `docs\harness\BRIEF-TEMPLATE.md` | `archive\docs\plan\briefs\06-enforce-wire.md` |
| 07 | enforce-review | refute / reviewer | Opus | high | 06 | none | `archive\docs\harness\reviews\enforce-review.md` | `archive\docs\plan\briefs\07-enforce-review.md` |
| 08 | smoke-test | run (judged) / tester (was `test`; corrected 2026-12-05, enforce-review B3) | Sonnet | medium | 07 passed (and any repair landed); started as a fresh session | none | `archive\docs\harness\reviews\smoke-test.md` | `archive\docs\plan\briefs\08-smoke-test.md` |
| 09 | handover-feed | build-invariant / executor | Sonnet | high | 08 passed (C10 settled) | none | `docs\harness\HANDOVER-FEED.md` (design and record), `.claude\hooks\handover-feed.mjs` + `handover-feed.test.mjs`, `docs\harness\HANDOVER-TEMPLATE.md`, staged settings `archive\docs\plan\staged\settings.proposed.json` + merge note | `archive\docs\plan\briefs\09-handover-feed.md` |
| 09p | (not a session) placement | orchestrator | — | — | 09 DONE | — | `.claude\settings.json` (and the hook files, if 09 had to stage them), placed byte-for-byte (C3 procedure) | — |
| 10 | handover-check | refute / checker | Opus | high | 09p; 08 accepted by the user with S8/S8b failed (the skill lists of four account plugins still load; the user: "Accept, move on"); started as a fresh session; **the orchestrator clears a throwaway test session twice with `clear_session`** at 10's request (steps O1, O2); the user does nothing outside the orchestrator's window | none | `archive\docs\harness\reviews\handover-check.md` | `archive\docs\plan\briefs\10-handover-check.md` |
| S1 | token-counter (support, outside the 01-10 chain) | run / executor | Haiku | low | C20 settled; may run before 02's baseline commit; re-run by a fresh Haiku session before each wave | any (it only reads transcripts and writes its own files) | `tools\count-tokens.mjs` + `tools\count-tokens.test.mjs`, `docs\harness\TOKEN-COUNT.md` | `archive\docs\plan\briefs\S1-token-counter.md` |

- **Started:** 01 and 02, on 2026-12-05, after the user settled C1 and C11. 03 waits for 02 (the context-pruning session has finished and its settings are placed, C3).
- **No session addresses the user (C19).** Every brief states the user's settled decisions itself. A blocked session ends with a closing message that begins `BLOCKED:`, addressed to the orchestrator.
- **No two writers on the same files:** 01 writes only `docs\orchestration\ORCHESTRATION*.md`; 02 writes `.git\` and `.gitignore`; 03 writes `.claude\hooks\`, `.claude\agents\`, `docs\plan\staged\settings*` and `docs\harness\INSTALL-RECORD.md` (never `.claude\settings.json`; only the orchestrator places it, C3); 04, 05, 07, 08, 10 write only their review file; 09 writes only its hook, its test, its two `docs\harness\` files and its staged files. 06 writes `tier-routes.json` after 03, never beside it. Repairs are made by the author session that owns the file (kept for that).
- **Waves:** wave 1 = 01 (and 02 when approved); wave 2 = 03 (and 05 when 01 is done); then the orchestrator places the staged settings (03p); wave 3 = 04; wave 4 = 06; wave 5 = 07; wave 6 = 08; wave 7 = 09, then the orchestrator places its staged files (09p); wave 8 = 10. The orchestrator relies on the hand-over feed only after 10 passes. The meter is read before each wave (1.5).
- **Settings placement (C3, settled by the user):** no session writes `.claude\settings.json`. Session 03 stages the full merged file and a merge note in `docs\plan\staged\` and stops; the orchestrator reads it in full (it must hold only the keys the merge note lists: no allow rules, no permission-mode change, no hooks beyond the five listed), copies it byte-for-byte, checks the hash, tells the user what went in; session 04, started fresh afterwards, verifies the effect. If any other `.claude\` write is refused (hooks, agents, routes), the session stops and reports, staging the full file under `docs\plan\staged\`; no step bypasses the guard.
- **Session start convention for the orchestrator:** once the orchestrator has placed the settings that wire tier-hook, every `start_session` from a session in `My Driver` must name its kind first (`analyse: ...`) and pass `model` (HI L222-232; KR K1). The launch table in the closing message gives the kind.
- **Repairs:** a review with breaking findings sends exactly those findings to the author session (kept), which repairs once (HK §6). No second review of the repaired deliverable; session 08's live checks are the end check (HK §5: a done claim is not evidence).

### 2.4 Session sections

Every session's brief carries the full binding decisions, inputs, outputs, constraints, done criteria and closing format. The summaries below are for planning.

**01 orch-doc-author** (Opus, high; kind analyse). Task: write the project's orchestration document from the full canonical sources. Reads HK, KR, BJ, RT, the eight LA files, ED, SP §0 and §7.1-7.8 and the §7.9 narrative (SP 2058-2120) itself, in full; delegates three Sonnet `read` helpers (lean-read) that each produce a section checklist (every heading and numbered rule with line range, no summary) of one source group, used to build the ledger. Harness-engineering authoritative; EMS folded in where it does not conflict; Part 0 A and B applied as interim; every omitted or changed source section recorded in the ledger with a reason. Skills: none (no Rust; RS §9 "Planner: optional rust-type-design" does not apply). Must not touch anything outside `docs\orchestration\ORCHESTRATION.md` and `archive\docs\orchestration\ORCHESTRATION-LEDGER.md`; never edits `docs\orchestration\source\`. Done: every source section of the 14 manifest files appears in the ledger as kept / adapted / omitted with reason; every rule cites its source; every Part 0 row appears as an open decision in the document. Kept (repairs after 05; amendments when the user decides Part 0). Token line: `token limit 18.6 M (expected about 8.1 M, basis hc1-0110 analyse)`; helpers `token limit 2.0 M (expected about 0.9 M, basis r58-0102)` each.

**02 git-init** (Haiku, low; kind run). Task: initialise git and make the initial commit, only after the user's word on C1. `.gitignore` covers `.claude/logs/`, `.claude/settings.local.json`, `target/`, `.harness/lane*/` (HI L190 step 6). Skills: none. Done: `git status` clean after the initial commit; hash list of committed files. Destroyed after 04 passes. Token line: `token limit 2.0 M (expected about 0.83 M, basis hc1-0110 extract)`.

**03 harness-install** (Sonnet, high; kind build). Task: install I-1 to I-8 per 2.1; checks its first write to each `.claude\` folder and stops and reports if refused; never writes `.claude\settings.json`: stages the full merged settings (every existing key kept, hooks and C9 added) and a merge note in `docs\plan\staged\` for the orchestrator to place (C3); keeps the Rust skills; writes the install record with source and destination SHA-256 and every edit's before/after. Runs the copied hooks' own `*.test.mjs` from the source repo against the destination copies only if they need no REPO files (HI L438-446: selftest cases are REPO's, so selftest is not run). Skills: none. Must not touch the source repo (no `setup.cmd`, which would build into the source repo's `rust\target`), `docs\`, the Rust skills. Done: install record complete; JSON valid; no UNPROVEN/KNOWN-BAD file present; every hook command path exists. Kept until 08 passes. Token line: `token limit 10.0 M (expected about 5.5 M, basis RT §3 S2.1 Sonnet build)`.

**04 install-audit** (Sonnet, high, by the user's approved departure A11; kind `run`; its two table helpers run on Haiku, kind `extract`; `token limit 10.1 M (expected about 1.8 M, basis hc1-0110 read)`, helpers `token limit 2.0 M (expected about 0.83 M, basis hc1-0110 extract)`. The Opus figures below are superseded.) Started fresh after the orchestrator placed the staged settings, so it is also the fresh-session check that they took effect (placed file hash equals the staged file; this session's own calls appear in the window-ceiling and tier-hook logs). Task: one blind audit of session 03's change against HI and this plan's 2.1 list: every installed file traces to a PROVEN block, hashes match the source (or the recorded edit), nothing UNPROVEN or KNOWN-BAD present, settings merged with the pruning keys and the Rust skills intact, edits within C5. Two Sonnet helpers (kind `extract`, type lean-read; `extract` rather than `read` because creep-gate treats a start with review words as a review unless its kind is build/locate/extract/collect/orchestrate, HI L272): one hashes and lists `.claude\` against the install record, one tabulates each installed item's HI block. Gets the install record and the files, not session 03's closing message. Destroyed after its verdict is relayed and any repair landed. Token line: `token limit 15.6 M (expected about 8.7 M, basis hc1-0110 refute)`; helpers `token limit 2.0 M (expected about 0.9 M, basis r58-0102)`.

**05 orch-doc-review** (Opus, high; kind refute). Task: one blind review of 01's document and ledger against the sources and `MANIFEST.md` (hashes unchanged). Reads the canonical sources in full itself (binding: never from summaries); two Sonnet `extract` helpers (lean-read; kind chosen for creep-gate, HI L272) each match one source group's headings to ledger rows mechanically. Breaking = a dropped or silently changed rule, an EMS rule kept where harness-engineering conflicts, a binding decision contradicted, a Part 0 row missing. Destroyed after verdict and repair. Same token lines as 04.

**06 enforce-wire** (Sonnet, high, by the user's approved departure A11; kind `build`; it writes its files itself with no helper; `token limit 10.0 M (expected about 5.5 M, basis RT §3 S2.1)`. The Opus and helper figures below are superseded.) Task: map every rule of the reviewed project document to its enforcement: an installed hook (and its config), a written rule in `CLAUDE.md`, or "unenforced, needs the user's decision" (C12). Writes the final `tier-routes.json` from the document's routing table (if the write to `.claude\hooks\` is refused, it stages the file in `docs\plan\staged\` and stops for the orchestrator; settings are never touched), the project `CLAUDE.md` (points every session at `docs\orchestration\ORCHESTRATION.md`, to be read in full; the binding decisions; the role-to-skills table), and a brief template carrying the token limit line, kind prefix, Deliverable line and skill-load lines per role. No new hooks. Kept until 08 passes. Token lines: lead `token limit 18.6 M (expected about 8.1 M, basis hc1-0110 analyse)`; helper `token limit 10.0 M (expected about 5.5 M, basis RT §3 S2.1)`.

**07 enforce-review** (Opus, high; kind refute). Task: one blind review of 06's matrix, routes, `CLAUDE.md` and template against the reviewed document and the install record. Destroyed after verdict and repair. `token limit 15.6 M (expected about 8.7 M, basis hc1-0110 refute)`.

**08 smoke-test** (Sonnet, medium; kind test; Haiku `test` helpers). Task: in a fresh session started after 07, prove live that the harness loads: hooks fire (a helper start without a kind prefix is refused by tier-hook; a start with a wrong model for its kind is refused; window-ceiling and count-gate write their logs; creep-gate refuses a review of a review); the settings are in force (1-character skill descriptions; pruned tools and servers absent per CP §7; `ccd_session`, `ccd_turn`, SendMessage present; each plugin id in `enabledPlugins`, guessed by the pruning session, matches a real installed plugin, else it is reported for correction); `lean-read` is offered; a Haiku helper briefed as a planner reads no Rust skill, and one briefed as a Rust executor with an error-handling task reads exactly `rust-error-handling\SKILL.md` (checked from the helper transcripts); a planner probe reads the orchestration document in full (Read calls cover every line). Record-guard is probed by piped JSON, never a live edit. Kept while any check fails (re-runs only the failed checks after the owner's repair); destroyed once all pass or the user accepts the failures. `token limit 2.6 M (expected about 1.4 M, basis hc1-0110 run)`; each test helper `token limit 1.5 M (expected about 0.5 M, basis RT §3 PROBE)`.

**09 handover-feed** (Sonnet, high; kind build-invariant, Sonnet under Part 0 A3, judged by Opus session 10). Task: build the smallest hook that feeds the orchestrator's hand-over file back after the user types `/clear`, per §2.6. It is new code, not a PROVEN component (§2.6), built because the user asked for it in words (KR K18: no experiment without the person's word). Stages settings and, if `.claude\hooks\` is refused, the hook files in `docs\plan\staged\`. Skills: none. Kept until 10 passes. `token limit 10.0 M (expected about 5.5 M, basis RT §3 S2.1 Sonnet build)`.

**10 handover-check** (Opus, high; kind refute). Started fresh after 09p. Task: one blind check of the feed: reads 09's hook code against §2.6's requirements, runs its tests and the piped-JSON failure cases, then an end-to-end test in a throwaway Haiku session that the **orchestrator clears with its `clear_session` tool**. The user never enters another session (the user's ruling). The order: first a clear with no hand-over (must fail loudly), then a marker hand-over is written, cleared again, and the marker must come back. It checks that started sessions and helpers are never fed, and records whether links to started sessions survive a clear. **Explicit finding F1: whether `clear_session` fires SessionStart with source `clear` exactly as a typed `/clear` does.** If it does not, 10 says so plainly and lists what stays unproven until the user's first real `/clear` in the orchestrator's own window. The safeguard at that first use is the fail-loud notice, which appears in the orchestrator's window, where the user is. Whether the user sees `systemMessage` in the desktop app is unproven until that first real `/clear`. Destroyed after its verdict is relayed and any repair landed; the throwaway sessions are archived on the user's yes. `token limit 15.6 M (expected about 8.7 M, basis hc1-0110 refute)`; each throwaway session `token limit 1.5 M (expected about 0.5 M, basis RT §3 PROBE)`.

Session 06 is kept until 10 passes (not 08), to add the feed's row to the enforcement matrix from 09's record.

### 2.5 Cost of the phase

Per session, after the user's decisions of 2026-12-05 (04 and 06 on Sonnet, A11). L is the token limit and E the expected cost, in M tokens. A session's figure includes its helpers or probes (Part 1 §1.5 bases).

| # | Session | Lead L / E | Helpers or probes L / E | Total L / E |
|---|---|---|---|---|
| 01 | orch-doc-author (Opus) | 18.6 / 8.1 (hc1-0110 analyse) | 3 × 2.0 / 0.9 (r58-0102) | 24.6 / 10.8 |
| 02 | git-init (Haiku) | 2.0 / 0.83 (hc1-0110 extract) | none | 2.0 / 0.83 |
| 03 | harness-install (Sonnet) | 10.0 / 5.5 (RT §3 S2.1) | none | 10.0 / 5.5 |
| 04 | install-audit (Sonnet) | 10.1 / 1.8 (hc1-0110 read) | 2 Haiku × 2.0 / 0.83 (hc1-0110 extract) | 14.1 / 3.5 |
| 05 | orch-doc-review (Opus) | 15.6 / 8.7 (hc1-0110 refute) | 2 × 2.0 / 0.9 (r58-0102) | 19.6 / 10.5 |
| 06 | enforce-wire (Sonnet) | 10.0 / 5.5 (RT §3 S2.1) | none | 10.0 / 5.5 |
| 07 | enforce-review (Opus) | 15.6 / 8.7 (hc1-0110 refute) | optional 1 × 2.0 / 0.9, not counted | 15.6 / 8.7 |
| 08 | smoke-test (Sonnet) | 2.6 / 1.4 (hc1-0110 run) | about 5 probes × 1.5 / 0.5 (RT §3 PROBE; the S6 Opus probe capped at 0.3) | 10.1 / 3.9 |
| | **01-08** | | | **106.0 / 49.2** |
| 09 | handover-feed (Sonnet) | 10.0 / 5.5 (RT §3 S2.1) | none | 10.0 / 5.5 |
| 10 | handover-check (Opus) | 15.6 / 8.7 (hc1-0110 refute) | 2 throwaway sessions × 1.5 / 0.5 (RT §3 PROBE) | 18.6 / 9.7 |
| | **09-10** | | | **28.6 / 15.2** |
| | **01-10** | | | **134.6 / 64.4** (cap 93 M, C11: the user raised it from 62 M to 77 M to cover 09-10, then to 93 M: "Raise to 93M") |

S1 token-counter (Haiku, support): first run 2.6 / 1.4 (hc1-0110 run); each re-run before a wave 0.5 / 0.15 (hc1-0104, the fixed load of a fresh session of 56-60 K, plus one command). By HK §3 every step of the job is priced and counts against the cap ("Price every step", t7-0602), so S1's runs are counted and shown as their own row inside the 77 M (about 1.4 + 8 × 0.15 ≈ 2.6 M expected over the phase). The user set 77 M from the 01-10 figures, so if they want S1 outside the cap, it is their call.

HK mistake 1 (builders ran 2.3 times their plan) is a known risk under the user's 93 M cap. The cap was set at the expected level on purpose, so that an overrun stops the job and the orchestrator asks the user (C11).

### 2.6 The orchestrator's hand-over feed after `/clear` (C10)

**What exists in the sources.**
- PROVEN: the *rule* to hand over through a state file `.harness/<NAME>-STATE.md` naming `Session <first 8 of the id>, kind orchestrate`, at the measured point 247-273 K (HK §5; KR K7; HI 4.1-2 and L1156 PROVEN), and window-ceiling, which lets only that write through past the line (HI L210-220, PROVEN, installed by 03). The state file's contents: RT §5 / RT L337 fixed fields (batch, units, agent ids, commits, landings, suites, meter, next step).
- PROVEN: the successor starts on a turn the person types; plan the hand-over for when they are there (HK §5; KR K17; HI L1158).
- PROVEN but not installed: library-start, a SessionStart hook that prints `additionalContext` at start/resume/clear/compact, cut at 9,000 characters (HI L401-410). It was seen live at start and after compaction (r57-0154), **never after `/clear`**; it injects a fixed orientation text, so feeding a hand-over means new code ("needs edits (template)", HI L97).
- UNPROVEN: kit-start, the Rust SessionStart hook that injects the `.harness/` state files on startup, resume, clear and compact (HI L460-465). This is the user's design almost exactly, but it is UNPROVEN and never ran as a wired hook (HI L76).
- KNOWN-BAD: snapshot-before-compaction (+6.1 % tokens against a notes file, HI L965). It does not apply: the hand-over here is a file the orchestrator writes on purpose.
- **So no PROVEN component feeds a hand-over back after `/clear`.** The feed is new code, built only because the user asked for it in words (KR K18). It reuses the PROVEN state-file rule and library-start's injection form.

**What the official Claude Code docs say** (hooks reference `https://code.claude.com/docs/en/hooks.md`, sessions `https://code.claude.com/docs/en/sessions.md`, read 2026-12-05 by a helper; quotes in brief 09):
- SessionStart fires after `/clear` with matcher and `source` `clear` (other sources: `startup`, `resume`, `compact`, `fork`).
- Output reaches the model as plain stdout or JSON `hookSpecificOutput.additionalContext`, before the first prompt; the user's prompt waits for synchronous SessionStart hooks.
- All injected strings are capped at 10,000 characters. Beyond that, the output becomes a file path plus a 2,000-character preview, and there is no setting to raise the cap.
- `systemMessage` is "shown to the user". An exit code 2 shows stderr to the user, but SessionStart **cannot block**: the session proceeds.
- Subagents have their own SubagentStart event; whether SessionStart also fires inside a subagent is not documented.
- The same hook events fire in the desktop app.
- **The docs do not say** whether `/clear` keeps the `session_id`, and no input field links to the session before the clear. The input carries `session_title` when a custom title is set, and sessions.md says the session after `/clear` keeps a name set with `--name` or `/rename`.
- Whether a cleared session keeps its links to sessions it started: the docs are silent.

**Design 09 builds (smallest documented mechanism).** One Node hook, `handover-feed.mjs`, registered twice:
1. **PostToolUse `Write|Edit`** (recorder): when the written path is `.harness/ORCHESTRATOR-STATE.md`, it appends `{time, session_id, session_title, sha256, bytes}` to `.claude/logs/handover-writes.jsonl`.
2. **SessionStart matcher `clear`** (feed):
   - It acts only if `source` is `clear` and the input has no `agent_type`/`agent_id`.
   - The cleared session must be the orchestrator: its `session_title` equals the `Orchestrator title:` line of the hand-over, or its `session_id` equals the last recorded writer's id. If neither matches, it feeds nothing and shows a short notice.
   - It feeds `additionalContext` only if the file exists, is not empty, ends with its `DONE <time>` line, and its SHA-256 equals the last recorded write. It must also not have been fed already; a second `/clear` with no new write fails.
   - The file must be at most 6,000 characters (hard stop at 9,000, below the 10,000 cap).
   - On any failure it feeds no file content. Instead it sets `systemMessage` (visible to the user) and an `additionalContext` line, "HAND-OVER NOT LOADED: <reason>. Do not continue; tell the user", and writes stderr. Exit code 0, because SessionStart cannot block.
   - Every decision is logged to `.claude/logs/handover-feed.jsonl`.
- Hand-over format, `docs\harness\HANDOVER-TEMPLATE.md`: a pointer file, not a copy. It holds the fields `Orchestrator title`, `Session <8>, kind orchestrate`, `Cap <n> M tokens`, the sessions started (name, `local_` id, state, brief path), files of record by path, open user decisions by id, the meter reading, the next step, and `DONE <time>` last.

**Where the user's design and the sources differ** (each needs no action unless the user says otherwise):
1. The sources' successor is a new session the person starts (HK §5; KR K7 "say a fresh session is needed"); the user reuses the same window through `/clear`. The docs describe `/clear` as starting fresh with an empty context and saving the previous session, so in effect it is a new session; only the trigger differs.
2. The feed is not PROVEN (above). The user's word covers building it; session 10 is its only evidence.
3. KR K7 says to commit the hand-over. C2 (no commits until the user says) still holds, so the hand-over is not committed.
4. "Certainty": a SessionStart hook cannot stop the session, so a failure cannot be made to block. It can only be loud (`systemMessage` plus the context line) and tested end to end. The user never enters another session, so session 10 tests on a throwaway session that the orchestrator clears with `clear_session`. Whether that fires SessionStart with source `clear` exactly as a typed `/clear` does is finding F1. Whether the user sees `systemMessage` in the desktop app can only be shown at the user's first real `/clear` in the orchestrator's window. Until then it is unproven, and the fail-loud notice in that window is the safeguard.
5. Identifying the orchestrator depends on behaviour the docs leave open: whether `session_title` reaches the hook in the desktop app, and whether `/clear` keeps the `session_id`. If session 10 finds neither works, the feed refuses every time, and the user decides C18.
6. window-ceiling recognises the coordinator by the `Session <8>` line. If `/clear` changes the session id, the resumed orchestrator's first write must update that line (inside its C10 exception).

---

## Part 3. The rest of the timeline (phase level only)

No product design here. Each phase lists the session types it needs (routing per Part 1 §1.1), what it must receive, and the user's decisions that must exist before it starts.

Every phase runs under the harness from Phase 1 and the project document `docs\orchestration\ORCHESTRATION.md`; every session gets a brief file; every deliverable gets at most one blind review (HK §6; KR K5); the orchestrator only starts sessions and passes messages; a token cap per phase is agreed before its first wave (HK §3; KR K3).

### Phase 2. Product definition

- Goal: a written product definition (scope, features with priorities, explicit non-goals, red lines, principles), from the EMS inventory and the market research. Not an architecture.
- Receives: Phase 1 done (smoke test passed); ML (especially §8-§12, lines 343-464); EI (ranked shortlist lines 55-70, §11 lines 587-610, §12 lines 614-642, Part B lines 646-816); the user's answers to P-1 to P-14.
- Session types: product planner (Opus lead; Sonnet helpers extract EI and ML sections with line refs); an "EMS port ledger" executor (Sonnet) mapping every one of the 322 EI index rows and 99 Part B rows to in / later / out with a reason (binding: EMS features mined exhaustively, nothing dropped silently); one blind review of the definition (Opus) and one of the ledger (Opus).
- Produces for Phase 3: `docs\product\DEFINITION.md`, `docs\product\EMS-PORT-LEDGER.md`, `docs\product\PRINCIPLES.md` (the parked UI rule, EI lines 416-420 and 466-476, is written down here when UI work starts), the open-risk list.
- Decisions needed before it starts:
  - P-1 target country first (ML Q1, line 454);
  - P-2 platforms, Android only or iOS too (ML Q2, line 455; EI lines 178, 606 "decide early");
  - P-3 who owns the phone, driver or employer (ML Q3, line 456);
  - P-4 whether vehicle hardware is acceptable: BLE beacon, ELM327 dongle, fuel sensors (ML Q4, line 457; EI B3.16 line 720 "name the first device");
  - P-5 who buys, the reward budget norm, whether the app handles money (ML Q5, line 458);
  - P-6 cross-household competition pool and consent; leaderboard framing, since EMS forbids peer comparison (ML Q6, line 459; EI lines 476, 678);
  - P-7 cloud posture: vendor server, self-host, device-local, end-to-end encryption (ML Q7, line 460);
  - P-8 languages and scripts (ML Q8, line 461);
  - P-9 how punitive flags may be; any pay deduction (ML Q9, line 462; EI line 679, labour-law check);
  - P-10 legal counsel on the unverified legal conclusions (ML Q10, line 463; appendix line 471);
  - P-11 budget for commercial map APIs (ML Q11, line 464);
  - P-12 confirm the missing EMS "July 2026 strategy review" stays out of scope (EI lines 48, 419; binding decision);
  - P-13 selfie and biometrics policy (EI line 746; ML D4);
  - P-14 data retention period (ML M11, line 423: "retention limit", period not stated).

### Phase 3. Architecture and stack choice

- Goal: architecture decision records and the chosen stack, inside the binding constraint "Rust, little cloud-API dependency".
- Receives: Phase 2 deliverables, reviewed; EI §1 (lines 89-124, cloud dependencies 105-113) and B8.16-B8.19 (lines 799-802: architecture aids and the anti-roadmap); ML §7 (lines 296-339) and §9 (lines 371-389); RS §9 role map and §10 gaps (no skill covers testing, workspace layout, performance).
- Session types: architect (Opus lead; Sonnet `collect` helpers per option with sources); one blind architecture review (Opus). Spikes are experiments and need the user's word each (KR K18; binding "no experimentation").
- Produces for Phase 4: ADRs under `docs\architecture\` (client technology, Rust core boundary, sync and storage, maps and tiles, push, attestation, tenancy, hosting), module map, test strategy, build-plan seed (units, dependencies, file ownership), updated role-to-skill map.
- Decisions needed before it starts:
  - P-15 client technology: Kotlin, Rust core via UniFFI, Flutter, Tauri-mobile (EI lines 187-190, 504-505);
  - P-16 iOS now or later (follows P-2);
  - P-17 device attestation: Play Integrity is a Google cloud API with a 10,000/day quota (ML line 170), against the low-cloud goal;
  - P-18 hosting and data residency (ML lines 287, 460; EI B8.17-B8.18);
  - P-19 distribution channel: Play Store with its monitoring-app policy, or an internal APK (ML line 273; EI line 753);
  - P-20 push transport: FCM vs UnifiedPush/ntfy (EI line 568);
  - P-21 map tiles and routing: self-hosted OSM or a commercial free tier (ML §7.5; follows P-11);
  - P-22 payment rails, if any (EI B2.8 line 698; ML line 458);
  - P-24 whether the audit skill may run networked cargo tools (`cargo audit/deny/geiger`; RS item 3, line 238).

### Phase 4. Build

- Goal: the product built in units, one session per unit, under the project document's routing, widths and token limits.
- Receives: Phase 3 ADRs and build plan, reviewed; the deferred PROVEN components installed first (plan-gate with a project `plan.json`; kit-queue; kit-unit with a cargo `kit.json`; Cargo `[workspace.lints]` and clippy `-D warnings` landing gate; one `CARGO_TARGET_DIR` per unit outside OneDrive) (Part 2 §2.1 "Deferred"); the EMS test vectors to port first (EI line 642).
- Session types: build planner (Opus); Sonnet build executors per unit, each in its own worktree cut by its parent, never by `isolation: "worktree"` (RT §9 row 3; HI 4.1-11); Haiku sessions for builds, test runs and scripts; one blind Opus refuter per unit (RT §7 Reviews; HK §6); Sonnet test writers.
- Produces for Phase 5: landed units with passing checks on the merged head (HK §5), per-unit result files, the open-risk list.
- Decisions needed before it starts: P-25 the build's token cap and widths; P-26 worktree-parallel units and where unit copies live (outside OneDrive, HI L1261); P-27 commit and merge authority (SP §7.7 records such a delegation as a decision); P-28 CI: local only, or a hosted CI (a cloud dependency); and part A3 (who builds invariant-sensitive code).

### Phase 5. Review and audit

- Goal: an independent check of the whole product against the definition, the ADRs and the security skill, by sessions separate from the build.
- Receives: Phase 4 merged head; the definition; the ADRs; the open-risk list.
- Session types: security auditor (Opus lead; loads `rust-security-audit` in full per RS §9; Sonnet helpers per audit section); privacy and consent reviewer (Opus); field-test protocol planner (Opus) and field-test runners (Sonnet; the user or a driver holds the phone); Haiku dependency and build scans. One review per deliverable; repair only for breaking findings (HK §6).
- Produces for Phase 6: audit verdicts, the fix list, device evidence per phone model (ED §10: a reliability claim about geofencing needs device evidence across the phone models in use; SP standing rule 2).
- Decisions needed before it starts: P-29 which phone models form the test fleet; P-30 who carries the test phones and drives; P-10 answered.

### Phase 6. Release

- Goal: a signed release to the first households.
- Receives: Phase 5 verdicts with no open breaking finding; consent and data-use screens in the chosen languages (ML M11).
- Session types: release planner (Opus); Haiku build-and-sign session; Sonnet store-listing and documentation executor; one blind release review (Opus).
- Produces: the release artifact, the rollback plan, the support runbook.
- Decisions needed before it starts: P-19 confirmed; P-31 signing-key custody; P-32 pilot households and the support contact; P-33 pricing (ML Q5 covers the buyer; the product's own price is not stated in ML).
