# P40 h9-sweep: result

## Task 1: hook message strings (C5, message text only; staged in `docs\plan\staged\handoff\.claude\hooks\`)
Rule cited, now the in-repo document: `docs/plan/staged/build-kit/merge-note.md` section 6 ("What each gate refuses", U1-U6 and floor-gate). Forward slashes in the text (a backslash inside a template literal is eaten).
| File line | Before | After |
|---|---|---|
| unit-gate.mjs L476 | `(RUST-RUN.md section 4)` | `(docs/plan/staged/build-kit/merge-note.md section 6, U1)` |
| unit-gate.mjs L485 | `(RUST-RUN.md section 4)` | `(... section 6, U2)` |
| unit-gate.mjs L635 | `(RUST-RUN.md section 4, U1)` | `(... section 6, U1)` |
| unit-gate.mjs L669 | `(RUST-RUN.md section 4)` | `(... section 6, U6)` |
| floor-gate.mjs L183 (copied from live, then edited) | `floor (RUST-RUN.md section 4, U5)` | `floor (docs/plan/staged/build-kit/merge-note.md section 6, floor-gate)` |
| tier-hook.test.mjs L66 (test data) | `'build-invariant on opus passes'`, model `claude-opus-5-5`, expect 0 | `'build-invariant on sonnet passes'`, model `claude-sonnet-5-5`, expect 0 (A3, tier-routes.json) |

Tests, scratch copy of the project with all staged files overlaid, each file alone with `node --test <file>`:
build-kit 8/0, count-gate 23/0, creep-gate 1/0, fanout-gate 1/0, floor-gate 33/0, handover-feed 105/0, read-gate 81/0, tier-hook 20 passed 0 failed 11 skipped (Rust kit mode), unit-gate 32/0, window-ceiling 122/0 (folder without a space). tier-hook now passes (it failed before).
window-ceiling in a folder WITH a space: 121 passed, 1 failed, still failing. Case: "above the line passes: Bash node \"<path with space>/window-ceiling.mjs\" --show"; the hook refuses ("context 308 K is past this coordinator's line... only the hand-over passes") because its allow rule for the `--show` command does not match a quoted path containing a space. Pre-existing, hook logic untouched. A clone in a path with a space sees this one failure.

`docs\plan\staged\handoff\merge-note.md` updated: staged hook file list with SHA-256 live and staged (unit-gate, floor-gate, hook-under-test, window-ceiling.test, tier-hook.test), tests paragraph, placement order, live check (read-gate, fanout-gate, `node --test` per file).

## Task 2: `docs\product\EMS-GAP-SCAN.md` section 4
All `core/*.py`, `app/*.py`, `scripts/*.py` labels replaced by plain names ("the EMS backup module (backend core)", "the EMS payment-rail module", and so on); `chain.py` in the row at L160 became "the chain module". Nothing else changed. No `.py` remains.

## Task 3: `docs\plan\staged\build-kit\merge-note.md`
- L14 HE build path of the exe copies: now "the HE repository, `harness-kit\rust\target\release\` (the HE repository is not in this repo; built ...)".
- L22 root: now relative to the project root.
- Section 4 settings lines (4 commands): shown in the `$CLAUDE_PROJECT_DIR` form, with a hand-off note under the heading saying they were staged with the planning PC's absolute path (history kept true).
- Section 8: "Absolute path of landing-check..." sentence says it was staged absolute and is now `tools/landing-check.mjs`.
- `C:/my-driver-work/...` (copies_dir, in `.harness\kit.json`) left: a configurable working folder of the plan, not a user path.

## Task 4: autoCompactWindow clause
ORCHESTRATION.md section 16 C9 (L343), ENFORCEMENT-MATRIX.md rows 14.23 and 16.C9, INSTALL-RECORD.md C9 sentence: each now says the staged project settings `docs\plan\staged\handoff\settings.proposed.json` carry it, so a clone has it once placed.

## Task 5: sweep (script `p40-h9-sweep.mjs`, 202 files scanned; skipped: logs, reviews, work except plan\work\P09, EDGE-AI-SOLUTIONS, learning P39)
- `Users[\\/]+User\b`: 16 hits in 5 files
- `OneDrive[\\/]+Documents`: 12 hits in 2 files
- `harness-engineering[\\/]` (not `source\`): 8 hits in 2 files
- `EMS_workshop`: 0; `coord-main`: 0; `\.(py|tsx|jsx|sql):[0-9]`: 0

Remaining hits, reason:
- `.claude\settings.json` L88-132 (11 commands, both patterns): live absolute hook paths; replaced by `$CLAUDE_PROJECT_DIR` in the staged `settings.proposed.json`; orchestrator places (C3).
- `.claude\hooks\window-ceiling.test.mjs` L124 (1): fixture `Users\User`; fixed in the staged copy, awaits placement (guard refuses my write).
- `docs\plan\staged\handoff\merge-note.md` L7, L36 (3): describe the before-form of the change (history), intended.
- `docs\harness\PARALLEL-AUDIT.md` L3 (1): "HE = `C:\Users\User\Documents\projects\harness-engineering`" definition. Not my file: owner should make it "the HE repository (not in this repo)".
- `docs\harness\TOKEN-COUNT-SELFCHECK.md` L4 (1): a transcript path of the planning PC (`C:\Users\User\.claude\projects\...jsonl`). Not my file: owner to neutralise.
- `docs\orchestration\ORCHESTRATION.md` L13-17 (5 `harness-engineering\...`): the tag table naming the original location of each source copy; the table already says the originals are not in this repo. Intended.
- `docs\harness\GIT-INIT.md` L49, 51, 52 (3): git diffstat lines of the first commit (file names `harness-engineering/...` under `docs\orchestration\source`); history output, intended. Not my file.

## Side finding (not fixed, not my file in this task)
`ORCHESTRATION.md` L21, L23, L38 contain path text with backslashes eaten (`docsorchestrationRECORD-INDEX.md`, `toolskit-src`, `docsorchestrationsource`, `docsproductDEFINITION.md`, `docsplanBUILD-PLAN.md`, `docsharnessINSTALL-RECORD.md`). Owner of the document should repair.

DONE 2026-12-05
