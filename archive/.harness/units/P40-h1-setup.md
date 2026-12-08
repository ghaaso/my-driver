# P40 h1-setup: result

## Task 1: staged settings
- `docs\plan\staged\handoff\settings.proposed.json` (JSON valid, node-parsed): 11 hook commands changed to `node "$CLAUDE_PROJECT_DIR/.claude/hooks/<name>.mjs"`; added `"modelSettings": {"claude-opus-5-5": {"autoCompactWindow": 400000}}` because window-ceiling.mjs L183-195 `windowFor` reads that key from user, project, local settings, else a family default (the teammate lacks the user-settings copy, C9). All other keys kept.
- `docs\plan\staged\handoff\merge-note.md`: changes, SHA-256 (live e9f4d426...bd12, proposed 7f87c5f3...1e05), placement steps, live check (read-gate, fanout-gate).

## Task 2: .harness\kit.json
- Source (kit-unit main.rs L532-575, kit-queue kit.rs L715-760): check_one/check_all run with the landing copy as working folder; placeholders `{file}`, `{args}`, and `{project}` in copies_dir only.
- Non-comment changes: `check_one` `"C:/Users/User/OneDrive/Documents/My Driver/tools/landing-check.mjs"` -> `"tools/landing-check.mjs"`; `check_all` same. `//` note rewritten (no PC fact; says copies_dir may be changed, must be outside project and OneDrive; `{project}` placeholder noted).
- unit-gate.mjs reads only `copies_dir` (L249, `{project}` replaced, DEFAULT_COPIES L99 same as kit.json); it does not read check_one/check_all. Consistent.

## Task 3: tools
- `tools\count-tokens.mjs`: import adds `fileURLToPath`; `PREFERRED_PROJECT` was `'C--Users-User-OneDrive-Documents-My-Driver'`, now `PROJECT_ROOT.replace(/[^A-Za-z0-9]/g, '-')` with `PROJECT_ROOT` = folder above tools. Value on this PC identical (checked).
- `tools\wake-on-idle.ps1` L17: was `$dir = "C:\Users\User\.claude\projects\C--Users-...-My-Driver"`, now `$projectRoot` from `$PSScriptRoot\..`, `$dir = $HOME\.claude\projects\<root with non-alphanumerics as "-">` (same value here, checked).
- `tools\sessions.txt`: read by nothing (only a usage comment in count-tokens.mjs and an old review doc name it). Left as is, for P40's archive list.
- `tools\landing-check.test.mjs` L174 fixture `C:/Users/x/OneDrive/Documents/target` -> `C:/Users/x/OneDrive/target` (still refused by the `/onedrive/` regex; test passes).

## Task 4: hooks
Comments rewritten (RUST-RUN.md, RUST-PHASE-A.md, harness-kit/rust/DESIGN.md, HOOKS brief now "HE original, not in this repo") in unit-gate.mjs, floor-gate.mjs, floor-gate.test.mjs, creep-gate.test.mjs, tier-hook.test.mjs, hook-under-test.mjs. Fixture strings: unit-gate.test.mjs L157 `C:/Users/User/Documents/projects/harness-engineering` -> `C:/Users/someone/projects/other-repo`.

Non-comment changes:
- unit-gate.mjs L717 message: `(RUST-RUN.md section 4)` -> `(docs\\plan\\BUILD-PLAN.md)` (source text with doubled backslashes so the printed text is `docs\plan\BUILD-PLAN.md`).
- hook-under-test.mjs L28 error text: `in harness-kit/rust)` -> `in tools/kit-src)` (forward slash: a backslash inside the template literal would be eaten).
- window-ceiling.test.mjs L124 fixture: `C:\\Users\\User\\AppData\\Local\\Claude-Data\\claude_x\\...` -> `C:\\Users\\someone\\AppData\\Local\\Claude-Data\\claude_x\\...`.

IMPORTANT, three files NOT correctly placed live. The Edit tool was refused on `.claude\hooks\` midway (an earlier scripted write had already landed). I did not bypass the refusal. Live state of those three: unit-gate.mjs L717 reads `docs\plan\BUILD-PLAN.md` with single backslashes (prints "docsplanBUILD-PLAN.md"); hook-under-test.mjs L28 says `tools\kit-src` (prints "toolskit-src"); window-ceiling.test.mjs L124 still has the `Users\User` fixture. Corrected copies are staged at `docs\plan\staged\handoff\.claude\hooks\{unit-gate.mjs,hook-under-test.mjs,window-ceiling.test.mjs}`: P40 must copy them over the live files. The other hook edits are live.

## Tests (per file, `node --test <file>`)
Before (baseline): build-kit 8/0, count-gate 23/0, creep-gate 1/0, fanout-gate 1/0, floor-gate 33/0, handover-feed 1/0, read-gate 1/0, tier-hook FAIL (1 case: "build-invariant on opus passes"), unit-gate 32/0, window-ceiling FAIL (121 pass, 1 fail), count-tokens 6/0, landing-check 17/0.
After (live): identical. (`node --test .claude/hooks/` as a folder reports 1 failure on this Node and is no use.)
After with the three staged files overlaid in a scratch copy of the project: window-ceiling 122 passed, 0 failed; unit-gate 32/0; all others as above (build-kit fails there only because the scratch copy lacks its other files).
Both baseline failures are older than my edits. Tier-hook: tier-routes.json (A3, Sonnet for build-invariant) against a test expecting Opus. window-ceiling: the failing case runs `node "<project>/.claude/hooks/window-ceiling.mjs" --show`, which fails with a space in the path ("My Driver") and passes in a folder without one.

## Task 5: search
`grep -rnE "Users[\\/]User\b|OneDrive[\\/]Documents|harness-engineering[\\/]|EMS_workshop" .claude/hooks .claude/agents tools .harness/kit.json -I | grep -v "tools/kit-src"`
Output: (no lines, none found). The landing-check `/\/onedrive(\/|$)/i` regex is lowercase and not matched by the pattern. The staged copies under `docs\plan\staged\handoff\.claude\hooks\` are not part of the search and contain no hits either.

## Open points
- Message strings still citing RUST-RUN.md section 4 (unit-gate.mjs L476, L485, L635, L669; floor-gate.mjs L183) left unchanged: the brief named only L717; no test depends on them being changed.
- HE-relative paths in logic (`docs/program/monitor/round9/rust`, `research-tree/build/rust-plan`, `builds.he-fixture.json`) are path constants of an inert mode; left as they are (the unit-gate.mjs header already says so).
- The window-ceiling space-in-path failure may matter for a teammate whose folder has a space.

DONE 2026-12-05
