# P40 hand-off record: the repo made self-standing for the implementer teammate

Session P40 (`analyse`, Opus high; state file `.harness\P40-STATE.md`, `Session 65ead3b6`, `Cap 40 M tokens`). Brief from the orchestrator, 2026-12-05. Read first: `docs\orchestration\ORCHESTRATION.md` in full (357 lines). Inputs: `docs\handoff\work\external-refs.md` (the scan, read §A head, §C, §D, §E, counts). Nothing committed (C2); `.claude\settings.json` not written (C3).

## Decisions (journal, written as they occur)

- **D1. The hand-off set.** The files the teammate needs are: `README.md` (new), `CLAUDE.md`, `.gitignore`, `.claude\` (agents, hooks, skills, settings), `tools\` (with the new `tools\kit-src\`), `.harness\kit.json`, `.harness\bin\`, `.harness\journal\`, `.harness\build-plan\`; `docs\orchestration\ORCHESTRATION.md`, `docs\orchestration\source\` (unmodified source copies), `docs\orchestration\RECORD-INDEX.md` (new); `docs\harness\` ENFORCEMENT-MATRIX, BRIEF-TEMPLATE, HANDOVER-FEED, HANDOVER-TEMPLATE, INSTALL-RECORD, LIVE-CHECK-BUILD-KIT, TOKEN-COUNT, TOOLS-INVENTORY; `docs\scout\harness-inventory.md` (ORCHESTRATION's "HI", cited about 100 times) and `docs\scout\rust-skills-evaluation.md` (cited by §13); `docs\product\` DEFINITION, PRINCIPLES, OPEN-RISKS, EMS-GAP-SCAN, EMS-PORT-LEDGER, `design\`; `docs\architecture\` (ARCHITECTURE, MODULE-MAP, `adr\`, `work\`); `docs\plan\` BUILD-PLAN, `work\P09\`, `staged\build\`, `staged\handoff\`, product-timeline, session-timeline; `docs\learning\`, `docs\research\`; this record. Everything else is process history and goes on the archive proposal (§ Archive proposal). The zero-search checks run over this set.
- **D2. Archived files keep their path under `archive\`.** A document in the hand-off set that cites an archived file (for example ORCHESTRATION §0 citing the ledger) is not rewritten: the README states that a cited path not found in place is at `archive\<same path>`. Reason: in-repo, no mass citation edits, history stays readable.
- **D3. Hook commands use `$CLAUDE_PROJECT_DIR`.** Shown to work: a scratch project (folder name with a space) with a SessionStart hook `node "$CLAUDE_PROJECT_DIR/probe.mjs"`, run by this PC's Claude Code 2.1.335 (`claude.exe -p`, headless), ran the hook before the login check; the probe recorded `CLAUDE_PROJECT_DIR` = the folder (forward slashes), the script path resolved with the space intact, shell `C:\Program Files\Git\bin\bash.exe`. Hook commands on Windows run through Git Bash, so the teammate needs Git for Windows (Claude Code on Windows needs it anyway). The hooks themselves already compute the project folder from their own location (`resolve(here, '..', '..')`) and the transcript folder from it (`count-gate.mjs:92`), and read `~\.claude` through `os.homedir()`: no hook logic changes for portability.
- **D4. Build kit: source comes into the repo.** The HE kit source exists on this PC (`harness-kit\rust`, HE commit `131a78c6`, 2026-12-04); `kit-unit` needs only `kit-core` and `kit-queue`, whose only dependencies are `serde_json` and `regex` (about 5,200 lines in the three crates). The shipped `.harness\bin\kit-unit.exe` (`03026163…a83c`) and `kit-queue.exe` (`6389f0bb…9f78`) are byte-identical to HE's `target\release` builds. So the three crates go to `tools\kit-src\` with their own workspace, lock file, toolchain file and a build recipe, and the provenance is written down; the teammate can rebuild without HE.
- **D5. Staged build files: a documented first step of the build, not placed now.** `BUILD-STATE.md` must name the build coordinator's session id, which exists only when the teammate starts the build; `WIDTHS.md` is read by count-gate at once and would cap helpers now; `builds.json` adds `crates` to `code`, which refuses any writing helper that names `crates`, including this pass's own helpers and any planning session before the build. The merge note's order (§4) already is the first step; the README and BUILD-PLAN name it as such.
- **D6. Basis.** ORCHESTRATION L23 is changed to name the file that exists and that fanout-gate reads, `.harness\journal\basis.jsonl` (18 records), instead of creating a duplicate `.harness\basis.json`; every record id cited by the operative documents is indexed in `docs\orchestration\RECORD-INDEX.md` with where its claim or figure is stated in the repo.
- **D7. EMS citations.** Keeper documents cite `EMS-GAP-SCAN.md`, `EMS-PORT-LEDGER.md` (design papers, DEFINITION, ADR-005/006) and `docs\scout\ems-feature-inventory.md` (seven design papers). The two product documents stay and lose their EMS code locations (behaviour text stays, location dropped); the scout inventory goes to the archive (a scout report, not a product document; its citations resolve under D2).
- **D8. Repo-root absolute paths stripped mechanically first** (one script, before the helpers): in the hand-off set, `C:\Users\User\OneDrive\Documents\My Driver\` became repo-relative, the forward-slash form became `$CLAUDE_PROJECT_DIR/`, the bare root in backticks became "the repository root". 15 files changed; `.harness\kit.json` left for its helper (its paths depend on the working folder kit-unit runs the check in).

## Step table

| # | Step | Who | Output | State |
|---|---|---|---|---|
| 1 | Read ORCHESTRATION, scan; decide D1-D8 | P40 | this record | done |
| 2 | `$CLAUDE_PROJECT_DIR` probe | P40 | D3 | done |
| 3 | Strip repo-root paths | P40 | D8 | done |
| 4 | Helper wave 1 | Sonnet helpers | see Helpers | done; H8 README returned 21:12 (118 lines); H5 returned 21:12 (decision 12 at L38, L9/L21/L23/L41/L45/L115/L203/L293/L343; follow-up: L343 C9 wording depends on H1's settings); H7 returned (no unit file written; report: UR-29 at DEFINITION L89, numbering paragraph L57, journal L5; 7 rewrites: OPEN-RISKS 1, PAY-LEDGER 5, P36 learning record 1; full-pattern search 1 hit before, 0 after; `C:/my-driver-work` kept as the planned build folder) |
| 4b | H4 returned: CLAUDE.md (sources named with in-repo copies; Read first starts with README; "After a clear" split: state file present → read it, absent → fresh orchestrator reads README and ORCHESTRATION), BRIEF-TEMPLATE (repo-relative, basis r57-0173, points at RECORD-INDEX), 7 harness docs neutral or marked history; agents and skills unchanged; 2 remaining hits are in-repo `docs\orchestration\source\harness-engineering\...` paths. Follow-up: autoCompactWindow wording after H1 | H4 | `.harness\units\P40-h4-harnessdocs.md` | done |
| 4c | H2 returned 21:16: `tools\kit-src\` holds kit-core, kit-queue, kit-unit, HE's `Cargo.lock` (accepted by `--locked` unchanged) and `rust-toolchain.toml`; `cargo build --release --offline --locked` exit 0 in 21 s, nothing downloaded; `cargo test --offline --locked` 59 passed, 0 failed; built exes differ in hash from the shipped ones because the hash follows the target-folder path (HE's own unchanged source built into two other folders also differed; only HE's default `target\release` reproduces the shipped hashes); built and shipped exes print the same usage, exit 64. Recipe and provenance in `tools\kit-src\BUILD.md` | H2 | `.harness\units\P40-h2-kit.md` | done |
| 4d | H7b returned 21:14: EMS-GAP-SCAN 94 citation lines → 0 (G-01..G-52 ids, verdicts, release, owner, depends-on columns diffed unchanged); EMS-PORT-LEDGER needed none (cites only EI lines, in repo); P40 note under both titles; all seven searches 0 after. Left: §4 coverage labels name EMS modules by file (`core/backup.py`): to the final sweep | H7b | `.harness\units\P40-h7b-ems.md` | done |
| 4e | H6 returned 21:14: `docs\orchestration\RECORD-INDEX.md` (193 lines): 117 distinct ids cited in 114 operative files; classes B 17, S 58, H 38, N 4 (N: three made-up ids in hook tests or the live check, and `r57-0107` at `docs\harness\PARALLEL-AUDIT.md:88`, an archive candidate); ORCHESTRATION cites 79 ids: B 17, S 50, H 12, N 0; every figure ORCHESTRATION relies on is stated in its own sentence or table (task-2 list empty); all 18 basis records are measured/observed and usable by fanout-gate; harness-inventory 12 lines made neutral. Incident: H6 ran H3's `gen.mjs` from the shared scratchpad 3 times by mistake (same output each time); H3 told to re-check its 12 rows | H6 | `.harness\units\P40-h6-index.md` | done |
| 4f | H1 returned: staged `docs\plan\staged\handoff\settings.proposed.json` (11 hook commands `node "$CLAUDE_PROJECT_DIR/.claude/hooks/<x>.mjs"`, plus `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` because window-ceiling's `windowFor` reads it and a clone lacks this PC's user settings; JSON valid) and `merge-note.md`; `.harness\kit.json` check commands use the relative `tools/landing-check.mjs` (kit-unit runs the check in the landing copy's root), note free of PC facts; `count-tokens.mjs`, `wake-on-idle.ps1` derive the transcript folder from the repo root (same value here); hook comments say "HE original, not in this repo"; a guard refused Edit on `.claude\hooks\` partway: three corrected hook files staged under `docs\plan\staged\handoff\.claude\hooks\` (unit-gate L717 message, hook-under-test L28 message, window-ceiling.test L124 fixture), **not** copied live by P40 (placement is the orchestrator's). Tests before/after identical: all pass except two pre-existing failures (tier-hook.test: expects Opus for build-invariant, routes say Sonnet per A3; window-ceiling.test: a `--show` case breaks on the space in the folder name); with the staged files overlaid, window-ceiling 122/0, unit-gate 32/0 | H1 | `.harness\units\P40-h1-setup.md` | done |
| 4g | H3 returned: 12 rows have `tests.file` `crates/<crate>/tests/it/<suffix>.rs` and ids `<area>_inv_<nnn>` (66 tests; md-x-size in `xtask`, md-x-load in `md-server`, md-x-android-lib tests md-ffi), source MODULE-MAP §5 "Invariant tests of units with no R1 ids"; re-checked after the gen.mjs incident. Acceptance: kit-unit reads no row fields (only unit names and kit.json); in a scratch repo `kit-unit start` exit 0 for 47/47 rows and `list` exit 0 listing 47; the hooks' own row readers (floor-gate `readRows`, unit-gate `rowOf`) over the 47 rows: "rows loaded 47; bad 0", exit 0; a broken-row control exit 1. BUILD-PLAN §11 "First step of the build"; PC facts replaced; staged WIDTHS.md and merge note updated (WIDTHS hash `94d5c09b…0500`), builds.json and BUILD-STATE.md unchanged. Open: where port contract-test suites live; md-mapbuild golden counts; push_inv_004, litert_inv_001 are inferences | H3 | `.harness\units\P40-h3-rows.md` | done |
| 6 | Sweep helper H9 (meter 5-hour 65 %, weekly 81 %): stage remaining HE-doc message strings (unit-gate, floor-gate), tier-hook.test expectation (A3), EMS-GAP-SCAN §4 module names, build-kit merge note paths, C9 wording ×3, full search | H9 | `.harness\units\P40-h9-sweep.md` | done |
| 7 | JSON check by P40 (node `JSON.parse`): staged settings, live settings, kit.json, live and staged builds.json, tier-routes.json, read-gate-docs.json all parse; staged settings keep every live key and add `modelSettings`; 47 rows parse; `tests.file` set on 45, an array on md-skeleton (two files), absent on md-suite (the full-suite run row, P9-11, by design) | P40 | — | done |
| 6r | H9 returned: staged under `docs\plan\staged\handoff\.claude\hooks\` also `floor-gate.mjs` (L183) and further `unit-gate.mjs` message lines (L476, L485, L635, L669), all now citing `docs\plan\staged\build-kit\merge-note.md` §6 instead of HE's `RUST-RUN.md`, and `tier-hook.test.mjs` (L66 expects Sonnet, A3). With every staged file overlaid in a scratch copy, each hook test file run alone passes: build-kit 8/0, count-gate 23/0, creep-gate 1/0, fanout-gate 1/0, floor-gate 33/0, handover-feed 105/0, read-gate 81/0, tier-hook 20/0 (11 skipped), unit-gate 32/0, window-ceiling 122/0; in a folder whose path has a space window-ceiling is 121/1 (the `--show` case's allow rule does not match a quoted path with a space; hook logic, left alone, listed open). EMS-GAP-SCAN §4 module labels made plain; build-kit merge note neutral; C9 clause in ORCHESTRATION, ENFORCEMENT-MATRIX (2 rows), INSTALL-RECORD; handoff merge note has the hash table, placement order and live check | H9 | `.harness\units\P40-h9-sweep.md` | done |
| 8 | P40 repaired lost backslashes left by H5 in ORCHESTRATION L21, L23, L38, L45, L203 (8 paths, e.g. `docsorchestrationRECORD-INDEX.md` → `docs\orchestration\RECORD-INDEX.md`); a search for the same fault over the hand-off set found no other file | P40 | ORCHESTRATION.md | done |
| 9 | Final search by P40 over the hand-off set (README, CLAUDE.md, `.claude\` agents/skills/hooks, `tools\`, kit.json, rows, journal, ORCHESTRATION, RECORD-INDEX, the eight harness docs, two scout docs, product docs and design papers, architecture, BUILD-PLAN, timelines, P09 decision record, staged build, build-kit merge note): `Users\User` 1 hit (live `window-ceiling.test.mjs:124`, fixed in the staged copy); `OneDrive\Documents` 0; `EMS_workshop` 0; `coord-main` 0; EMS code citations `.py/.tsx/.jsx/.sql:<line>` 0; `harness-engineering\` outside `source\` 5 (ORCHESTRATION L13-17, the source-tag table, which L9 defines as in-repo copies under `docs\orchestration\source\`). Live `.claude\settings.json` keeps its 11 absolute commands until the orchestrator places the staged file; staged handoff merge note: 2 hits, history of the live file | P40 | — | done |
| 10 | Clean-up: `C:\my-driver-work\target-kit` (267 MB, H2's offline kit build, outside the repo) and `C:\my-driver-work\build.log`: removal refused by Claude Code's safety check; left for the user or orchestrator to delete | P40 | — | open |
| 4a | README: on-device AI listed as in progress (P39 done, P41 drafting `EDGE-AI-SOLUTIONS.md`), DONE line removed | P40 | README.md | done |
| 5 | Archive proposal | P40 | § Archive proposal | done |

- **D9. Kept in place beyond D1** (operative content the hand-off set cites): `docs\plan\staged\build-kit\merge-note.md` (cited 8 times as "MN": row format, kit-unit verbs, live checks of the build kit), `docs\architecture\work\` (ADR rulings and P36 source lines, cited by the decision record and ADRs). The rest of `docs\plan\staged\build-kit\` goes to the archive.

## Helpers

Wave 1, started 2026-12-05 after the meter reading (5-hour 58 %, weekly 80 %; session at 3.9 M tokens). All `lean-build`, Sonnet, background; each owns its files, none shared.

| Helper | Owns | Output | Limit (expected) |
|---|---|---|---|
| H1 setup | staged settings + merge note under `docs\plan\staged\handoff\`, `.harness\kit.json`, `tools\count-tokens.mjs`, `tools\wake-on-idle.ps1`, hook comments, message strings and test fixtures | `.harness\units\P40-h1-setup.md` | 3 M (2) |
| H2 kit | `tools\kit-src\**` | `tools\kit-src\BUILD.md`, `.harness\units\P40-h2-kit.md` | 3 M (2) |
| H3 rows | `.harness\build-plan\md-*.json`, MODULE-MAP, BUILD-PLAN, `docs\plan\staged\build\*` | `.harness\units\P40-h3-rows.md` | 4.5 M (3) |
| H4 harness docs | CLAUDE.md, BRIEF-TEMPLATE, `.claude\agents`, `.claude\skills`, seven `docs\harness\` files | `.harness\units\P40-h4-harnessdocs.md` | 3 M (2) |
| H5 orchestration | ORCHESTRATION.md (decision 12, L9-23, PC facts), both timelines | `.harness\units\P40-h5-orch.md` | 3.5 M (2.5) |
| H6 records | `docs\orchestration\RECORD-INDEX.md`, harness-inventory, rust-skills-evaluation | RECORD-INDEX, `.harness\units\P40-h6-index.md` | 3 M (2) |
| H7 product | DEFINITION (UR-29), PRINCIPLES, OPEN-RISKS, design papers, ARCHITECTURE, ADRs, architecture work, learning (not P39), research, P09 decision record | `.harness\units\P40-h7-product.md` | 3.5 M (2.5) |
| H7b EMS | EMS-GAP-SCAN, EMS-PORT-LEDGER | `.harness\units\P40-h7b-ems.md` | 3 M (2) |
| H8 README | `README.md` | README, `.harness\units\P40-h8-readme.md` | 2.5 M (1.5) |

The archive proposal is compiled by P40 itself (a listing, no helper).

## Archive proposal (nothing moved; waits for the user's OK)

Rule (D2): "archive" means move to `archive\<same relative path>`; the README says a cited path not found in place is there. "Delete" is for copies of live files and for files that only describe this PC. Excluded: `docs\orchestration\source\` (kept), P39 files and P41's files (`docs\architecture\EDGE-AI-SOLUTIONS.md`, `.harness\units\P41-*`; P41 running since 21:10, orchestrator's message), `.claude\logs\` and `docs\orchestration\work\` (in `.gitignore`, never in a clone; nothing to do).

| Path | Why the implementer does not need it | Target |
|---|---|---|
| `.harness\ORCHESTRATOR-STATE.md` | the planning orchestrator's hand-over; on a clone, CLAUDE.md "After a clear" and handover-feed would treat it as the teammate's own state | archive, **must** move before hand-off (the orchestrator's last write) |
| `.harness\P09-STATE.md`, `P21`-`P37-STATE.md` (16 files), later `P40-STATE.md` | sessions' hand-over files of the planning phase (cited as history, 121 mentions resolve under D2) | archive |
| `.harness\units\*` except `P39-*` (21 files: pa-*, replan-*, replan2-*, P09-r*, P26-R4, P38 checkpoint, github-push, P40-h*) | helper outputs of planning passes | archive (P39-* after P39 ends) |
| `docs\plan\briefs\` (60) | briefs of planning sessions 01-10, P-series, S1 | archive |
| `docs\plan\staged\` except `build\`, `handoff\`, `build-kit\merge-note.md`: `enforce\`, `handover\`, `harness\`, `read-gate\`, `worker-skills\`, `settings-merge-note*.md`, `settings.proposed.json`, `settings.pruning-*` | settings and hook stagings already placed; rollback copies | archive |
| `docs\plan\staged\build-kit\` except `merge-note.md` (`.claude\`, `.harness\bin\*.exe`, `tools\`, settings copies) | byte copies of files live in `.claude\`, `.harness\bin\`, `tools\` (about 2.6 MB of binaries) | delete |
| `docs\plan\staged\handoff\` | after the orchestrator places the settings | archive |
| `docs\plan\work\product\`, `docs\plan\work\replan\` | digests and replanning work files | archive |
| `docs\product\work\` (P01, P08, P37; 19), `docs\product\reviews\` (2) | definition work files and reviews (reviews superseded, decision 10) | archive |
| `docs\harness\reviews\` (19 incl. `work\`) | reviews and audits of the harness setup | archive |
| `docs\harness\GIT-INIT.md`, `PARALLEL-AUDIT.md`, `TOKEN-COUNT-SELFCHECK.md` | setup records (PARALLEL-AUDIT cited 4 times by the plan: resolves under D2) | archive |
| `docs\orchestration\ORCHESTRATION-LEDGER.md`, `docs\orchestration\reviews\` | the rule-by-rule ledger of the sources and its review (ORCHESTRATION L3 cites the ledger: resolves under D2) | archive |
| `docs\scout\ems-feature-inventory.md`, `orchestration-doc-sources.md`, `context-pruning.md`, `context-pruning-verification.md` | scout reports of the planning phase (EI cited by design papers: resolves under D2) | archive |
| `docs\handoff\work\` (external-refs, P36-checkpoint, rust-skills-handover, settings.proposed.json) | this pass's scan and earlier work files | archive |
| `tools\sessions.txt` | this PC's session ids (only `wake-on-idle.ps1` uses it; see H1) | delete |
| `docs\handoff\P40-handoff-record.md` | this record | keep until hand-off, then archive |

## For the orchestrator: what to place (C3 / C5)

Merge note: `docs\plan\staged\handoff\merge-note.md` (placement order, hashes, live check). Place together, byte for byte, then start a fresh session for the live check:

| Staged file | Placed at | SHA-256 (staged) |
|---|---|---|
| `docs\plan\staged\handoff\settings.proposed.json` | `.claude\settings.json` | `7f87c5f3023e2282fd7aa083285a4dc3a17bb87236524d070ee79842da591e05` |
| `docs\plan\staged\handoff\.claude\hooks\unit-gate.mjs` | `.claude\hooks\unit-gate.mjs` | `586c6d88edc78f15c2a70a65831a1aa447512577fc192f58d1938eb10df3e0af` |
| `...\floor-gate.mjs` | `.claude\hooks\floor-gate.mjs` | `9cf687be2314d8a5e0b8d1bc32c997c1f5eb178bf908ceb8b5f4fcf0555712c0` |
| `...\hook-under-test.mjs` | `.claude\hooks\hook-under-test.mjs` | `793baf84b62fd108a1e132a4d470bd89a7898b3228bf38eff99ea629ba02cc00` |
| `...\tier-hook.test.mjs` | `.claude\hooks\tier-hook.test.mjs` | `0976fcaa5f34326ce0680bc627b2f19ac5dcbf6f54424ae9addcc5735c74a2f7` |
| `...\window-ceiling.test.mjs` | `.claude\hooks\window-ceiling.test.mjs` | `ca36f727b12e94024d03476e9910e9756670bef61528162e94f68c10f4ab5b01` |

C5 statement: no hook logic changed. Changes are (a) the 11 settings commands (path form only) and one added settings key (`modelSettings.claude-opus-5-5.autoCompactWindow = 400000`, the C9 interim rule); (b) refusal and error message strings in unit-gate (L476, L485, L635, L669, L717), floor-gate (L183) and hook-under-test (L28), now citing in-repo documents instead of HE's `RUST-RUN.md` / `harness-kit/rust`; (c) test data (window-ceiling.test L124 fixture, tier-hook.test L66 expectation per A3); (d) comments (already live). Before/after lines: `.harness\units\P40-h1-setup.md`, `.harness\units\P40-h9-sweep.md`. Live check after placement (fresh session): its first non-Read call is refused by read-gate until ORCHESTRATION is read in full; a helper start with no limit line is refused by fanout-gate; `node --test` of each `.claude\hooks\*.test.mjs` file on its own passes (expected: as in step 6r; window-ceiling 121/1 in a folder with a space, a pre-existing `--show` case).

Before hand-off (the orchestrator's last steps): move `.harness\ORCHESTRATOR-STATE.md` to the archive (on a clone, CLAUDE.md "After a clear" and handover-feed would read it as the teammate's own state); delete `C:\my-driver-work\` (outside the repo, 267 MB; my removal was refused by the safety check).

## Done-when, item by item

1. No outside pointer in the hand-off set: step 9 (0 hits except those explained there; the live settings and one live test fixture change on placement).
2. `$CLAUDE_PROJECT_DIR` hook commands, shown working (D3); hooks already compute the project and `~\.claude` paths, and the transcript folder from the project path; `tools\count-tokens.mjs` and `tools\wake-on-idle.ps1` now do too; kit.json relative; CLAUDE.md, agents, skills table, BRIEF-TEMPLATE repo-relative (H4).
3. Kit source in `tools\kit-src\` with `BUILD.md`: offline locked build exit 0, 59 tests pass, provenance and hashes (D4, step 4c).
4. 12 rows have their own invariant test files and ids (MODULE-MAP §5); all 47 rows accepted by `kit-unit start` and by the hooks' row readers (step 4g).
5. Staged build files: a documented first step (D5; BUILD-PLAN §11; README).
6. Start-here guide: root `README.md` (H8; on-device AI listed as in progress per the orchestrator's 21:10 message).
7. Product documents cite no EMS code: EMS-GAP-SCAN 94 → 0 (step 4d), other product and architecture docs 7 rewrites (H7), EMS-GAP-SCAN §4 labels (H9).
8. Basis: ORCHESTRATION L23 names `.harness\journal\basis.jsonl`; `docs\orchestration\RECORD-INDEX.md` indexes 117 ids; every figure ORCHESTRATION relies on is inline (step 4e).
9. UR-29 in DEFINITION §1.2 (L89); ORCHESTRATION §1 decision 12 (L38) with its source line; PC rules made true for the teammate (H5, step 8).
10. Archive proposal: § Archive proposal; nothing moved.

## Open points

- Hook `window-ceiling.mjs` `--show`: an allow rule misses a quoted path with a space (1 test case; pre-existing; logic, not changed).
- Rows: where the port contract-test suites live; md-mapbuild golden counts; `push_inv_004`, `litert_inv_001` are inferences (H3).
- Rebuilt kit programs differ in hash from the shipped ones (path-dependent build); the shipped ones stay authoritative, BUILD.md says how to replace them.
- `docs\architecture\EDGE-AI-SOLUTIONS.md` (P41, running) was not scanned or edited.
- `.claude\settings.json` keeps account-specific plugin and connector ids; inert on another account.

## Phase close (six questions)

Goal: a repo the teammate can clone and build from with no outside repository. Where it fits: after the build plan (P09), before hand-off. Why: the choices are D1-D9. Before/after: hook commands and kit.json were absolute paths of this PC, the kit had no source, 12 rows had no test file, product docs cited EMS code, the basis file named at L23 did not exist; now they don't, it has, they have, they don't, it names the file that exists. Evidence: the probe (D3), kit build and tests (4c), row acceptance (4g), hook tests on the staged overlay (6r), JSON parse (7), final search (9); nothing skipped silently. What remains: placement and its live check, the archive move after the user's OK, the open points above.

Tokens: the session read 24.2 M at the sweep start (creep-gate's count); the sweep helper used 0.09 M of context; limit 40 M.


## Archive carried out (the user's OK, relayed 21:28: "Yes, archive them")

Limits from the orchestrator's message: `docs\plan\staged\handoff\` not moved (archived after placement and the live check); `.harness\ORCHESTRATOR-STATE.md`, `.harness\units\P39-*`, `P41-*`, `docs\learning\`, `docs\architecture\EDGE-AI-SOLUTIONS.md` untouched; nothing deleted (the delete candidates went to `archive\` too); `git mv` for tracked files; nothing committed. Also left in place: `.harness\P40-STATE.md` (this session's state file, read by fanout-gate while it runs; archive it after P40 ends).

- Moved: 82 entries, 225 files, to `archive\<same path>`: 223 by `git mv` (shown as renames), 2 untracked by plain move (`archive\.harness\units\P40-h9-sweep.md`, `archive\.harness\units\github-push-result.md`; the second is not P40's: it sat in `.harness\units\` and matched the list).
- Links: 302 path citations in 35 hand-off files rewritten to `archive\...` (longest path first; separator style kept; a path already under `archive\` is not touched); then 54 bare-name citations (`P26-STATE.md` and the like, `PARALLEL-AUDIT.md`, `ORCHESTRATION-LEDGER.md`) in 9 files given their archive path. A second relink pass changed 0: no link to an old place is left. Not relinked on purpose: this record's archive table (it lists the original paths), the staged `WIDTHS.md` (its hash is recorded in the merge note; its one `PARALLEL-AUDIT.md` mention resolves by the README rule), `docs\learning\` (orchestrator's limit). 47 rows and the staged builds.json still parse.
- Search again over the hand-off set: `Users\User` 1 (live `window-ceiling.test.mjs:124`, fixed in the staged copy), `OneDrive\Documents` 0, `EMS_workshop` 0, `coord-main` 0, EMS code citations 0, `harness-engineering\` outside `source\` 5 (ORCHESTRATION L13-17, the in-repo source-tag table). Unchanged from step 9.

DONE 2026-12-05 21:31:12 +0500
