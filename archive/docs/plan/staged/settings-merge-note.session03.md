# Settings merge note (session 03 harness-install)

- Target: `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` (the orchestrator places it; this session never wrote that file).
- File I started from: the live `.claude\settings.json`, SHA-256 `4E88180080D85DD9707FB55F1CEFC9A66F15D4461B07118C02765297F044DE7E`, 3239 bytes, read at 2026-12-05 01:3x and re-hashed at the end (unchanged). Top-level keys: `enabledPlugins`, `disableClaudeAiConnectors`, `deniedMcpServers`, `skillListingMaxDescChars` (= 1, I-1), `permissions` (only `deny`, 25 entries).
- Staged file: `docs\plan\staged\settings.proposed.json`, SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF`. Checked with a script: with `hooks` removed it is deep-equal to the live file, so **no existing key or value changed**. The only added top-level key is `hooks`.
- Added keys, verbatim (`hooks.PreToolUse`, in this order):
  1. matcher `*`: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/window-ceiling.mjs"` (type `command`)
  2. matcher `*`: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/tier-hook.mjs"`
  3. matcher `Agent|Task|SendMessage`: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/count-gate.mjs"`
  4. matcher `Agent|Task`: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/creep-gate.mjs"`
  No record-guard entry (I-8 left behind under C7). No `env`, `skillOverrides`, `permissions.allow`, `defaultMode`, `modelSettings`.
- C9 finding: `C:\Users\User\.claude\settings.json` already has `modelSettings.claude-opus-5-5.autoCompactWindow = 400000`, so none is added here.
- All four hook paths exist today (the unedited copies are in `.claude\hooks\`). **Do not place this file until the staged hook files and `tier-routes.json` are placed** (see `staged\harness\PLACEMENT.md`): tier-hook refuses every helper start while `tier-routes.json` is missing, and the window-ceiling and count-gate copies in `.claude\hooks\` are not yet the edited ones.
