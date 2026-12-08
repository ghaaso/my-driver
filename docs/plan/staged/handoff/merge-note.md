# Merge note: settings for the hand-off copy (C3)

Staged file: `docs\plan\staged\handoff\settings.proposed.json`. Placed only by the orchestrator (C3).

## What changed (against the live `.claude\settings.json`)

1. All 11 hook commands: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/<name>.mjs"` becomes `node "$CLAUDE_PROJECT_DIR/.claude/hooks/<name>.mjs"` (works on any PC and folder; shown working on Claude Code 2.1.335 on Windows via Git Bash, path with a space).
2. One key added: `"modelSettings": {"claude-opus-5-5": {"autoCompactWindow": 400000}}`. Why: `window-ceiling.mjs` L183-195 (`windowFor`) reads `modelSettings.<model>.autoCompactWindow` from user settings, then project settings, then `settings.local.json`; with none it falls back to a per-family default. On this PC the value is in the user settings only (ORCHESTRATION section 16 C9), so a teammate's clone would lack it and the hand-over line would move. Every other key is kept unchanged.

## SHA-256

- live `.claude\settings.json`: e9f4d42668e72be79fdfac9a6a9109735c11adb462d21e46e37ea4c895acbd12
- proposed: 7f87c5f3023e2282fd7aa083285a4dc3a17bb87236524d070ee79842da591e05

## Placement

1. Read the proposed file; confirm `node -e "JSON.parse(require('fs').readFileSync('docs/plan/staged/handoff/settings.proposed.json','utf8'))"` passes.
2. Copy it byte-for-byte over `.claude\settings.json`.
3. `sha256sum .claude/settings.json` must equal the proposed hash above.
4. Start a fresh session (hooks bind from a new session, ORCHESTRATION section 10).

## Live check after placement (a fresh session)

- read-gate: the session's first non-Read tool call (for example a Bash `git status`) is refused until `docs\orchestration\ORCHESTRATION.md` has been read in full.
- fanout-gate: a helper start (Agent) whose prompt has no `token limit N M (expected about E M, basis <record id>)` line is refused.

## Staged hook files (P40 h1 and h9)

Folder: `docs\plan\staged\handoff\.claude\hooks\`. Each is copied over the file of the same name in `.claude\hooks\` (placed by the orchestrator, like the settings, C3). Message text, comments and test data only; no hook logic changed (C5).

| File | SHA-256 live | SHA-256 staged | What differs from live |
|---|---|---|---|
| `unit-gate.mjs` | 808b9d6a64fa73415a9478ed821293c4e8ae0c09a87008bf3ea58b166a338f52 | 586c6d88edc78f15c2a70a65831a1aa447512577fc192f58d1938eb10df3e0af | L717 message `docs\plan\BUILD-PLAN.md` (backslashes doubled so they print; live prints them eaten); L476, L485, L635, L669 message `(RUST-RUN.md section 4...)` becomes `(docs/plan/staged/build-kit/merge-note.md section 6, U1 / U2 / U1 / U6)` |
| `floor-gate.mjs` | e6e63e85728f01959de53dcee96b636d9e89890aedd1bea78011fc92db761c59 | 9cf687be2314d8a5e0b8d1bc32c997c1f5eb178bf908ceb8b5f4fcf0555712c0 | L183 message `floor (RUST-RUN.md section 4, U5)` becomes `floor (docs/plan/staged/build-kit/merge-note.md section 6, floor-gate)` |
| `hook-under-test.mjs` | 31588b6bc7c5e99a4e3450eb778fd61047afaa18debeaa1e5a1ccb645da031e4 | 793baf84b62fd108a1e132a4d470bd89a7898b3228bf38eff99ea629ba02cc00 | L28 error text `tools\kit-src` becomes `tools/kit-src` (a backslash in the template literal is eaten) |
| `window-ceiling.test.mjs` | ec3407fd32a93a258c0e3787064d6f25ccb2b2ded1414b485a0f61fbbf3a405e | ca36f727b12e94024d03476e9910e9756670bef61528162e94f68c10f4ab5b01 | L124 fixture `Users\User\` becomes `Users\someone\` |
| `tier-hook.test.mjs` | 9cd8e05b01c1a2ee22c7ef8d63a8261dcdd42f246aad52439a4b3f88d31fab24 | 0976fcaa5f34326ce0680bc627b2f19ac5dcbf6f54424ae9addcc5735c74a2f7 | L66 expectation: `build-invariant` on `claude-opus-5-5` passing becomes on `claude-sonnet-5-5` passing (`tier-routes.json` routes it to Sonnet, settled decision A3, ORCHESTRATION section 16) |

Settings: live `.claude\settings.json` e9f4d426...bd12; staged `settings.proposed.json` 7f87c5f3...1e05 (full hashes above).

Tests (scratch copy of the project with every staged file overlaid; each file on its own, `node --test <file>`): build-kit 8/0, count-gate 23/0, creep-gate 1/0, fanout-gate 1/0, floor-gate 33/0, handover-feed 105/0, read-gate 81/0, tier-hook 20 passed, 0 failed, 11 skipped (Rust kit mode), unit-gate 32/0, window-ceiling 122/0 in a folder without a space. In a folder with a space in its path window-ceiling is 121 passed, 1 failed: the case "above the line passes" runs `node "<path>/window-ceiling.mjs" --show` and the hook's refusal is not lifted for a quoted path containing a space. It is older than this staging (baseline failure), not caused by it, and its logic is left unchanged: a clone in a folder whose path has a space shows this one failure; elsewhere none.

## Placement order (all together, then a fresh session)

1. Copy the five staged hook files over the live ones (check each hash above) and place `settings.proposed.json` over `.claude\settings.json` (steps in "Placement" above). Do both before the first new session: the settings only change the hook command form and add `autoCompactWindow`, the hook files only change text, so any order is safe, but one fresh session is needed after both.
2. `sha256sum` each placed file against the staged column.
3. Start a fresh session (hooks bind from a new session, ORCHESTRATION section 10).

## Live check after placement (a fresh session)

- read-gate: the first non-Read call (for example Bash `git status`) is refused until `docs\orchestration\ORCHESTRATION.md` has been read in full.
- fanout-gate: a helper start with no `token limit N M (expected about E M, basis <record id>)` line is refused.
- Tests: `node --test .claude\hooks\<name>.test.mjs` for each of the ten test files (one file per call; a folder argument is no use on this Node). Expected: as in the Tests paragraph above.
