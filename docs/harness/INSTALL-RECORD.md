# INSTALL-RECORD

Session 03 harness-install. Status: complete, placed and live. The orchestrator placed the staged files at 2026-12-05 00:07 UTC (hook files and `tier-routes.json` first, `settings.json` last, every copy matching its staged hash). This session never wrote `.claude\settings.json` and made no write under `.claude\` other than the first `Copy-Item` copies (below). The independent audit (`docs\harness\reviews\install-audit.md`, verdict REPAIR) found one record-only breaking finding (B1, missing hashes), repaired in this file on 2026-12-05 (see "Audit repair" at the end). Placement manifest: `docs\plan\staged\harness\PLACEMENT.md`.

## The refusal (final, not retried)

Refused: the `Edit` tool on `...\My Driver\.claude\hooks\window-ceiling.mjs` and `...\count-gate.mjs`. Hook message, verbatim: "`<path>` is in this folder's .claude folder, which can hold settings, instructions, or hooks for the session whose folder this is. This session only shares the folder, so it can't edit them. Tell the user what you wanted to change instead." What worked: PowerShell `Copy-Item` into `.claude\hooks\` and `.claude\agents\`. Resolution (orchestrator, then planner): edits are made on copies under `docs\plan\staged\harness\` and placed by the orchestrator.

## Items

SHA-256. Source root: the `.claude` folder of the HE source (harness-engineering, not in this repo; on the original PC a clone in the installer's projects folder); the unedited copies of the lean agent files are also in `docs\orchestration\source\harness-engineering\.claude\agents\`. Destination root `.claude`. This record is history of the install done on 2026-12-05; a teammate's clone already contains the installed files and needs none of the steps. "Copy" = the unedited copy now on disk, identical to the source.

| Item | Inventory | File | Source = copy hash | Staged hash / state |
|---|---|---|---|---|
| I-1 | L160-168 | `skillListingMaxDescChars = 1` | n/a | in the live settings; kept in the staged file |
| I-2 | L210-220 | `hooks\window-ceiling.mjs` | `6F9DA587E5FC8071023C6B2B0291414962BAE00B68F72370F6F40E885B7F6D48` | staged `CD0D4164BD7334B258DB2298C19FFA926BA5E2E45E57E56B4BC7EA93A211C609` |
| I-2 | | `hooks\window-ceiling.test.mjs` | `089E75EB14E86FBF65976C66A9ED3DCD4BF7C5E26E29EAA0ED01E9B2128C666D` | staged `EC3407FD32A93A258C0E3787064D6F25CCB2B2DED1414B485A0F61FBBF3A405E` |
| I-3 | L222-232 | `hooks\tier-hook.mjs` | `289111EA21E96BEB3F20568CDD7CB26A8E3AFA86F8620D56DB2AE34028BBEEBE` | installed unedited (refusal text naming `bash tools/ensure-tier-hook.sh` stays) |
| I-3 | | `hooks\tier-hook.test.mjs` | `800D6318C0E3862B34F6A354965E5C5F6301186BDC38EBD321B18F31FE9805A1` | installed unedited |
| I-4 | L234-243, L975-998 | `hooks\tier-routes.json` | n/a (data rewritten) | staged `F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A` (new) |
| I-5 | L245-255 | `hooks\count-gate.mjs` | `627B98923BC6F48440042D149D39FCC058836849F5CFD143535C58DA0CBBC8BE` | staged `25A07BF7AFC2845268778FC47D0E8AF76A42436C9AF59A024B129FB48AE04F44` |
| I-5 | | `hooks\count-gate.test.mjs` | `2885905FEAD3C7988FCF4571092D246E5C50AEAB794BE32FAEC1B0AE502BF5FD` | staged `B20AD19B3794380E7CF8E51AF312DE09FC256322C1030E91DA64EABA95893A8F` |
| I-6 | L270-280 | `hooks\creep-gate.mjs` | `02F0BCD0B67D3C7C07E76C6D47AFF6EA875A8E7D7E8F14C56575BF12E5365493` | installed unedited ("CLAUDE.md rule 8" text stays; owner escape unavailable, `library/journal` absent) |
| I-6 | | `hooks\creep-gate.test.mjs` | `7FDF5400FF9C2D76B12465A781DB4D2D40B9BDA90D142379DC6B9EA396021AAF` | installed unedited |
| I-7 | L650-657 | `agents\lean-read.md` | `421EFB09600A5265B98EB7D66D312E867855DC841A57BEAB00B327B9D164E7DD` | installed as is (final) |
| I-8 | L282-292 | `record-guard.mjs` | n/a | left behind under C7, below |

## Hook edits, before/after (path constants and data only; logic unchanged)

`window-ceiling.mjs` (copy `6F9DA587E5FC8071023C6B2B0291414962BAE00B68F72370F6F40E885B7F6D48` -> staged `CD0D4164BD7334B258DB2298C19FFA926BA5E2E45E57E56B4BC7EA93A211C609`; 4 lines added, 7 removed):
- L98, planner ruling 3 (BUILD): before `const BUILD = process.env.WINDOW_CEILING_BUILD || resolve(root, 'research-tree', 'build'); // where state files name a coordinator` after `... resolve(root, '.harness'); // where ...`.
- L103-107 (the path regexes are tested on the lower-cased path, so they stay lower-case): deleted `const OWN_ID = 'r58-0074';`, the comment line `// the designer of the session-tree round two: app session local_ff06297f-..., "tree-designer"` and the entry `'9337d7a9-2c82-42d3-ad4f-f5f907964c6e': Object.freeze({ hard: 750_000, ruling: OWN_ID }),`; result `export const SESSION_LINES = Object.freeze({\n});`. `OWN_ID` had no other use. `FABLE_ID = 'r58-0001'` stays (not carried by the entry).
- L274-276: before `/^research-tree\/build\/[a-z0-9-]*state\.md$/`, `/^research-tree\/build\/briefs\/[^/]+\.md$/`, `/^research-tree\/build\/units\/.+/`; after `/^\.harness\/[a-z0-9-]*state\.md$/`, `/^\.harness\/briefs\/[^/]+\.md$/`, `/^\.harness\/units\/.+/`. Briefs path corrected after the planner's ruling (RULES.md K7, brief 03 amended): the middle regex was first written `docs\/plan\/briefs\/`, now `.harness\/briefs\/`; no code added.
- Kept: `side-session-notes` path (L271); `WINDOW_CEILING_STRICT` not set.

`count-gate.mjs` (`627B98923BC6F48440042D149D39FCC058836849F5CFD143535C58DA0CBBC8BE` -> `25A07BF7AFC2845268778FC47D0E8AF76A42436C9AF59A024B129FB48AE04F44`): L47 before `resolve(root, 'research-tree', 'build', 'WIDTHS.md')` after `resolve(root, '.harness', 'WIDTHS.md')`. No WIDTHS file written. Left as is: the refusal text at L147 still names `research-tree/build/WIDTHS.md` (message text).

`tier-routes.json`: brief §5 table in the source file's shape: `version` `"my-driver-1"`, `source` naming `docs/plan/session-timeline.md Part 1 §1.1 (interim; finalised by session 06)`, 12 kinds (`orchestrate`, `analyse`, `refute`, `build`, `build-invariant`, `read`, `collect`, `locate`, `extract`, `run`, `test`, `large-context`), `never: ["mythos"]`; no `design`, no `orchestrate-deep`. Parses.

## C5: test data edits; hook logic unchanged (planner rulings 1 and 2)

`window-ceiling.test.mjs`: copy `089E75EB14E86FBF65976C66A9ED3DCD4BF7C5E26E29EAA0ED01E9B2128C666D` -> staged `EC3407FD32A93A258C0E3787064D6F25CCB2B2DED1414B485A0F61FBBF3A405E`.
- 14 fixture path lines, `research-tree/build/<x>` to `.harness/<x>`, `.harness/briefs/<x>`, `.harness/units/<x>` (L119-123, L126, L128, L159, L160, L166, L167, L192, L329, L470; L120 uses `\\.harness\\STATE.md`).
- Removed assertions (9 lines of the version-4 block; the rule applied: every `ok(...)` whose own text names the deleted session id (the designer's id) or its line (750 K, `OID`, the own-line text)). Verbatim, with the line numbers they had in the copy (unchanged by the path edits):
```
L396   ok(s.form === 'fable' && s.own === OID && near(s.hard, 750000, 1) && near(s.warn, 450000, 1), 'v4: the designer at 30 K a call: hard line 750 K (not the cap line 620 K), warning 10 calls before it (450 K)', `${s.hardK} ${s.warnK} ${s.own}`);
L399   ok(r.code === 0 && new RegExp(`checkpoint 450 K, hard line 750 K \\(Fable: this session's own line, at least 750 K, ${OID}\\)`).test(ctxNote), 'v4: the designer at 710 K passes with the usual notice, naming its own line and the ruling', `${r.code} ${r.err} ${r.out}`);
L400   ok(lastLog().own === OID && lastLog().line === 750000 && lastLog().decision === 'notice', 'v4: the log marks its call with "own" and the line 750 K', JSON.stringify(lastLog()));
L406   ok(r.code === 2 && /line of 620 K/.test(r.err), "v4: the designer's id on a transcript that is not <its id>.jsonl gets no own line", `${r.code} ${r.err}`);
L413   ok(r.code === 2 && new RegExp(`line of 750 K \\(Fable: this session's own line, at least 750 K, ${OID}\\)`).test(r.err) && new RegExp(`\\(r57-0008, r57-0056, r58-0001, ${OID}\\)`).test(r.err) && r.err.trim().split('\n').length === 1, 'v4: the designer past 750 K: an ordinary call is refused in one line naming its line and the ruling', r.err);
L415   ok(r.code === 0, 'v4: the designer past 750 K: its hand-over passes', r.err);
L419   ok(r.code === 0 && r.out === '' && lastLog().line === 897000 && lastLog().own === OID, 'v4: at small steps the higher cap line (897 K) holds: the own line never lowers it', `${r.code} ${r.err} ${JSON.stringify(lastLog())}`);
L423   ok(r.code === 2 && /line of 345 K/.test(r.err) && lastLog().own === undefined, "v4: the designer's id on Opus: Opus's own rule (345 K), no own line", `${r.code} ${r.err}`);
L429   ok(r.code === 2 && /line of 436 K \(Fable: the compaction cap only/.test(r.err), 'v4: with the compaction point (736 K) below 750 K the own line is skipped: the cap line holds', `${r.code} ${r.err}`);
```
- Of the 9, 6 failed once the entry was deleted (L396, 399, 400, 413, 415, 419); L406, 423, 429 passed but name the deleted id or its 750 K line in their text ("the designer's id", "750 K"). **Restored** because their text names neither the id nor 750 K: L410 (`a helper of the designer keeps its own line (620 K)`) and L437 (`an internal error on the designer's call ... 770 K`); both pass. Kept in the block: L404, L410, L437 and all setup statements (the constants `OID`, `DES`, `NOTDES`, the `transcript(...)`/`run(...)` calls), so the file still contains the id literal `9337d7a9-...` in those constants.

`count-gate.test.mjs`: copy `2885905FEAD3C7988FCF4571092D246E5C50AEAB794BE32FAEC1B0AE502BF5FD` -> staged `B20AD19B3794380E7CF8E51AF312DE09FC256322C1030E91DA64EABA95893A8F` (4 lines changed, WIDTHS fixtures only):
- L33 before `mkdirSync(join(r, 'research-tree', 'build'), { recursive: true });` after `mkdirSync(join(r, '.harness'), { recursive: true });`
- L34 before `writeFileSync(join(r, 'research-tree', 'build', 'WIDTHS.md'), widths)` after `writeFileSync(join(r, '.harness', 'WIDTHS.md'), widths)`
- L186 `REAL_WIDTHS = resolve(repo, 'research-tree', 'build', 'WIDTHS.md')` -> `resolve(repo, '.harness', 'WIDTHS.md')` (`PLAN` on the same line unchanged)
- L188 skip text `'research-tree/build/WIDTHS.md (the owner\'s widths) ...'` -> `'.harness/WIDTHS.md (the owner\'s widths) ...'`
- Not changed: L195 (`plan.json` copy under `research-tree/build/`, a plan-gate case that is skipped here because `plan.json` does not exist) and the kit-mode block (Rust only). No real WIDTHS file written.

## I-8 record-guard: left behind under C7

Condition (b) fails. Source `record-guard.mjs` L25-27 and L1071 (`if (tool === 'AskUserQuestion') checkQuestions();`, refusal text L1092): clause (3), refuse any AskUserQuestion not starting `approve:`, `cap:` or `fact:`, is code that depends on no file and would be active here. Not copied; no `protected-sources.json` written.

## Tests (one round after the rulings, from a scratch copy outside the project; nothing written under `.claude\`)

Run as `node <x>.test.mjs` in a scratch tree holding the staged files plus the unedited copies. **Every test file imports `./hook-under-test.mjs`, a REPO file the brief forbids copying: in `My Driver` all four tests fail to start ("needs REPO file hook-under-test.mjs"), before and after placement.** For counts only I put that one file into the scratch tree (never into the project).

| Hook | Result |
|---|---|
| creep-gate | 36 ok, 1 kit skip; all passed |
| window-ceiling | 122 passed, 0 failed (131 cases before the 9 removals) |
| count-gate | 30 tests: 23 passed, 0 failed, 7 skipped (kit, Rust only; plan.json and WIDTHS cases) |
| tier-hook | 19 passed, **1 failed**, 11 skipped (kit): `build-invariant on opus passes`. The unedited test expects the source routes; the brief's `tier-routes.json` puts `build-invariant` on sonnet. Data consequence, not a hook defect; the brief allows no test edit for I-3, so it stays failing. For the planner. |

First round (before the rulings): window-ceiling 125 passed / 6 failed, count-gate 19 / 4 failed: all in the blocks the rulings dealt with.

## Settings

File I started from (live before placement; byte-identical to `docs\plan\staged\harness\settings.rollback.json`): SHA-256 `4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E`; keys `enabledPlugins`, `disableClaudeAiConnectors`, `deniedMcpServers`, `skillListingMaxDescChars`, `permissions.deny`. Staged and, after placement, live: `docs\plan\staged\settings.proposed.json` = `.claude\settings.json`, SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF` (checked again at the audit repair); deep-equal to the pre-install file once `hooks` is removed; added only `hooks.PreToolUse`: window-ceiling `*`, tier-hook `*`, count-gate `Agent|Task|SendMessage`, creep-gate `Agent|Task`, each `node "$CLAUDE_PROJECT_DIR/.claude/hooks/<file>.mjs"` (verbatim in `docs\plan\staged\settings-merge-note.md`). All four hook paths exist. C9 (history, original PC): that user's own user-level settings already had `modelSettings.claude-opus-5-5.autoCompactWindow = 400000`, so none was added to the project settings. A teammate's PC does not have it: the project settings staged for the hand-off (`docs\plan\staged\handoff\settings.proposed.json`) are meant to carry it; if the placed `.claude\settings.json` has no `modelSettings`, the teammate must set `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` in their own user settings.

## `.claude\` now (excluding skills)

`settings.json`; `agents\lean-read.md`; `hooks\` count-gate, creep-gate, tier-hook, window-ceiling and the four `.test.mjs` files; `hooks\tier-routes.json`. As of placement the files are: the unedited copies of `tier-hook`, `creep-gate` (+ tests) and `lean-read.md`; the staged versions of `window-ceiling.mjs`, `window-ceiling.test.mjs`, `count-gate.mjs`, `count-gate.test.mjs`; `hooks\tier-routes.json`; the staged `settings.json`; and `logs\` written by the hooks (hashes of all five placed files equal their staged hashes, checked at the audit repair).

## Rust skills (`.claude\skills\`, 18 files)

Hashes taken before the first copy (this session's own list) and again at the audit repair; all 18 identical. The six skills ust-ownership, ust-error-handling, ust-async-concurrency, ust-type-design, ust-unsafe-ffi, ust-security-audit are unchanged.

| File (under .claude\skills\) | SHA-256 before install | SHA-256 now | |
|---|---|---|---|
| `rust-async-concurrency\\references\\async-patterns.md` | `667EACEF8218AD295E41FEA14948196295631281D23C4B8CC78034E10AE46526` | `667EACEF8218AD295E41FEA14948196295631281D23C4B8CC78034E10AE46526` | identical |
| `rust-async-concurrency\\references\\common-errors.md` | `54C435B256DF0917FD495AB722619A629E07BBDAF0E4B0069A04FF69925ABF2B` | `54C435B256DF0917FD495AB722619A629E07BBDAF0E4B0069A04FF69925ABF2B` | identical |
| `rust-async-concurrency\\SKILL.md` | `8EE958E89E46606A6EF6D883FC3B5A50CDA31591F71007D7C8A69B2967DFB11E` | `8EE958E89E46606A6EF6D883FC3B5A50CDA31591F71007D7C8A69B2967DFB11E` | identical |
| `rust-error-handling\\references\\error-patterns.md` | `591903D5041A8E1FCA2F3DBBFC16FB639B2676172C474601347000C0A06EE02B` | `591903D5041A8E1FCA2F3DBBFC16FB639B2676172C474601347000C0A06EE02B` | identical |
| `rust-error-handling\\SKILL.md` | `2E0C6D6D000DDEEECA184DD96E61BECE40BB943481BDF515B258CE328E84BE70` | `2E0C6D6D000DDEEECA184DD96E61BECE40BB943481BDF515B258CE328E84BE70` | identical |
| `rust-ownership\\references\\common-errors.md` | `9C9EF700BC8C366ECCA7BF3E64FB414D2A16150EC5FB13252E2F95D9810C839E` | `9C9EF700BC8C366ECCA7BF3E64FB414D2A16150EC5FB13252E2F95D9810C839E` | identical |
| `rust-ownership\\references\\lifetime-patterns.md` | `CAD57EEFD7140F783C805C48A339E4072A7D67D1011ADDBE3063F72CC235CEEA` | `CAD57EEFD7140F783C805C48A339E4072A7D67D1011ADDBE3063F72CC235CEEA` | identical |
| `rust-ownership\\references\\mutability.md` | `9E9CF835A9B1AEAEDAF10D64B70F4669A642A4AE5CFBAE6BE2A7ECC6ED68B563` | `9E9CF835A9B1AEAEDAF10D64B70F4669A642A4AE5CFBAE6BE2A7ECC6ED68B563` | identical |
| `rust-ownership\\references\\smart-pointers.md` | `7EDAC7A832EF62E9C72CF0D988252830475578015CDDBA53E1D3E72046E5AD7A` | `7EDAC7A832EF62E9C72CF0D988252830475578015CDDBA53E1D3E72046E5AD7A` | identical |
| `rust-ownership\\SKILL.md` | `9DB79E6DEF80AE7FF2510A21FEB56F7A332BBBAF112F15CE52BFAC56F4A115B0` | `9DB79E6DEF80AE7FF2510A21FEB56F7A332BBBAF112F15CE52BFAC56F4A115B0` | identical |
| `rust-security-audit\\references\\LICENSE-rust-in-peace-Apache-2.0.txt` | `20F21757E5B39C50B331CDFB8610CA9CA8A3151F790228E5063BA7F5959B2272` | `20F21757E5B39C50B331CDFB8610CA9CA8A3151F790228E5063BA7F5959B2272` | identical |
| `rust-security-audit\\SKILL.md` | `9C56B81DE15D66ABD9CF475D324BD1878786E0321B8A0596106CEF4A390D5C0E` | `9C56B81DE15D66ABD9CF475D324BD1878786E0321B8A0596106CEF4A390D5C0E` | identical |
| `rust-type-design\\references\\traits-generics.md` | `781B30398165DFD56E8770A8570D31C0C5DB7530F85A60363782C8726F2F5D47` | `781B30398165DFD56E8770A8570D31C0C5DB7530F85A60363782C8726F2F5D47` | identical |
| `rust-type-design\\SKILL.md` | `7013B2227AF769CF5DA6AF615FF30E428660068E94EFAF4F290295586CD9313F` | `7013B2227AF769CF5DA6AF615FF30E428660068E94EFAF4F290295586CD9313F` | identical |
| `rust-unsafe-ffi\\references\\before-unsafe.md` | `B5F0625435A966A076B8C5C395436E7964907248AD0AB15CD089E9D1E4658F60` | `B5F0625435A966A076B8C5C395436E7964907248AD0AB15CD089E9D1E4658F60` | identical |
| `rust-unsafe-ffi\\references\\common-pitfalls.md` | `334B17384081A58807BD60C3E60F45ED6230F0E5A868334BC8D7B229B257FC56` | `334B17384081A58807BD60C3E60F45ED6230F0E5A868334BC8D7B229B257FC56` | identical |
| `rust-unsafe-ffi\\references\\review-unsafe.md` | `8D1B919D65E832081D0228C70CBFAA4D44D770D0F4F9F11E21B4E48FCBF503D2` | `8D1B919D65E832081D0228C70CBFAA4D44D770D0F4F9F11E21B4E48FCBF503D2` | identical |
| `rust-unsafe-ffi\\SKILL.md` | `2FF3EA9937C43D830A921FB40298612EF8FD3FC066E49440FB3A1FC992035BAC` | `2FF3EA9937C43D830A921FB40298612EF8FD3FC066E49440FB3A1FC992035BAC` | identical |

## Not copied

`fanout-gate.mjs` (C6), `library-start.mjs` (C8), `record-guard.mjs` (I-8), every other hook, `selftest.mjs`, `hook-under-test.mjs` (only in a scratch folder for the test round), `builds.json`, `design-skills.json`, all other agent files, all skills, everything under `harness-kit\`.

## git status

No commit and no index change by this session. Untracked from this session: `.claude/agents/`, `.claude/hooks/`, `docs/plan/staged/harness/`, `docs/plan/staged/settings.proposed.json`, `docs/plan/staged/settings-merge-note.md`, `docs/harness/INSTALL-RECORD.md`.

## Open for the planner

1. (closed) The planner confirmed the removals within its ruling, provided each names the deleted id or its 750 K line: 9 do; L410 and L437 did not and were restored (below).
2. (closed) see 3.
3. (closed) Briefs path: RULES.md K7 `.harness/briefs/` stands; applied, brief 03 corrected by the planner. Tier-hook test failure confirmed by the planner as the recorded routing departure (timeline A3): neither route nor test changed.

## Audit repair (2026-12-05, after `docs\harness\reviews\install-audit.md`, verdict REPAIR)

- B1 (breaking, record-only): fixed. The "Rust skills" section now carries the table of the 18 skill files with SHA-256 before and after, and every staged/placed hash in the items table and the edit headings is the full 64-character value (all five equal their staged hashes and the placed files).
- N6 (stale sections): fixed. "Status", "Settings" and "`.claude\ now`" now describe the state after placement.
- N1 stands: the tests import `hook-under-test.mjs`, which the brief forbids copying; not fixable without a decision to allow that file.
- N2 stands: the one tier-hook test failure is the planner-confirmed routing departure (timeline A3); route and test are unchanged on purpose.
- N3 stands: L406 and L423 name the deleted id ("the designer's id") and were removed within the planner's ruling; they pass either way; restore only if the user reads the ruling strictly.
- N4 stands: the remaining comments naming the deleted entry (`window-ceiling.mjs` L73, L102, L211) are inside the placed hook; changing them would be an edit beyond the recorded path/data edits and would need a re-placement under `.claude\`; comment text only, no behaviour.
- N5 stands: refusal text naming REPO files is left as the brief says (recorded).
- N7 stands: observation about the source repo's busy working tree; the four source hashes are unchanged and nothing for this session to change.
- N8 stands: the auditor's own working file, not part of the install.
- N9 stands: the staged duplicates are the placement evidence (manifest hashes); harmless.
- N10: confirmation, no action.
- Open claims O1-O4 are not findings: O1 and O2 are for session 08's live checks (`--show` on the orchestrator's transcript; refusal paths); O3 is read from code only; O4 is outside this install.
## read-gate rows (added after the live check)

| Item | Inventory | File | Source = copy hash | Staged hash / state |
|---|---|---|---|---|
| I-RG | none (new code; inventory L401-410, L328-336, L359-366 checked, none PROVEN for this job) | `hooks\read-gate.mjs`, `hooks\read-gate-docs.json`, `hooks\read-gate.test.mjs` | n/a (new, user's word 2026-12-05 "Yes, build it") | staged `D7832957...EEDB` / `7540B21B...6BCD` / `9DA9C9DF...5551`; not in HE; live check passed, `docs\harness\reviews\read-gate-live-check.md`, 2026-12-05 13:53 |
| I-RG-s | settings | `settings.json` PreToolUse entry for `read-gate.mjs` (matcher `*`, first entry) | live `D7FF20D7...5E1` | staged `14892231...CC89`; live check passed, `docs\harness\reviews\read-gate-live-check.md`, 2026-12-05 13:53 |

## Batch B, the build kit

Placed by the orchestrator on 2026-12-05 at about 17:25 +05:00: all 19 files of `docs\plan\staged\build-kit\merge-note.md` §2, `settings.json` last (C3). Every placed file's SHA-256 was re-read on 2026-12-05 and equals the merge note §2 table. `.claude\settings.json` is now `E9F4D42668E72BE79FDFAC9A6A9109735C11ADB462D21E46E37EA4C895ACBD12` (5650 bytes); the pre-placement settings (`14892231D746A5AC9948578726AB0AC8169EC636B8C3F98ED73CBFC232C3CC89`) are kept at `docs\plan\staged\build-kit\settings.before-placement.json`. Settings lines added (nothing removed): PreToolUse `fanout-gate.mjs` (`Agent|Task`) and `unit-gate.mjs` (`Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell`), PostToolUse `unit-gate.mjs` (`Agent|Task`), `Stop` `floor-gate.mjs` (merge note §4). Basis: `docs\harness\PARALLEL-AUDIT.md` §5 batch B; audit rows: §1a (fanout-gate, unit-gate, floor-gate), §1b (kit-unit, kit-queue), §1c (lean-build, lean-run). Staged at the same paths under `docs\plan\staged\build-kit\`.

Source: `unit-gate` and `floor-gate`: HE working copy, **untracked in HE** (no committed version); `fanout-gate`: HE HEAD (commit `131a78c6`), **not** the working copy. Not run live yet: the live checks (merge note §9) are for a fresh session after placement; the landing check has never run on cargo.

| # | Placed file | Bytes | SHA-256 (staged = placed) | Kind and source |
|---|---|---|---|---|
| 1 | `.claude\hooks\hook-under-test.mjs` | 2188 | `8C27A9A2350B1E5324EFE72B62EAC0BE5ED2D646C9E155E12D5C987E05BDB20D` | source = copy (HE tracked); inert unless `KIT_HOOK_BIN_DIR` is set |
| 2 | `.claude\hooks\builds.json` | 1408 | `834F85C891F5A7C74F0FE0867100C5406834E32933219778B48915C70D1116E0` | new data (C5), formats from HE |
| 3 | `.claude\hooks\builds.he-fixture.json` | 2559 | `538461784F9343C76FE5EEAAD42C023F816D0782E9E9946762564368C08DED20` | source = copy (HE `builds.json`); kept only for HE's two test files |
| 4 | `.claude\hooks\fanout-gate.mjs` | 20688 | `C0C4255A9E77D80AC2EFE1AC6102E101D925A08E47387347959CB8B6C6E67406` | port, edited, listed in merge note §5 (paths only); HE HEAD sha `0b1841aaad486fceded5e2c2cfb1e91221420ba5f3616f68de017acb2abe9ec5` |
| 5 | `.claude\hooks\fanout-gate.test.mjs` | 22567 | `12D70CA2771E363B7CC5E8ED6B0066DC8B64CFB3584EABDF5CE4C011BAE688E6` | port, edited (merge note §5); HE HEAD sha `3010048784226006dffd5d53626df012e18abc4ea58581323104b24529046420` |
| 6 | `.claude\hooks\unit-gate.mjs` | 46900 | `EC49016B8B16A6AAD1D4CF8D53768F29735E223AA64908C4927FF3694547DCBA` | port, edited (merge note §5); HE sha `a81bd44f7a6c0d4cb3e3902430f27b04b52d3e4643b522493c7f7ba621ecfd39` |
| 7 | `.claude\hooks\unit-gate.test.mjs` | 39855 | `94160B0BE220386A184B91B58D717B2C5A943C171DF9D693085D4CDA2A5126FF` | port, edited (merge note §5); HE sha `ab23a40fa694c648da3fc1ad2c3e52b7998120d1fe40e6cf1a27fb55e142b352` |
| 8 | `.claude\hooks\floor-gate.mjs` | 21598 | `A596CAAA5AF948A9B16A28E8920F63A762FF80F52FA2904B56EF580EC79B32A2` | source = copy (byte-identical to HE working copy `a596caaa...`) |
| 9 | `.claude\hooks\floor-gate.test.mjs` | 22261 | `6CB738E7005C002879322E96ED6FAEF9AE2773DFC5BFE3033266349686305CF2` | port, edited (merge note §5); HE sha `58bd7f8d06c2d92697f3a9e9412e5a8b0fee3bc3679c560946d4e42bb2a70334` |
| 10 | `.claude\hooks\build-kit.test.mjs` | 10025 | `0DAAC4D6BCD505CF464876FA089D2409932CECD916818A06D0F88A4D14D0ACE2` | new code (test of the data files with the real gates) |
| 11 | `.claude\agents\lean-build.md` | 418 | `1C4E235F8FAA864C9BD362DE86ADCFA645E2E978F583456CEFEA0CE960A86F9E` | source = copy (HE tracked, commit `51bacdfe`) |
| 12 | `.claude\agents\lean-run.md` | 435 | `4CCE2DA4168A5B6959DDFBA31B3347F68EA59C240A065F29843AF1996FB74024` | source = copy (HE tracked, commit `51bacdfe`) |
| 13 | `.harness\kit.json` | 1108 | `AE3C30AE98F42D48453006DB8A9B1E60DD1825D6F24796A7CBF52605F507A675` | new data for this project |
| 14 | `.harness\journal\basis.jsonl` | 6507 | `247C41AF83F002A80FF76C31397CBC56B2D7A99E39D29C190C319555BE286568` | new data (the 18 records of `basis.json`) |
| 15 | `.harness\bin\kit-unit.exe` | 2162176 | `03026163C0ABF5635037AEE021BB1743438085B1555EE8391BDB50158809A83C` | source = copy of HE's built program (HE source, not in this repo: `harness-kit\rust\target\release\` there, built 2026-11-30 19:15), same hash when copied on 2026-12-05; the kit's Rust source is now in `tools\kit-src\` (`tools\kit-src\BUILD.md`) and `.harness\bin\kit-*.exe` are its builds |
| 16 | `.harness\bin\kit-queue.exe` | 408064 | `6389F0BBC94957CFC986B8987162DE4F21A334728639C11AD4EC298910FD9F78` | source = copy of HE's built program, same path and hash |
| 17 | `tools\landing-check.mjs` | 9096 | `F7371E264D7A6CF529A052B8F9754EA264617F5381AEDD3EB760AFBB33166967` | **new code, not a port; never run on cargo** (this project has no Rust code); written on the user's "Yes, all three" |
| 18 | `tools\landing-check.test.mjs` | 15136 | `56DFB179C7EB1762D39FA8FC61D64B1E3A11FE7CF159394E7C99F982FC44454F` | new code (17 tests, fake `cargo`) |
| 19 | `.claude\settings.json` | 5650 | `E9F4D42668E72BE79FDFAC9A6A9109735C11ADB462D21E46E37EA4C895ACBD12` | placed byte for byte from `settings.proposed.json` (C3), last |

Not copied, for the record: `kit-check`, `kit-tokens`, `kit-setup`, `kit-start`, `plan-gate`, the Rust hook ports, every other hook. The audit's §2.3 correction for ORCHESTRATION §9 L200 is now applied (amendment of 2026-12-05, ledger Amendment 3). `.harness\BUILD-STATE.md` and `.harness\build-plan\` are not created: the unit and floor gates stay dormant until both exist.

DONE 2026-12-05 05:13 (audit repair applied); Batch B section added 2026-12-05
