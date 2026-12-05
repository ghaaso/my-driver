REPAIR

# Install audit (session 04, blind, Sonnet high)

Scope: every file under `.claude\` (outside `skills\`, `logs\`) and rows I-1..I-8, against classes 1-9 of brief 04 §4. Helper tables: `docs\harness\reviews\work\audit-hashes.md`, `work\audit-blocks.md` (collected by Haiku helpers; I used my own `git diff`, `sha256sum` and `node` runs for every judgement; the blocks helper's line-number columns are shifted by a few lines in places, so I did not rely on them).

## 1. Breaking findings (1)

**B1. Install record omits hashes the brief required (class 8, low severity, record-only repair).**
- Where: `docs\harness\INSTALL-RECORD.md` L90-92 (section "Rust skills") and the items table L16-22.
- Evidence: L92 says only "Hashes recorded before the first copy and compared after: identical"; the record carries no table of the 18 Rust-skill files with before/after SHA-256 (brief 03 §8 requires "the Rust skills hash table before/after"). In the items table the staged hashes of the four edited hooks/tests and `tier-routes.json` appear only truncated (`CD0D4164…C609`, `EC3407FD…405E`, `F2C4216C…E54A`, `25A07BF7…4F44`, `B20AD19B…3A8F`); the full values exist only in `PLACEMENT.md`. Brief 04 class 8: "the install record missing an item, a hash, or its done line".
- Mitigation (does not remove the finding): I confirmed the skills are intact by other means: `git status --short .claude/skills` is empty against the baseline commit a5e8acd, and `audit-hashes.md` lists the 18 current skill hashes. All staged hashes are complete in `PLACEMENT.md`.
- Repair for the installer: add to `INSTALL-RECORD.md` (it may stage the file; it is under `docs\`) a table of the 18 skill files with SHA-256 (the current values are in `docs\harness\reviews\work\audit-hashes.md` section "Skills"; the installer should use its own before-install list) and the full 64-character hashes for the five staged/placed files (from `PLACEMENT.md`).

No other class is breaking. Evidence for each class:

| Class | Result | Evidence |
|---|---|---|
| 1 file traces to I-1..I-8 | clean | `.claude\` holds only: `agents\lean-read.md`; `hooks\` count-gate, creep-gate, tier-hook, window-ceiling (+4 `.test.mjs`), `tier-routes.json`; `settings.json`; `logs\` (written by the hooks); `skills\` (18 files). No `settings.local.json`, no `protected-sources.json`, no `.harness\`, no WIDTHS file anywhere in My Driver (`find` returned none). |
| 2 UNPROVEN/KNOWN-BAD/extra | clean | No fanout-gate, library-start, selftest, hook-under-test, record-guard, kit file, builds.json, design-skills.json, or other agent in `.claude\`. |
| 3 destination = source + recorded edits | clean | See below. |
| 4 settings | clean | See below. |
| 5 tier-routes.json | clean | Parsed; version `my-driver-1`; 12 kinds with exactly the models/efforts of brief 03 §5 (build-invariant: sonnet/high; locate, extract, run, test: haiku+sonnet; large-context: fable only); no `design`, no `orchestrate-deep`; `never: ["mythos"]`. |
| 6 record-guard | clean | Left behind. Source `record-guard.mjs` L25-27 (clause 3: every AskUserQuestion must start `approve:`/`cap:`/`fact:`) and L1071 `if (tool === 'AskUserQuestion') checkQuestions();` are file-independent and would be active here, so condition I-8(b) fails; the record's reason (L67) cites exactly these lines. |
| 7 skills, source repo, WIDTHS | clean | `git status --short .claude/skills` empty and `git diff HEAD --stat` empty for skills. Source repo `harness-engineering`: dirty-file list matches inventory line 72 for `.claude\hooks\` (fanout-gate, hypothesis-gate, migration-gate, tier-routes.json, window-ceiling (+tests); untracked design-gate, floor-gate, unit-gate, builds.json, design-skills.json); the four copied sources have the same SHA-256 today as the record's source hashes (`6F9DA587…`, `089E75EB…`, `627B9892…`, `2885905F…`); `.claude\`, `tools\`, `harness-kit\` there have no file newer than 2026-12-05 00:00. No WIDTHS file in My Driver. |
| 8 record | one finding | B1 above. Done line present (L108); all items, source hashes, edits, the I-8 reason, the refusal, tests, C9 present. |
| 9 placement and firing | clean | See below. |

### Class 3 detail
- Unedited copies equal their source by SHA-256: `tier-hook.mjs` 289111EA…, `tier-hook.test.mjs` 800D6318…, `creep-gate.mjs` 02F0BCD0…, `creep-gate.test.mjs` 7FDF5400…, `agents\lean-read.md` 421EFB09…
- `window-ceiling.mjs` (placed CD0D4164… = staged): `git diff --no-index` hunks are exactly L98 `resolve(root, 'research-tree', 'build')` -> `resolve(root, '.harness')`; deletion of `const OWN_ID = 'r58-0074';`, its comment and the `'9337d7a9-…'` entry (leaving `SESSION_LINES = Object.freeze({})`, which `ownLine()` handles by `hasOwnProperty`, so it returns null: no logic change); the three `handoverPath` regexes at L274-276 -> `^\.harness\/[a-z0-9-]*state\.md$`, `^\.harness\/briefs\/[^/]+\.md$` (the K7 path `.harness/briefs/`, not `docs/plan/briefs/`), `^\.harness\/units\/.+`. `WINDOW_CEILING_STRICT` not set. Nothing else.
- `count-gate.mjs` (placed 25A07BF7… = staged): one hunk, L47 WIDTHS path -> `.harness/WIDTHS.md`.
- `count-gate.test.mjs` (B20AD19B… = staged): four lines (L33, L34, L186, L188), WIDTHS fixture paths only, as recorded.
- `window-ceiling.test.mjs` (EC3407FD… = staged): 14 fixture path lines (L119-123, 126, 128, 159, 160, 166, 167, 192, 329, 470), as recorded; 9 assertion lines removed (L396, 399, 400, 406, 413, 415, 419, 423, 429). I read the source block (L383-440): L396, L399, L400, L413, L415, L419 name the deleted id (`DES`/`OID`) and/or the 750 K line; L429 names "750 K"; L406 and L423 use the `desPre(...)` call that sends the deleted id `DES` as session id and say "the designer's id" in their text. All 9 are within the ruling as I read it (see non-breaking N3 for the soft edge). L410 and L437 (which do not name the id or 750 K) were correctly kept; the other 2 of the brief's "11" are those two, restored. No other test line changed.
- `tier-routes.json`: new data file, class-5 check above.

### Class 4 detail
- `.claude\settings.json` minus `hooks` deep-equals the baseline-commit `.claude\settings.json` (a5e8acd; SHA-256 `4E881800…DE7E`, equal to the rollback copy and to the record's "file I started from"): `enabledPlugins`, `disableClaudeAiConnectors`, `deniedMcpServers`, `skillListingMaxDescChars: 1`, `permissions.deny` unchanged. Added only `hooks.PreToolUse` with four entries: window-ceiling `*`, tier-hook `*`, count-gate `Agent|Task|SendMessage`, creep-gate `Agent|Task`; each `{"type":"command","command":"node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/<x>.mjs\""}`; all four files exist (`node` check); no `bash`. No `env`, no `skillOverrides`, no `fixflow` text, no `permissions.allow`, no `modelSettings` (C9: already in the user's file, per the merge note). JSON parses (settings, staged, rollback, tier-routes).

### Class 9 detail
- `.claude\settings.json` SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF` = `docs\plan\staged\settings.proposed.json` (sha256sum).
- Placed `tier-routes.json`, `window-ceiling.mjs`, `window-ceiling.test.mjs`, `count-gate.mjs`, `count-gate.test.mjs` equal their staged copies under `docs\plan\staged\harness\.claude\hooks\` (all five hashes identical to the manifest).
- Hooks fire in this fresh session (id `72e54803-c400-47f9-a539-8189866d4b04`): `.claude\logs\window-ceiling.jsonl` holds 13 lines for `72e54803`, `tier-hook.jsonl` holds lines for it (e.g. `"what":"helper","kind":"extract","model":"haiku","decision":"allow"` for my two helper starts), and the creep-gate hook's context note appeared on my `Agent` calls. `count-gate.jsonl` and `creep-gate.jsonl` exist in `logs\`.
- Route-around of the settings guard: the record (L3, L7) states none and describes only `Copy-Item` into `.claude\hooks\` and `.claude\agents\`; the placed settings equal the staged file byte for byte. I found no evidence of any other `.claude\` write.

### Tests (run once, scratch copy outside the project, `hook-under-test.mjs` added there only)
Command: `node <x>.test.mjs` in a copy of `.claude\hooks\` (placed files) plus the source `hook-under-test.mjs`. creep-gate: all passed (36 ok, 1 kit skip). window-ceiling: 122 passed, 0 failed. count-gate: 30 tests, 23 pass, 0 fail, 7 skipped. tier-hook: 19 passed, 1 failed, 11 skipped; the one failure is `build-invariant on opus passes` (exit 2: tier hook: "build-invariant" runs on sonnet, not on opus), the expected and recorded one, caused by the routes file and not by a hook defect. No other failure.

## 2. Non-breaking findings

- N1. The four test files cannot start inside My Driver (each imports `./hook-under-test.mjs`, which must not be copied: class 2); the pass counts above and in the record come only from a scratch tree. Recorded by the installer; `selftest`/tests need a decision if they are to be run in place.
- N2. `tier-hook.test.mjs`'s `build-invariant on opus passes` fails against `tier-routes.json` (expected, timeline A3); the test file is deliberately unedited.
- N3. The removal of L406 and L423 of the window-ceiling test is the soft edge of the ruling: both assertions still pass without the deleted entry and name the id only through the `DES`/"designer's id" wording, not the literal id or 750 K. The installer, the planner and I read this as within "names the deleted id"; if the user reads it strictly, those two would have to be restored (they would pass).
- N4. Comments still name the deleted entry: `window-ceiling.mjs` L73 (the id `9337d7a9-…`), L102 and L211 (`OWN_ID`); the test file keeps the literal `DES`/`NOTDES`/`OID` constants (record L56). Comment text only.
- N5. Refusal/message text naming REPO files stays: `tier-hook.mjs` (`bash tools/ensure-tier-hook.sh`), `creep-gate.mjs` ("CLAUDE.md rule 8", `library/journal` escape), `count-gate.mjs` L147 (`research-tree/build/WIDTHS.md`). All recorded.
- N6. `INSTALL-RECORD.md` "Settings" and "`.claude\` now" sections describe the pre-placement state (settings "untouched", "Placement adds…"); they are stale after placement but dated and consistent with `PLACEMENT.md`.
- N7. The source repo's working tree is shared and busy (204 status entries, 150+ untracked docs); I could not attribute individual doc changes there, but no file under its `.claude\`, `tools\` or `harness-kit\` is newer than 2026-12-05 00:00, and the four copied sources keep their recorded hashes.
- N8. `audit-blocks.md` (helper table) has some shifted line numbers in the window-ceiling rows; it is a working file, not part of the install.
- N9. The staged copies under `docs\plan\staged\harness\.claude\` remain as duplicates of the placed files; harmless.
- N10. `docs\plan\staged\harness\settings.rollback.json` equals the baseline settings (SHA-256 `4E881800…DE7E`), so the back-out path is valid.

## 3. Claims I could not settle

- O1. Whether the window-ceiling hook's `claude-opus-5-5` window lookup (user's `autoCompactWindow` 400000) matches what the orchestrator session actually runs on: `PLACEMENT.md` itself says the orchestrator's model id and growth `g` need `--show` on its transcript. Settles it: `node ".claude\hooks\window-ceiling.mjs" --show "<orchestrator transcript.jsonl>"` (session 08's live smoke test).
- O2. The `count-gate` and `creep-gate` refusal paths and `tier-hook` refusals with a wrong kind/model were not exercised live by me (only allow paths in this session; tests cover them in scratch). Session 08's smoke test settles it.
- O3. Whether the `mcp__ccd_session__start_session` form with `cwd` outside My Driver is refused as the manifest states (tier-hook L49-58): read from code only.
- O4. The folder `C:\Users\User\Documents\projects\onrecord-blind-sealed` has a directory timestamp of 2026-12-05 00:07 (+0500 local); it is not part of the harness-engineering repo and I cannot say who wrote it. I found nothing linking it to the install.

DONE 2026-12-05 05:12

## Re-check after repair (2026-12-05 05:15)

Scope: the installer's repair of `INSTALL-RECORD.md` only; not a fresh audit. Method: all 64-hex strings in the record (34) compared with `sha256sum` of every file on disk under `.claude\` (outside `logs\`), `docs\plan\staged\harness\` and `settings.proposed.json`; `find -newermt` for `.claude\` changes since the audit.

- **B1: resolved.** The "Rust skills" section now has a 18-row before/after table; all 18 current skill hashes on disk appear in it and match (none missing, none different). The items table and edit headings now give full 64-character hashes for the five staged files; each equals the placed file and its staged copy. The four hashes not found on disk are the source-repo hashes (`6F9DA587…`, `089E75EB…`, `627B9892…`, `2885905F…`), which I confirmed against the source repo earlier and which are not My Driver files.
- **N6: resolved and accurate.** "Settings" gives the pre-install hash `4E881800…DE7E` (equals `settings.rollback.json` and the baseline commit) and the live/staged `79DC73B5…FFDF`; `.claude\settings.json` on disk hashes to `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF`. The "`.claude\` now" and status sections match the placed state.
- **Nothing under `.claude\` changed since the audit:** no file outside `logs\` is newer than the audit time; `settings.json` hash unchanged; `git status` shows the same untracked/modified set.
- **Standing findings, reasons judged:** N1 sound (the file is forbidden by class 2; needs a user decision only if tests must run in place). N2 sound (planner-confirmed routing departure A3). N3 sound (both pass either way; a strict reading would only restore two passing assertions). N4 sound (comments in the placed hook; an edit would need re-placement for no behaviour gain). N5 sound (brief says keep). N7 sound (observation, hashes unchanged). N8 sound (working file). N9 sound (placement evidence). N10 is a confirmation. **None would mislead session 06; no must-fix.** For session 06's benefit: refusal texts that name REPO files or `bash tools/ensure-tier-hook.sh`, "CLAUDE.md rule 8" and `research-tree/build/WIDTHS.md` (N5) point to files that do not exist in My Driver, and tests do not run in place (N1); do not count either as enforcement.
- **New, non-breaking (N11):** in the repaired record the skill paths show doubled backslashes and the six skill names lost their first letter to an escape (`ust-ownership`, …, in the sentence above the table). Cosmetic; the table itself is correct.
- Open claims O1-O4 unchanged (O1, O2 for session 08).

**Overall verdict after repair: PASS.** Breaking: 0 remaining (B1 resolved). Non-breaking: 11 (N1-N5, N7-N9 standing, N10 confirmation, N11 new cosmetic; N6 resolved).

DONE 2026-12-05 05:15
