# ENFORCEMENT-MATRIX

Session 06 (enforce-wire), 2026-12-05. Deliverable: this file, with `CLAUDE.md`, `docs\harness\BRIEF-TEMPLATE.md` and the staged routes file (`archive\docs\plan\staged\enforce\`, manifest `PLACEMENT.md`). Read in full: `docs\orchestration\ORCHESTRATION.md` (DOC, 352 lines; review verdict PASS after repair), the four live hooks, `.claude\settings.json`, `INSTALL-RECORD.md`, the inventory §2.2 and §2.11. No hook, script or settings key was added; nothing under `.claude\` was written by this session. **`CLAUDE.md`:** this session's Write of the project-root `CLAUDE.md` was refused by the app's permission classifier and not retried another way; it is staged at `archive\docs\plan\staged\enforce\CLAUDE.md` (placement item 1 in `PLACEMENT.md`). Rows of type C are carried by that file once placed.

## Summary

227 rows (DOC §0-§16; §14 and §16 by table row). By primary enforcement type:

| Type | Rows |
|---|---|
| **hook** (H): an installed hook refuses or notices it | 36 |
| **CLAUDE.md line** (C): text only, no hook sees it; needs the user's decision (C12) | 20 |
| **brief template field** (T): text only, no hook sees it; needs the user's decision (C12) | 28 |
| setting or app (A, not an installed hook) | 8 |
| record, nothing to enforce (R): outside the rule count | 32 |
| **unenforced** (U): nothing carries it; needs the user's decision (C12) | 103 |

Of the 195 rows that are rules (227 less 32 records): **36 are enforced by an installed hook**, 8 by a setting or the app, and **151 are enforced by no hook** (48 text-only rows in `CLAUDE.md` or the template, 103 unenforced). Every one of the 151 is marked **needs the user's decision (C12)**; until `CLAUDE.md` is placed the 20 `CLAUDE.md` rows are carried by nothing at all. Most of the 103 are judgement rules that no hook can see from tool calls (reading habits, review content, verdict form, evidence form, parallel-writer rules). The ones a user could still ask a hook or a setting for are the **mechanical** gaps: C1/C2 (`git push`, `git commit`: also reachable by a `permissions.deny` entry, a settings change), C11/§5.5-5.8/C20 (cap and meter: fanout-gate was left out, C6), §4.4 (heavy-command queue), §4.5 and §4.9 (nested helpers, worktree isolation), §0.2 (source copies, record-guard C7), §3.3 (helper model under an Opus parent), effort (§11.5, A9), child sessions (reviews, widths and counts are only seen for helpers; finding 3), and, for the text-only C19 rows, a refusal of AskUserQuestion (record-guard clause 3, C7).

**Unenforced rows (U):** §0.2, §1.C1, §1.C2, §1.C11, §2.3-2.5, §3.3, §3.9-3.12, §4.1, §4.4, §4.5, §4.8-4.10, §5.4-5.9, §6.11, §6.13-6.21, §7.2, §7.5, §7.7, §7.9, §7.11-7.13, §8.3, §8.7-8.18, §9.1, §9.3-9.7, §10.6, §10.7, §10.9-10.11, §10.13, §10.14, §11.3, §11.5, §12.1-12.4, §12.6, §12.8, §13.7, §14.1, §14.3, §14.5, §14.10, §14.11, §14.13-14.15, §14.18, §14.20, §14.21, §14.24, §14.25, §16.A4, §16.A9, §16.B4, §16.B7-B9, §16.C1, §16.C2, §16.C6, §16.C7, §16.C11, §16.C14, §16.C18, §16.C20.

**Types** (one primary type per row; "also" is in the text): **H** hook: an installed hook refuses or notices it, with the code line. **C** `CLAUDE.md` line (the file states it; no hook sees it: text only, marked for C12). **T** brief template field (`docs\harness\BRIEF-TEMPLATE.md`; no hook checks it: text only, marked for C12). **A** a setting or the app itself, not a hook this project installed (`settings.json` key, the app's own refusal). **R** a record, a measured number or a status note: nothing to enforce, so it is outside the unenforced count. **U** unenforced: nothing installed carries it; every U row, and every C and T row, is **needs the user's decision (C12)**, because a new hook needs the user's word (RULES.md K18; timeline Part 0 C12).

**Row ids.** `§n.k` is the k-th bullet (or table, marked T) of DOC section n, in file order; §1 uses the document's own decision numbers D1-D9 and its settled ids (C1, C2, C3, C10, C11, A11); §14 rows use the table's row number; §16 rows use their own ids. A rule that DOC states twice has one row at its first place.

**Hook files and what each sees** (code lines are of the files under `.claude\hooks\`): **WC** window-ceiling.mjs (PreToolUse `*`, settings.json:84-90); **TH** tier-hook.mjs (`*`, settings.json:91-96); **CG** count-gate.mjs (`Agent|Task|SendMessage`, settings.json:97-102); **CR** creep-gate.mjs (`Agent|Task`, settings.json:103-108). All four fail open on an error or unreadable input (WC:437-439, TH:23-26, CG:117 and 181, CR:288-290) except TH when the routes file is unreadable (TH:42-44, refuses every start). Installed but not hooks: `skillListingMaxDescChars: 1` (settings.json:53), the `permissions.deny` list (settings.json:55-76), `lean-read.md`, six Rust skills. Not installed: fanout-gate (C6), record-guard (C7), library-start (C8), the journal, `kit-*`.

**Findings of this session that change how rows read**
1. TH never sees effort (the JavaScript hook ignores `efforts`, TH header line 6; inventory L224, L243). Effort is unenforced everywhere (A9, §11.5).
2. TH:61 lets through any `start_session` with `initiation: "offer"` or a `proposal_id` unchecked; a card the user approves carries no model or kind check.
3. CR and CG match only `Agent|Task` (and CG `SendMessage`); `start_session` is not matched (CR:38-39, CG:118-122). Reviews, widths and counts of **child sessions** (04, 05, 07, 08, ...) are not seen; only helpers are.
4. CR's owner escape (`owner: r57-NNNN`, CR:219-227) reads HE's `library/journal` (HE source, not in this repo), which is absent here: the escape never fires. Its refusal text says "CLAUDE.md rule 8" (CR:282); the project `CLAUDE.md` has no numbered rules (the text is only a label).
5. WC's coordinator form needs a `.harness\*.md` file naming `Session <8 characters>` and `kind orchestrate` (WC:237, 407-411; DOC §7). `.harness\` does not exist yet, so until the orchestrator writes its hand-over file every session, the orchestrator included, gets the checkpoint form (WC:410), and WC lets AskUserQuestion pass past the line (WC:320), the opposite of C19.
6. WC's hand-over paths allow writes only under `.harness\` (state, briefs, units), the session scratchpad and `side-session-notes` (WC:260-274). It also lets `git commit` pass (WC:277) although C2 forbids commits; the hook does not know C2.
7. CR:103: a line that begins (after spaces, `>`, `*`, `#`, `-`) with `Deliverable:` in a session's own messages is taken as its deliverable. The project `CLAUDE.md` therefore has no line that starts with `Deliverable:` (a placeholder there would become every session's "deliverable" and CR rule 5 would hold every review until a file named `<path>` changed). Briefs carry the real line.
8. CG:147 and CG:47: a malformed `.harness\WIDTHS.md` line refuses every start (inventory L255, N9). No WIDTHS file exists; the 20 limit (CG:164-166) is the only live count rule.

## Matrix

| Id | Rule | Type | Enforcement | What it cannot see / gap |
|---|---|---|---|---|
| §0.1 | Precedence: user decisions, then HE, then EMS; every session and helper reads this document **in full** before work (CLAUDE.md "Read first"; DOC line 3) | H (also C) | `read-gate.mjs` (PreToolUse `*`, settings.json entry added by this note): refuses every call but a Read of the document until its lines 1-N are covered by successful Reads since the last compaction; each helper judged on its own file; fail open | sees only the Read tool (not a copy read another way); does not check that the session understood or follows it; a same-length edit of the document after the read is not noticed; fails open on any error, unreadable transcript or missing data file; live check PASSED, `archive\docs\harness\reviews\read-gate-live-check.md`, 2026-12-05 13:53 (compaction, fork helper and context-clearing risks not settled there) |
| §3.R | Re-read after a compaction (user, 2026-12-05: "agents may choose to forget to read them") | H | `read-gate.mjs`: a `compact_boundary` line resets coverage | preserved-across-compaction reads are not counted (an extra re-read, never a lock-out); compaction reset itself not exercised in the live check `archive\docs\harness\reviews\read-gate-live-check.md`, 2026-12-05 13:53 |
| §0.2 | Source copies under `docs\orchestration\source\` are never edited | U | none (record-guard not installed, C7) | any Write/Edit passes; needs the user's decision (C12) |
| §0.3 | Status tags and the PROVEN scale | R | n/a, a legend | |
| §0.4 | Paths in this project (`.harness\`, `docs\`; HE programs not here) | R | n/a; WC:98, 271-273 and CG:47 hard-code `.harness\` | |
| §1.D1 | HE single source of truth; only PROVEN installed; no experimentation | C | `CLAUDE.md` line (the harness-engineering bullet of "The user's rules", verbatim) | no hook stops an install or an experiment; needs no further decision if the user accepts the line; text only; needs the user's decision (C12) |
| §1.D2 | From EMS only its orchestration document; HE wins | C | `CLAUDE.md` line (the EMS bullet, DOC §1 decision 2 verbatim) | nothing checks sources used; text only; needs the user's decision (C12) |
| §1.D3 | Document used in full, never from summaries; enforced by hooks and guards | C | `CLAUDE.md` line "read in full"; this matrix lists the rest | a read of the whole file is not checked (session 08 S10 probes it once); text only; needs the user's decision (C12) |
| §1.D4 | One session, one task; destroyed only when done | C | `CLAUDE.md` line (the one-session bullet, verbatim) | no hook sees a second task or a delete; text only; needs the user's decision (C12) |
| §1.D5 | Skills per role, never loaded into every helper | C | `CLAUDE.md` role-to-skill table; template field "skills to load"; also A: `skillListingMaxDescChars: 1`, settings.json:53 | a session may Read any skill path; no hook sees a Read of `.claude\skills\`; text only; needs the user's decision (C12) |
| §1.D6 | Routing by cost: Fable only ~600k+, Opus leads, Sonnet works, Haiku trivial; model and effort right at start | H | hook TH: refuses a start with no kind (TH:69-72), no model (TH:75-78), `mythos` (TH:80-83), a model the kind does not allow (TH:84-87); routes: Fable only on `large-context`, Opus on `orchestrate`, `orchestrate-deep`, `analyse`, `refute` | effort not seen (TH header); a wrong kind passes; "Sonnet runs every helper of an Opus session" not seen (TH has no parent model); TH:61 skips card starts |
| §1.D7 | The orchestrator never reads or writes files (exceptions C3, C10) | C | `CLAUDE.md` line (the orchestrator bullet, verbatim, with a pointer to the document's exceptions) | no hook knows which session is the orchestrator or blocks its Read/Write; text only; needs the user's decision (C12) |
| §1.D8 | EMS "three things per page" parked until UI work | C | `CLAUDE.md` line (the UI bullet); also H: no `design` kind in the routes, so TH:69-72 refuses `design:` starts | a session can still do UI work under another kind; text only; needs the user's decision (C12) |
| §1.D9 | C19: sessions never address the user; end with `BLOCKED:` | C | `CLAUDE.md` line (C19 block); template field "Talking to the user" block | nothing blocks AskUserQuestion (record-guard clause 3 not installed, C7); WC:320 lets it pass past the line; no check that an end starts `BLOCKED:`; text only; needs the user's decision (C12) |
| §1.C1 | git in place, one initial commit, no remote, no push | U | none; the one commit is a past act (session 02) | no hook sees `git remote add` or `git push`; needs the user's decision (C12) |
| §1.C2 | No session commits anything else until the user says so | U | none | WC:277 allows `git commit` past the line; CR does not see Bash; needs the user's decision (C12) |
| §1.C3 | `.claude\settings.json` placed only by the orchestrator, from staged files | A | the app refuses a helper session's Edit of files under this folder's `.claude\` ("This session only shares the folder", INSTALL-RECORD "The refusal"); template "must not" line | the app's guard is not a project hook; it was seen on Edit only; PowerShell `Copy-Item` into `.claude\hooks\` and `.claude\agents\` worked once (INSTALL-RECORD), so a Bash/PowerShell write is not stopped; needs the user's decision (C12) for that gap |
| §1.C10 | The orchestrator writes its own hand-over file (an exception the user granted) | R | not a refusal: window-ceiling only lets such writes pass past the line, and only to `.harness\<x>state.md`, `.harness\briefs\*.md`, `.harness\units\*` (WC:260-274, 308-311); it decides nothing about who writes | session 09's hand-over file must match that pattern or WC refuses it past the line; feed after `/clear` is session 09's (row added when `HANDOVER-FEED.md` arrives) |
| §1.C11 | Job cap 77 M for sessions 01-10; spent + unused limits + new limit under the cap | U | none; fanout-gate not installed (C6); counting is done by a run session (`docs\harness\TOKEN-COUNT.md`), not a hook | nothing refuses a start past the cap; needs the user's decision (C12) |
| §1.A11 | Sessions 04, 06 on Sonnet high (kinds `run`, `build`); 01, 05, 07 on Opus | H | routes `run` and `build` allow `sonnet`; TH:84-87 | effort not seen |
| §2.1 | Role table: orchestrator, planner/author, executor, reviewer/auditor, tester: kind, model, effort | H | TH:69-87 with the routes file for kind and model of each role | the "Never" column (implements code; reviews its own work; reads author's reasoning; fixes what it finds) is U, see §2.3-2.5; effort not seen |
| §2.2 | Every session except the orchestrator never addresses the user (C19) | C | `CLAUDE.md` C19 block; template block | as §1.D9; text only; needs the user's decision (C12) |
| §2.3 | The coordinating session only coordinates | U | none | no hook sees what a session does; needs the user's decision (C12) |
| §2.4 | Sessions gather, analyse, build, verify; decisions belong to the user | U | none | needs the user's decision (C12) |
| §2.5 | A cheaper helper's verdict narrows an Opus brief, never removes the Opus work | U | none | needs the user's decision (C12) |
| §2.6 | Roles are the user's naming | R | n/a | |
| §2.7 | Program files belong to their owning planner; others report defects | T | template field "must not touch" | no hook protects a file by owner; text only; needs the user's decision (C12) for a hook |
| §3.1 | Give every helper and session a kind; pass the model; the call's model beats the agent file | H | hook TH: kind prefix (TH:65-72), explicit model (TH:75-78) | a wrong kind passes; start_session by offer/proposal skipped (TH:61) |
| §3.2 | Routing table (kind, model, effort) | H | `tier-routes.json` read by TH (TH:42-45, 73, 84-87); final file staged, see "Routes before and after" | effort column not seen; "Open" column is §16 |
| §3.3 | Helpers of an Opus session run on Sonnet whatever their kind (A4) | U | none | TH has no view of the parent's model, and `analyse`/`refute` helpers on Opus pass (A4 interim); needs the user's decision (C12) |
| §3.4 | Sessions 04, 06 on Sonnet high by user approval (A11) | H | routes `run`, `build` allow `sonnet` | recorded risk only; effort not seen |
| §3.5 | Never mythos | H | hook TH: `never` list, TH:80-83 | only for helper and `start_session` starts |
| §3.6 | Route data written by this project from the table (A10) | R | n/a: the existence of the routes file (the refusals it drives are §3.1, §3.2) | |
| §3.7 | Per-token meter weights | R | n/a | |
| §3.8 | Whether Sonnet/Haiku equal Opus on a job here is not measured | R | n/a | |
| §3.9 | Haiku only extracts into a fixed schema or locates; never inference or across files | U | routes allow Haiku only for `locate`, `extract`, `run`, `test` (TH:84-87) | a wrong kind passes; `additionalProperties:false` and the 100 K prompt limit not seen; needs the user's decision (C12) |
| §3.10 | Smaller model or lower effort wherever the output is the same | U | none | judgement; needs the user's decision (C12) |
| §3.11 | Use the lean helper type of the kind (`lean-read` only) | U | `lean-read.md` installed; nothing requires its use | TH reads no agent type; needs the user's decision (C12) |
| §3.12 | A one-command job is done in the session, not a helper | U | none | needs the user's decision (C12) |
| §3.13 | A session cannot change its own model or effort; whoever starts it sets both | H | hook TH requires `model` on every start (TH:75-78); template start line carries model and effort | effort not seen |
| §3.14 | Every agent's start names its kind first | H | hook TH: TH:65-72 | |
| §4.1 | Start together all work that can run together | U | none | needs the user's decision (C12) |
| §4.2 | Five Sonnet readers took 4 min and 767,000 tokens | R | n/a | |
| §4.3 | At most 20 helpers running, helpers of helpers counted | H | hook CG: refuses the 21st start or revival, CG:164-166 (limit CG:193-196); also WIDTHS lines CG:168-177 | child sessions; memory, CPU, tokens; a helper silent over 10.8 min drops out (CG:58, 162), so one killed by a restart is counted only until then, or until `--end` frees it at once (CG:80-88); a malformed WIDTHS line refuses all (CG:145-148) |
| §4.4 | Heavy test commands through a queue of at most 4 slots | U | none (no queue installed; a `width` line counts helper descriptions, not shell commands) | needs the user's decision (C12) |
| §4.5 | No middle helper between a session and its leaf helpers | U | none | CG counts depth but does not refuse nesting; needs the user's decision (C12) |
| §4.6 | Width does not change total tokens; best width not measured | R | n/a | |
| §4.7 | A fixed "three child sessions at a time" rule is withdrawn | R | n/a | |
| §4.8 | A unit is started once by one parent; agent id into the state file | U | none | needs the user's decision (C12) |
| §4.9 | Never start a helper with `isolation: "worktree"` | U | none | no hook reads `isolation`; needs the user's decision (C12) |
| §4.10 | No Workflow-script fan-out; absent result is not "nothing found"; nothing capped silently; command output to a log | U | none; `Workflow` is not in `permissions.deny` | needs the user's decision (C12) |
| §5.1 | Every brief carries `token limit N M (expected about E M, basis <record id>)`, N above E | T | template field "token limit line" | fanout-gate not installed (C6): nothing refuses a start without the line; text only; needs the user's decision (C12) for a check |
| §5.2 | Take E from the measured cost of the role; price every step | T | template: the limit line names the basis record | the value is not checked; text only; needs the user's decision (C12) |
| §5.3 | Table of measured role costs | R | n/a | |
| §5.4 | A limit is Q3 + 1.5 IQR of the same kind | U | none | needs the user's decision (C12) |
| §5.5 | Cap agreed first; spent + unused limits + new limit under the cap; `Cap <n> M tokens` line | U | none (fanout-gate not installed, C6) | needs the user's decision (C12) |
| §5.6 | Reserves pooled at the deciding session | U | none | needs the user's decision (C12) |
| §5.7 | Read the usage meter in an earlier message, at most 26 minutes old | U | none (fanout-gate not installed, C6) | needs the user's decision (C12) |
| §5.8 | Count tokens as input + cache creation + cache read + output; until C20 the orchestrator reads the meter | U | none; `docs\harness\TOKEN-COUNT.md` is a run session's output, not a hook | needs the user's decision (C12), same as C20 |
| §5.9 | A helper at its limit stops and reports; the parent decides | U | none (limits are not enforced while a helper runs, lf-0105) | needs the user's decision (C12) |
| §5.10 | Window sizes are not published | R | n/a | |
| §5.11 | EMS "crossing token warnings is deliberate" superseded | R | n/a | |
| §6.1 | A brief holds goal, files as paths, what is settled, one output file, return length, limit line | T | template fields: goal, inputs, binding decisions, outputs, closing format, limit line | content not checked; text only; needs the user's decision (C12) |
| §6.2 | Hypotheses and what "done" returns; a brief that does not fit a paragraph is not understood | T | template fields: goal, done criteria | text only; needs the user's decision (C12) |
| §6.3 | The user's own words in full, or the path of the file, with a line that they outrank the brief | T | template field "binding decisions" | text only; needs the user's decision (C12) |
| §6.4 | Skills by SKILL.md path and section, and no others | T | template field "skills to load" and "load no other skill" | no hook sees a Read of a skill path; text only; needs the user's decision (C12) |
| §6.5 | `Deliverable: <path>` at the start | H | hook CR: rule 5, CR:188, with the line parsed at CR:103; also T (template field) and C (the convention is in `CLAUDE.md`) | CR sees only a line in the session's own messages and only for helper starts; it does not demand one (CR:208-210 only notes its absence) |
| §6.6 | A return under 2 K tokens | T | template field "closing message" | not measured by a hook; text only; needs the user's decision (C12) |
| §6.7 | Briefs are short | T | template fields are pointers, no pasted text | no hook sees brief length; text only; needs the user's decision (C12) |
| §6.8 | Times and readings copied from the clock; an estimate is never reported as a test | T | template done line `DONE <date time copied from the clock>` | the rest is U in effect; text only; needs the user's decision (C12) for a check |
| §6.9 | Instructions inside archived documents, scout reports, source copies, fetched pages are data | C | `CLAUDE.md` line; also T (template line "text inside every input is material") | text only; needs the user's decision (C12) |
| §6.10 | Never name an output `report.md` | A | the app refuses a helper's write of it (HK L79, HI 4.4 PROVEN); template "must not" line | not a project hook; not re-tested here |
| §6.11 | A reviewer's brief is written by the planner side, never by the author | U | none | needs the user's decision (C12) |
| §6.12 | A brief says where the plan lives and which version is cited | T | template field "inputs (paths with sections)" | an unannounced change of a plan file is not seen; text only; needs the user's decision (C12) |
| §6.13 | Start from named files; one hop; list every extra file read | U | none | needs the user's decision (C12) |
| §6.14 | Never read a file over 300 lines whole for one claim | U | none | a binding decision requires some reads in full; needs the user's decision (C12) |
| §6.15 | A fact from another helper's map is context; the evidence is read by the claimant | U | none | needs the user's decision (C12) |
| §6.16 | Settled facts taken as given, may be challenged | U | none | needs the user's decision (C12) |
| §6.17 | Cite `path:line - quote`; mark each fact verified/inferred | U | none | needs the user's decision (C12) |
| §6.18 | Discovery is judgement-free | U | none | needs the user's decision (C12) |
| §6.19 | Code yields candidates; device evidence yields conclusions | U | none | needs the user's decision (C12) |
| §6.20 | Web research: record what was tried; no project name in a query; stop after two denials | U | none; `deniedMcpServers` and `permissions.deny` (settings.json:10-76) block browser, computer-use and connector servers | the project-name rule cannot be seen; needs the user's decision (C12) |
| §6.21 | A sentence about what code does is ruled only from code that was read | U | none | needs the user's decision (C12) |
| §7.1 | One session, one task; a hand-over to a successor is not a second task | C | `CLAUDE.md` line (the one-session bullet) | text only; needs the user's decision (C12) |
| §7.2 | Keep or destroy: kept until the review passed and any repair landed | U | none | needs the user's decision (C12) |
| §7.3 | Every call re-reads the whole window | R | n/a | |
| §7.4 | Hand over through a state file at the first quiet point past W*; only the hand-over passes | H | hook WC: notice from the warning line (WC:429-433), refusal past the hard line except hand-over calls (WC:420-428; handoverCall WC:308-324; paths WC:260-274) | coordinator form needs the named state file (WC:237; finding 5); the app's figure is ~5 K higher; "a helper still out"; it cannot start the successor; "commit" is not allowed here (C2) though WC:277 passes it |
| §7.5 | The state file has fixed fields; a coordinator names itself `Session <8>, kind orchestrate` | U | WC reads only the naming line (WC:237) | the fields are not checked; session 09's template (`HANDOVER-TEMPLATE.md`) carries them; needs the user's decision (C12) |
| §7.6 | A helper writes a checkpoint at about 330 K; a helper past its line writes its result under `.harness\units\` and returns | H | hook WC: helper form judged on its own transcript (WC:391-398, 407-411), refusal 420-428, `.harness\units\*` writes pass (WC:273) | helper transcript not found = no decision (WC:397) |
| §7.7 | A successor session starts only on a user-typed turn or after one of the starter's sessions ends | U | none (WC passes `start_session` as "successor", WC:315) | needs the user's decision (C12) |
| §7.8 | Helpers hand back through a file whose done line is written last; write files early | T | template: done line written last; output paths | not checked; text only; needs the user's decision (C12) |
| §7.9 | A parent never ends while its children run | U | none | needs the user's decision (C12) |
| §7.10 | The session that finishes records its results in its output file | T | template field "output paths" | text only; needs the user's decision (C12) |
| §7.11 | A done claim is not evidence: a stronger check on the merged result | U | none | needs the user's decision (C12) |
| §7.12 | Resume: step table and journal in the output file at once | U | none | needs the user's decision (C12) |
| §7.13 | Phase close: six questions in the closing message | U | the template closing format is the brief's (outcome, path, blockers), not the six questions | needs the user's decision (C12) |
| §8.1 | Run a test or review only if its result can change what is done next | H | hook CR: refuses a review when nothing was written since the last one finished (CR:195, rule 1) | tests are not seen (only words in the description); Bash writes unseen; child sessions unseen |
| §8.2 | Builders spent 4-10 % of their time in tests | R | n/a | |
| §8.3 | Split long test files and run them side by side | U | none | needs the user's decision (C12) |
| §8.4 | State `Deliverable: <path>`; build it, one targeted check, stop | H | hook CR: rule 5 (CR:188) holds a review aimed elsewhere until the deliverable changed; also T | needs the line in a message; writes through Bash unseen |
| §8.5 | One blind review per deliverable at most; no review of a review, panel, third review; repair only for breaking findings | H | hook CR: another review running (CR:186-187), review of a review (CR:189), third review (CR:190-191), no change since the last (CR:195), repair round unless "breaking" (CR:198-199) | child-session reviews (05, 07) unseen; a review whose description has none of the words (CR:62) passes; a review inside one helper unseen; `owner:` escape inert (finding 4) |
| §8.6 | Reviews are blind and fresh-context: no author reasoning or report | T | template field "must not touch" and "input paths" (the brief for a reviewer omits the report) | what a reviewer actually reads is not seen; text only; needs the user's decision (C12) |
| §8.7 | Reviews report only breaking faults | U | none | needs the user's decision (C12) |
| §8.8 | What a review names: version read, fail-before/pass-after, changed expectations | U | none | needs the user's decision (C12) |
| §8.9 | Verdict rules: CONFIRMED / REFUTED / UNVERIFIABLE | U | none | needs the user's decision (C12) |
| §8.10 | Three buckets: verified, open risks, refuted | U | none | needs the user's decision (C12) |
| §8.11 | Severity set by the judge, adjudications written with reasons | U | none | needs the user's decision (C12) |
| §8.12 | Analysts report every evidenced claim; the rest in a backlog | U | none | needs the user's decision (C12) |
| §8.13 | A check is shown failing once before its result is trusted | U | none | needs the user's decision (C12) |
| §8.14 | A source-reading test is a tripwire and lists what slips past | U | none | needs the user's decision (C12) |
| §8.15 | Check on the merged result | U | none | needs the user's decision (C12) |
| §8.16 | A test that fails under load is rerun alone once | U | none | needs the user's decision (C12) |
| §8.17 | Full suite only before a new dependency and at the end; undo a faulty merge | U | none | needs the user's decision (C12) |
| §8.18 | Never re-issue a mutating command after a timeout; re-check state | U | none | needs the user's decision (C12) |
| §9.1 | Two writers never edit the same file at once; landing in order through the check | U | none (`kit-unit` not installed) | needs the user's decision (C12) |
| §9.2 | Each parallel line owns named files; shared-file rules | T | template fields "output paths" and "must not touch" | not checked; text only; needs the user's decision (C12) |
| §9.3 | Contracts between parallel lines fixed in advance | U | none | needs the user's decision (C12) |
| §9.4 | Build-ahead classes (code, value, operations, evidence) | U | none | needs the user's decision (C12) |
| §9.5 | No undeclared splits | U | none | needs the user's decision (C12) |
| §9.6 | Ready to land; landing is the user's (C2) | U | none | needs the user's decision (C12) |
| §9.7 | A ruling that puts a file into a copied change is checked against that line | U | none | needs the user's decision (C12) |
| §10.1 | Cache lives 5 min (helper), 1 hour (session) | R | n/a | |
| §10.2 | Shell calls under 240 s; never 300,000 ms; longer work in the background with a log | T | template "must not" line | no hook reads a command's `timeout`; text only; needs the user's decision (C12) for a check |
| §10.3 | Do not poll | T | template "must not" line; also A: `ScheduleWakeup`, `CronCreate` in `permissions.deny` (settings.json:68, 73) | a polling loop in Bash is not seen; text only; needs the user's decision (C12) |
| §10.4 | The shell refuses a bare `sleep N` | A | the app's shell refusal (HK L106, observed); template "must not" line | not a project hook |
| §10.5 | A wake re-reads the window | R | n/a | |
| §10.6 | An app restart kills helpers and processes; long services outside a session | U | none | needs the user's decision (C12) |
| §10.7 | After a restart or outage: restart services, tell each session, check last messages | U | none | needs the user's decision (C12) |
| §10.8 | Tell a cache lapse from a prefix break | R | n/a (a diagnosis rule) | |
| §10.9 | End every process you started; report memory and processor use | U | none | needs the user's decision (C12) |
| §10.10 | A parent reads a silent child's transcript tail; three times Q3 minutes means stuck | U | none | needs the user's decision (C12) |
| §10.11 | The PC must not sleep during a wave; keep-awake before each wave | U | none | needs the user's decision (C12) |
| §10.12 | Edit text with backslashes with Edit/Write, not a heredoc | T | template "must not" line | WC:286-296 refuses a heredoc past the line only; text only; needs the user's decision (C12) |
| §10.13 | Hooks bind from the next message; add one message early; new session after wiring | U | none; session 08 starts as a new session | needs the user's decision (C12) |
| §10.14 | Never start, install or reconfigure infrastructure the user owns; remove only what you created | U | none | needs the user's decision (C12) |
| §11.1 | What an effort level costs: not recorded | R | n/a | |
| §11.2 | "Overthinking": not recorded | R | n/a | |
| §11.3 | Raise effort on the current tier before moving up a tier | U | none | needs the user's decision (C12) |
| §11.4 | Opus high and xhigh ran once; applied Opus high (A9) | R | n/a | |
| §11.5 | Effort is unenforced (A9) | U | `efforts` stay in the routes file as data only | no hook sees a helper's effort (TH header; inventory L231); needs the user's decision (C12) |
| §11.6 | Measuring effort needs the user's word | R | n/a | |
| §12.1 | No install, download or experiment without the user's word; no project name or path in a web query | U | D1 is in `CLAUDE.md` ("no experimentation"); `deniedMcpServers` blocks listed servers (settings.json:10-52) | installs and outside requests through Bash are not seen; needs the user's decision (C12) |
| §12.2 | Quality first; report tokens not money; limits from measurements | U | none | needs the user's decision (C12) |
| §12.3 | Use a proven algorithm whole; literature in full; figures with their denominator | U | none | needs the user's decision (C12) |
| §12.4 | A skill or file every session loads is added only at the quality of its source (K21) | U | none; `CLAUDE.md` is kept short for this reason | needs the user's decision (C12) |
| §12.5 | No round of work the user has not asked for | H | hook CR: refuses a repeat review (CR:195) and a non-breaking repair round (CR:198-199) | only reviews and repairs of helpers; nothing else is seen |
| §12.6 | User decisions gate the design work that depends on them | U | none | needs the user's decision (C12) |
| §12.7 | Only the orchestrator talks to the user; others end with `BLOCKED:` | C | `CLAUDE.md` C19 block; template block | as §1.D9; text only; needs the user's decision (C12) |
| §12.8 | Questions to the user gathered by the orchestrator on one form | U | none (record-guard's `approve:`/`cap:`/`fact:` clause not installed, C7) | needs the user's decision (C12) |
| §13.1 | Skills assigned per role; a file every session loads only at its source's quality | C | `CLAUDE.md` role-to-skill table; template field "skills to load" | text only; needs the user's decision (C12) |
| §13.2 | No builder or reviewer starts without the approved skills named in its brief | T | template field "skills to load" | a brief that omits it is not seen; text only; needs the user's decision (C12) |
| §13.3 | The six Rust skills set `disable-model-invocation: true`: they load only by a Read of their SKILL.md path | C | `CLAUDE.md` table gives the full paths; the frontmatter is the file's property | text only; needs the user's decision (C12) |
| §13.4 | With `skillListingMaxDescChars: 1` every brief names its skills and says it loads no others | A | settings.json:53; template "load no other skill" (required in every brief) | |
| §13.5 | Role map: skill by planner, executor, reviewer, auditor, script/build | C | `CLAUDE.md` table (sections as DOC §13) | not checked per session; text only; needs the user's decision (C12) |
| §13.6 | A session that writes no Rust loads no Rust skill | C | `CLAUDE.md` line; template "load no other skill" | text only; needs the user's decision (C12) |
| §13.7 | Design skills by case in the brief; parked with UI work | U | no `design` route (TH:69-72 refuses `design:`) | the skills themselves are not installed here; needs the user's decision (C12) |
| §13.8 | EMS wiring of skills omitted | R | n/a | |
| §14.1 | Limits guessed (r57-0173, r57-0170) | U | none; see §5.4 | needs the user's decision (C12) |
| §14.2 | A cost left out of a plan (t7-0602) | T | template limit line (basis record); see §5.2 | text only; needs the user's decision (C12) |
| §14.3 | Helper limits summed past the cap (r57-0614) | U | none (fanout-gate not installed, C6); see §5.5 | needs the user's decision (C12) |
| §14.4 | Coordinator ran to 404 K (r57-0604, t7-0608) | H | hook WC: WC:420-428 | as §7.4 |
| §14.5 | Review started in the same message as the meter reading (r57-0615) | U | none (fanout-gate not installed, C6) | needs the user's decision (C12) |
| §14.6 | 16 reviewers beside other units (t7-0603, t8-0109) | H | hook CG: CG:164-166; CR:186-187 for one review at a time | as §4.3 |
| §14.7 | 300 s shell timeouts, 296 cache lapses (t9-0102) | T | template "must not" line | as §10.2; text only; needs the user's decision (C12) |
| §14.8 | Briefs filled helpers to 200-270 K (r57-0184) | T | template is pointer-only | text only; needs the user's decision (C12) |
| §14.9 | Reading and writing-up on the dearest model (r57-0603) | H | hook TH: kind and model checks (TH:65-87) | the wrong kind passes |
| §14.10 | False "done" claims (t7-0100, t7-0102) | U | none; see §7.11 | needs the user's decision (C12) |
| §14.11 | Unsupported figures and attributions (HI L1049) | U | none; see §6.17 | needs the user's decision (C12) |
| §14.12 | App restart kills helpers (r57-0118) | T | template: done line last; see §7.8 and §10.6 | text only; needs the user's decision (C12) |
| §14.13 | Hook misfires: retry once in the next message; loosen by refusal counts only on the user's word | U | hooks log refusals to `.claude\logs\*.jsonl` | needs the user's decision (C12) |
| §14.14 | Fail-open hooks, guard blind spots: smoke test checks each hook refuses live | U | session 08 is a test, not an enforcer | needs the user's decision (C12) |
| §14.15 | Hook added in the same message as the action (t8-0115) | U | none; see §10.13 | needs the user's decision (C12) |
| §14.16 | Skill and prefix overload (HI L1089) | A | settings.json:53; `lean-read.md`; D5 | |
| §14.17 | Wrong model tier (HI L1099) | H | hook TH: TH:84-87 | a wrong kind passes |
| §14.18 | Flaky tests (r57-0159) | U | none; see §8.16 | needs the user's decision (C12) |
| §14.19 | Windows and Git Bash quirks (HI L1109) | T | template "must not" line; see §10.12 | text only; needs the user's decision (C12) |
| §14.20 | Worktree helper without hooks/settings (hc1-0102) | U | none; see §4.9 | needs the user's decision (C12) |
| §14.21 | Nested helpers poll (r57-0418) | U | none; see §4.5 | needs the user's decision (C12) |
| §14.22 | Reviews and repairs eat the cap (r57-0063) | H | hook CR: CR:185-199 | as §8.5 |
| §14.23 | Clean clone hides missing defaults: `autoCompactWindow` (C9) | A | on the original PC the user's own settings carried `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` (INSTALL-RECORD "Settings"); for a clone the staged project settings (`docs\plan\staged\handoff\settings.proposed.json`) carry it, so a clone has it once placed; WC reads it (WC:22-24 comment, lines()) | a clean clone is not tested; whether the orchestrator's model id matches is open claim O1 of the audit (for session 08) |
| §14.24 | Rust: clippy loops, disk, cargo lock, unapproved downloads | U | none; Phase 4 | needs the user's decision (C12) |
| §14.25 | A cut-off session does not report (API outage, SP L2077) | U | none | needs the user's decision (C12) |
| §15.1 | What the document does not cover (EMS product content, HE build specifics) | R | n/a | |
| §16.A1 | `orchestrate-deep` on Opus; Fable only as `large-context` | H | routes: `orchestrate-deep` opus, `large-context` fable (TH:84-87) | |
| §16.A2 | No `design` route until UI work starts | H | no route, TH:69-72 refuses `design:` | |
| §16.A3 | `build-invariant` on Sonnet; Opus reviewer judges invariant-sensitive work | H | route `build-invariant` sonnet (TH:84-87) for the model; the Opus review is U | whether a review ran is not seen for child sessions; needs the user's decision (C12) for the review half |
| §16.A4 | Helpers of Opus sessions on Sonnet whatever the kind | U | none | as §3.3; needs the user's decision (C12) |
| §16.A5 | `locate`/`extract`: Sonnet under an Opus session, Haiku allowed under a Sonnet session | H | routes `locate`, `extract` allow `haiku`, `sonnet` | the session's own model is not seen |
| §16.A6 | `run`: Haiku for script and build runs, Sonnet for judged runs | H | route `run` allows `haiku`, `sonnet` | which one is used is not seen |
| §16.A7 | `analyse` = Opus only | H | route `analyse` opus (TH:84-87) | |
| §16.A8 | Orchestrator and every lead/judge session on Opus | H | routes `orchestrate`, `analyse`, `refute` opus | the orchestrator's own start is not a start (it is the user's session) |
| §16.A9 | Effort levels per model; unenforced | U | efforts in the routes file as data | as §11.5; needs the user's decision (C12) |
| §16.A10 | Route data file written by this project | R | n/a: as §3.6 | |
| §16.A11 | Sessions 04, 06 on Sonnet high (settled) | H | as §1.A11 | |
| §16.B1 | EMS: Fable orchestrates; HE applied: `orchestrate` Opus | H | route `orchestrate` opus | |
| §16.B2 | EMS review panels superseded: one blind review per deliverable | H | hook CR as §8.5 | |
| §16.B3 | EMS `timeout: 600000` superseded | T | template "must not" line | as §10.2; text only; needs the user's decision (C12) |
| §16.B4 | EMS crossing token warnings superseded: cap first | U | none | as §5.5; needs the user's decision (C12) |
| §16.B5 | EMS "return the structured object only" superseded: return under 2 K | T | template closing format | text only; needs the user's decision (C12) |
| §16.B6 | EMS "omit `model`" superseded: always pass `model` | H | hook TH: TH:75-78 | |
| §16.B7 | EMS Opus lane lead under Fable superseded: no middle helper | U | none | as §4.5; needs the user's decision (C12) |
| §16.B8 | EMS lane lead implements, superseded | U | none | as §2.3; needs the user's decision (C12) |
| §16.B9 | EMS Workflow fan-out superseded | U | none | as §4.10; needs the user's decision (C12) |
| §16.B10 | EMS "never tell an agent its tier" superseded | H | hook TH: TH:65-72 | |
| §16.B11 | EMS draft-PR journal superseded: state file and briefs | R | n/a (the state-file rules are §7.4-7.5) | |
| §16.B12 | EMS ten-lane ceiling superseded: at most 20; heavy commands through at most 4 slots | H | hook CG: CG:164-166 | the 4-slot queue is §4.4 (U) |
| §16.B13 | EMS machine specifics not applicable | R | n/a | |
| §16.C1 | git in place (settled) | U | as §1.C1 | needs the user's decision (C12) |
| §16.C2 | No commit (settled) | U | as §1.C2 | needs the user's decision (C12) |
| §16.C3 | Settings placement procedure (settled) | A | as §1.C3 | as §1.C3 |
| §16.C4 | Which version of three modified hook files | R | decided at install (INSTALL-RECORD) | |
| §16.C5 | Path edits to PROVEN hooks: path constants, names and data only | R | recorded before/after in INSTALL-RECORD | |
| §16.C6 | fanout-gate not installed | U | none | limit line, cap and meter are written rules only; needs the user's decision (C12) |
| §16.C7 | record-guard not installed | U | none | source-copy protection and the `approve:` clause are written rules only; needs the user's decision (C12) |
| §16.C8 | library-start not installed; `CLAUDE.md` points every session at the document | C | `CLAUDE.md` line "read in full" | a session may ignore it; text only; needs the user's decision (C12) |
| §16.C9 | Opus compaction window | A | original PC: the user's settings carry `autoCompactWindow` 400000; clone: the staged project settings (`docs\plan\staged\handoff\settings.proposed.json`) carry it, so a clone has it once placed | as §14.23 |
| §16.C10 | Orchestrator hand-over file (settled) | H | as §1.C10 | |
| §16.C11 | Job cap 77 M (settled) | U | as §1.C11 | needs the user's decision (C12) |
| §16.C12 | Rules no PROVEN hook enforces are listed here | C | this matrix | any new hook needs the user's word; text only; needs the user's decision (C12) |
| §16.C13 | `CLAUDE_CODE_FORK_SUBAGENT` left behind | R | n/a | |
| §16.C14 | Only `lean-read` installed; paste the lean type's body where one is missing | U | none | as §3.11; needs the user's decision (C12) |
| §16.C15 | Each brief names the SKILL.md paths its role loads | T | template field "skills to load" | text only; needs the user's decision (C12) |
| §16.C16 | Licence stance on the five derived skills | R | open: the user's word | |
| §16.C17 | Settings left to the user by context pruning | R | n/a | |
| §16.C18 | Hand-over feed fallback identity: none; the feed refuses loudly | U | none (feed built by session 09) | row to be completed from `HANDOVER-FEED.md`; needs the user's decision (C12) |
| §16.C19 | Sessions never address the user (settled) | C | as §1.D9 | as §1.D9; text only; needs the user's decision (C12) |
| §16.C20 | How tokens are measured against the cap | U | none | as §5.8; needs the user's decision (C12) |
| §16.D-1 | Closing message puts outcome, path and blockers in its first 400 characters | T | template field "closing message" | text only; needs the user's decision (C12) |
| §5.1 (token limit line) | every helper brief carries `token limit N M (expected about E M, basis <record id>)`, N above E | H | `fanout-gate.mjs` (PreToolUse `Agent\|Task`): refuses a line with no expected figure, no record id, an id not in `.harness\journal`, or no measured/observed id | a start with no limit line passes unless a `Cap` is in the state file; whether the record fits similar work; sessions started with `start_session` (not matched) |
| §5.2 (cap, meter) | cap with spent + unused limits + new limit; meter read in an earlier message, ≤ 26 min | H | `fanout-gate.mjs` cap and meter rules | counts only the sessions named `Session <8 hex>` in the state file and their helpers; the S1 counter still serves the job cap (C20) |
| §9.1 (parallel writers) | one helper per unit, right kind and model, needs landed, writes inside the unit's copy | H (dormant until the build state file and rows folder exist) | `unit-gate.mjs` U1-U3, U6 | writes through the shell; the Rust workspace folder in the main checkout until `code` lists it |
| §9.1 (landing) | the landing branch moves only through `kit-unit land`, which undoes a failing landing | H + program | `unit-gate.mjs` U4; `kit-unit.exe` with `tools\landing-check.mjs` | a script that hides its git call; `kit-unit` is a PROVEN program but the landing check is new code never run on cargo |
| §4.4 (queue ≤ 4 slots) | heavy commands through a queue | U → partly P | `kit-queue.exe` and `kit.json` `queue_slots` 4 for the landing check; builders' own cargo runs stay a written rule | nothing wires a builder's commands through the queue |
| §4.1 (keep slots full) | start together all work that can run together | H (dormant) | `floor-gate.mjs` Stop | a wrong row keeps a session working |
| §3 (lean helpers) | use the lean type of the kind | C → A | `lean-build.md`, `lean-run.md` installed (C14 interim rule applies to the other six) | nothing forces their use |

Rows above added 2026-12-05 from `docs\plan\staged\build-kit\merge-note.md` §10 after the build kit was placed (INSTALL-RECORD "Batch B, the build kit"); the Summary counts and the older §5.1, §5.2, §9.1, §4.4, §4.1 and §3.11 rows were not recomputed. Rows that rest on a review (the DOC §8 review rules and the §16 A3 and B2 rows) are superseded by DOC §1 decision 10 (no review sessions) and §16 A3/R-1 (settled); the matrix rows for them were not edited.

## Routes before and after

Live file (interim, session 03, SHA-256 `F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A`) against the staged final (`archive\docs\plan\staged\enforce\.claude\hooks\tier-routes.json`, SHA-256 `25B220C0DC06CDF8E37780D655EE923D41BC3E1BCB43756F7B90FE1838E005F5`, repaired after the review `archive\docs\harness\reviews\enforce-review.md`, B3). Both parse (node). Compared kind by kind, a script confirmed these are the only differences:

| Change | Before | After | Why |
|---|---|---|---|
| `version`, `date`, `source` | `my-driver-1`, interim text | `my-driver-2`, source names DOC §3 and §16 and the kept departures | finalised by session 06 |
| kind `orchestrate-deep` | absent | `opus`, efforts `high` | DOC §3 table row; A1 interim: Opus, not Fable. Without it a `orchestrate-deep:` start is refused (TH:69-72) |
| `analyse` efforts | `high`, `xhigh` | `high` | DOC §3 and §11 (Opus high, A9); data only |
| `refute` efforts | `high`, `xhigh` | `high` | same |
| `build-invariant` `for` text | invariant-sensitive implementation | adds "(A3: an Opus reviewer judges the result)" | text only |
| `test` | models `haiku`, `sonnet`; efforts `low`, `medium`, `high` | models `haiku`; efforts `low` | DOC §3 table row `test` (Haiku, low); the tester is kind `run (judged)` on Sonnet (DOC §2, §3). **Order:** place only after brief 08 and timeline row 08 start session 08 as kind `run`; otherwise `test:` on Sonnet is refused |
| every other kind, model and effort | | unchanged | |

Kept on purpose, against DOC §3's "Model here": `run` and `build` allow Sonnet (A11, sessions 04 and 06); `locate` and `extract` allow Haiku and Sonnet (A5); no `design` kind (A2). 13 kinds after, 12 before; `never: ["mythos"]`; `large-context` is the only kind with `fable`. Scratch run of the unmodified `tier-hook.mjs` against the staged file (outside `.claude\`): `build` on sonnet allowed, on opus refused; `orchestrate-deep` on opus allowed, on fable refused; `large-context` on fable allowed; `analyse` on fable refused; `design:` refused; `test` on haiku allowed, on sonnet refused; `run` on sonnet and on haiku allowed; `run` on mythos refused. Placement and rollback: `archive\docs\plan\staged\enforce\PLACEMENT.md`.

## Note on DOC

(The three DOC faults first reported by this session were withdrawn after the review: none needs an amendment, `archive\docs\harness\reviews\enforce-review.md` §3.4.) The "Open" column of §3 is empty for `read`, `collect`, `build`, `test`, `run (judged)`; this matrix treats them as settled.

Matrix, template and staged files complete; the project-root `CLAUDE.md` awaits placement by the orchestrator (`archive\docs\plan\staged\enforce\PLACEMENT.md`).

Repaired 2026-12-05 after `archive\docs\harness\reviews\enforce-review.md` (B1-B4 fixed; non-breaking 1-4, 6-10 fixed, 5 and 11 stand).

DONE 2026-12-05 05:30
