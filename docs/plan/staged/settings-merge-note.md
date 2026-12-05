# Settings merge note (session 09, repair round: handover-feed version 1)

Replaces the note of the first round (that note's file is replaced by this one; session 03's note stays as `settings-merge-note.session03.md`). Full manifest (hook, test, CLAUDE.md, order, rollback): `docs\plan\staged\handover\PLACEMENT.md`.

- **Target:** `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` (the orchestrator places it; session 09 never wrote that file).
- **File I started from:** the live `.claude\settings.json`, SHA-256 `E175FD809556E4CD617DCDA740614AF76817DB5D8A8DAFFE1E9FA6347E320E55` (4571 bytes; the file placed from round one).
- **Staged file:** `docs\plan\staged\settings.proposed.json`, SHA-256 `D7FF20D704F4E4B2EE2280442E40FEF538E22ED1065DE16ADBDE7ED94D1275E1` (4567 bytes). Checked with a script: it parses, and with `hooks.SessionStart[0].matcher` set back to `"clear"` it is deep-equal to the live file.
- **The one change:** in `hooks.SessionStart`, `"matcher": "clear"` becomes `"matcher": "*"`, so the hook runs for every SessionStart source (blind check F1: in the desktop app a clear starts a new session and the `clear` matcher never ran, 2 of 2). **No other key changed.** The command is unchanged: `node "C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/handover-feed.mjs"`. The `PostToolUse` entry (`Write|Edit`) is unchanged.
- The hook (version 1) must be placed first: it decides by `source` itself and logs every SessionStart. Placing this settings file with the version 0 hook still in `.claude\hooks\` would make version 0 run on every start and log a skip line per start (harmless, but not what is intended).
- No `bash`. Hooks bind from the message after the settings change; session 10 re-runs its live cases afterwards.
