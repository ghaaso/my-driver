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
