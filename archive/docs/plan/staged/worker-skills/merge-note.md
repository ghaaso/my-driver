# Worker-skills mode of unit-gate: verdict PROVEN-OTHER (nothing staged)

Written by session `build: worker-skills`, 2026-12-05. Read first: `docs\orchestration\ORCHESTRATION.md` in full (357 lines). Hook read: `.claude\hooks\unit-gate.mjs` (780 lines, SHA-256 starts `ec49016b8b16a6aa`), `.claude\hooks\builds.json` (starts `834f85c891f5a7c7`). Nothing under `.claude\` or in harness-engineering was written. Nothing is staged, because the verdict is PROVEN-OTHER. Everything below is `verified-in-code` or `verified-by-command` unless marked.

## Verdict

**PROVEN-OTHER.** The mode fires and HE's live log shows it refusing and allowing real calls. It does not make a builder read its SKILL.md files. It makes the **start prompt** of a helper *name* skill folders. It sees no `Read` call. The gap the user named stays open.

## 1. What the worker-skills mode enforces

**What switches it on.** Three optional string keys on an entry of `builds.json`: `skills`, `overrides`, `skills_dir`.
- `unit-gate.mjs:210` — `for (const k of ['skills', 'overrides', 'skills_dir']) if (k in b && (typeof b[k] !== 'string' || !b[k].trim())) bad.push(k);` (a key that is present must be a non-empty string; absent is fine).
- `unit-gate.mjs:222` — `skills: str('skills') || null, overrides: str('overrides') || null, skillsDir: str('skills_dir') || null`.
- `unit-gate.mjs:462` — `if (FP && B.skills) { const s = skillsFault(desc, prompt, b); if (s) return s; }`. It runs when the session is held by that entry and `skills` is set. It runs before every other U1 check.
- My Driver's entry has none of the three: `builds.json:6-13` has `name, state, prefix, rows, word, project, handback, code` only. So the mode is off here. Merge-note §5 of build-kit (`docs\plan\staged\build-kit\merge-note.md:111`) says it "never starts" because its folders do not exist. That is slightly off: the mode is off because the three keys are absent. No folder test is made. It would turn on the moment the keys are added, whether or not the folders exist (`namesRel` at line 590 only compares text; it never tests that a path exists).
- The entry is held only while `.harness\BUILD-STATE.md` names the session and `.harness\build-plan\` exists (`unit-gate.mjs:192-197`, `heldBy`). `.harness\build-plan\` does not exist now (`ls` says so), so unit-gate is dormant here whatever the entry says.

**On which tool calls.** Only on `Agent` and `Task` starts, `PreToolUse`.
- `unit-gate.mjs:175` — `if (isAgent) why = ti.resume ? reviveGate(String(ti.resume)) || startGate() : startGate();`
- `unit-gate.mjs:176-178` — `SendMessage` goes to `reviveGate`; `Write|Edit|MultiEdit|NotebookEdit` to `writeGate`; `Bash|PowerShell` to `shellGate`. There is **no** branch for `Read`. A `Read` call is never looked at.

**With which data.** `skillsFault` (`unit-gate.mjs:552-603`):
- It takes the kind from the start description: `unit-gate.mjs:553` — `const k = ((/^\s*([a-z][a-z-]*)\s*:/i.exec(desc) || [])[1] || '').toLowerCase();`. No kind means pass.
- It reads the table named by `skills` at each start: `unit-gate.mjs:556`. An unreadable table refuses every start of that entry (`:557`).
- It takes `cases[kind].skills`, plus `by_unit` skills for the unit named in the description (`:566-577`). A kind with no case passes (`:561`).
- The text it checks is the start **prompt**, plus brief files, but only brief files under `research-tree/build/briefs/` (`:579-582`). This project keeps briefs under `docs\plan\briefs\`, so the brief-file route never applies here.
- The check is a text search (`:584-600`). The prompt must name the overrides file, and for each wanted skill either `<skills_dir>/<skill>` or `<skill>/` in a text that names `<skills_dir>`. Existence of the file is not checked.
- On failure it refuses with exit 2 (`:602`): `unit gate (skills): "<desc>" is a <kind> start of the <name> build; its prompt ... must name the overrides file first and the folder of every skill ... Missing: ...`.

What it does **not** see: whether the helper reads anything; whether the prompt says "do not read" the folder; whether the paths named are correct beyond the substring. A prompt that merely mentions `.claude/skills/rust-ownership/` passes.

Tests that cover it: `unit-gate.test.mjs:361-384` (overrides missing refused; one skill missing refused; a `refute` and a `run` start refused with Missing lists). I ran `node unit-gate.test.mjs` in place: 32 pass, 0 fail, 0 skipped.

## 2. Does U1 refuse an OMITTED skill? Yes — and an extra one

`promptFaults`, called only for **phase-B rows** (`unit-gate.mjs:513-516` — `if (phaseB(row)) { const p = promptFaults(row, unit, prompt); if (p) return ...`):
- `:637` — `const want = new Set((Array.isArray(row.skills) ? row.skills : []).map((s) => String(s).toUpperCase()));`
- `:647-648` — `const missing = [...want].filter((k) => !named.has(k)); const extra = [...named].filter((k) => !want.has(k));`
- `:649-650` — `if (missing.length || extra.length) { return \`its prompt must name its row's skill files ... and no other${missing.length ? \`; missing ...\` ...`

So U1 refuses a prompt that **omits** a row skill (`missing ...`) and one that names an **extra** skill (`not its own: ...`). The check is again a text match: a skill counts as named when its file name matches a regex anywhere in the prompt (`unit-gate.mjs:114-115`, `SKILL = { R: /rust-ownership/i, M: /rust-error-handling/i, ... }`, `:639`) or a line `Skills: R, M` (`:640-646`). It is a naming check, not a read check. It needs a row file in `.harness\build-plan\` with a `skills` array of the letters R M P C S W, and it is dormant until that folder exists.

HE's log shows U1 doing both (`C:\Users\User\Documents\projects\harness-engineering\.claude\logs\unit-gate.jsonl`, deny lines for U1 skill files, 4 in all):
- extra: `unit gate (U1): the builder of l1-fix-base-lint: its prompt must name its row's skill files R and no other; not its own: P, S`
- omitted: `unit gate (U1): the builder of fp-K1: its prompt must name its row's skill files R, N and no other; missing R, N`

## 3. Is it PROVEN?

| Source | What it says |
|---|---|
| `docs\scout\harness-inventory.md:696-700` (Worker skills) | "status: UNPROVEN (ruling; no record of an effect)" |
| `docs\scout\harness-inventory.md:1173` | "No builder or reviewer starts without the approved worker skills named in its brief ... status UNPROVEN (ruling)" |
| `docs\scout\harness-inventory.md:380-391` (unit-gate.mjs) | the skills check is only the words "plus a skills-table check per build entry"; status "PROVEN (live firing seen only in planted checks on the real hooks, lb7-0123; no record of a real fault caught)". The PROVEN covers U1-U4, U6; the evidence lines name none of the skills check. |
| `docs\harness\PARALLEL-AUDIT.md` unit-gate row | 772 log lines; 121 deny (U3 69, U1 39), 373 allow, 277 starts. The row does not mention the skills mode. |
| `docs\harness\PARALLEL-AUDIT.md` design-gate row | "Design skills loaded before a picture is shown ... INV UNPROVEN ... Leave out (UI parked, decision 8)". It is HE's only gate that checks a skill was *loaded*; not installed. |
| `read-gate.mjs:4-7` | "design-gate and hypothesis-gate, which check a read from the transcript, are UNPROVEN and tied to that repository" |

**HE's own live log** (read-only, `unit-gate.jsonl`, counted by command; 772 lines: allow 373, start 277, deny 121, error 1):
- The mode's refusals: `unit gate (skills)` appears in **3** deny lines, all 2026-12-02, sessions `b7811811` (16:55:45Z), `6b5fd472` (17:50:42Z), `98c249c2` (20:28:37Z). The log's own breakdown of 121 denies: U3 69, U1 39, U6 6, U4 3, skills 3, U2 1. Example: `unit gate (skills): "build-invariant: Model mb-READ" is a build-invariant start of the model build; ... Missing: research-tree/build/worker-skills/copies/property-based-testing/`.
- Allows through it: every start of the `model` entry (the one entry with `skills`) passed `skillsFault` first (`unit-gate.mjs:462`). The log has **38** `allow` lines for `mb-` units, 2026-12-02 07:51Z to 19:33Z. In session `b7811811` a `start` line follows the first denial 17 s later (16:56:02Z); the log does not say that it was the corrected retry, so I do not claim it.
- So by the brief's second test (logs show this mode refusing and allowing real calls) the *mechanism* is shown. By the first test (library or inventory rating) it is UNPROVEN. No HE record shows a builder that read its skills because of it. HE's `worker-skills.json` only says of helpers: "Read only. Never run a script from the copies"; that is text, and no hook there checks that they read.

## 4. Why nothing is staged

The brief says to stage only if it is PROVEN **and** it makes a builder read its SKILL.md files before it works. It does not:
1. It checks only the words of the start prompt. No hook that exists here looks at a builder's `Read` calls for skills. The only `Read`-checking hook is `read-gate.mjs`, which is for documents every session reads (`read-gate-docs.json`, one entry: ORCHESTRATION.md).
2. U1 already does the per-unit "name your skills, no more, no less" check from the row's `skills` array. The worker-skills mode would add a per-**kind** check on top and demands an overrides file named in the prompt. That file is HE's list of rules cancelling uploads, logins and downloads (`research-tree/build/worker-skills/OVERRIDES.md`). It has no counterpart here. An empty or invented one would be an experiment (user rule: no experimentation).
3. Switching it on is data only (add `skills`, `overrides`, `skills_dir` to `builds.json`, write a table `{ "cases": { "build": { "skills": [...] } } }`, name `.claude/skills` as `skills_dir`), so C5 would allow it. But it would add a second naming check with no read check, and the table would partly duplicate the role map in CLAUDE.md. I judged that not worth the extra refusals.

## 5. The smallest option for the user to decide (no code written)

The gap is "a builder is told to read SKILL.md paths and nothing checks it did". Options, smallest first:
- **A. Do nothing more.** U1 (dormant until `.harness\build-plan\` exists) makes the brief name the skills; the landing check, clippy `-D warnings` and tests catch bad code. Cost: none. The gap stays.
- **B. One new small hook, needs the user's word (C12).** A variant of `read-gate.mjs`: for a helper whose start description is `build: Rust <unit>`, refuse `Write`/`Edit` until its own transcript shows a successful `Read` of each SKILL.md its row lists. It reuses `read-gate.mjs`'s transcript technique, which is itself NEW CODE and UNPROVEN (`read-gate.mjs:3-8`, rated by HE as only design-gate-like). This is a logic change, so it is not a C5 data change. It cannot be rated PROVEN until it has run live. Estimate is not measured.
- **C. Make the read part of the deliverable.** The brief asks the builder to list, in its hand-back, the first heading of each SKILL.md it loaded; the orchestrator's landing step checks the list exists. This is a rule with no hook, so it would go in `docs\harness\ENFORCEMENT-MATRIX.md` as unenforced.

Recommendation: A until coding starts, then B only if the user wants it enforced; it needs the user's word.

## 6. Placement

None. No staged files, no `settings.json` change, no hash steps.
