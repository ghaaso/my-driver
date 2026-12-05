# Placement manifest: handover-feed (session 09)

The app refused session 09's write of a file under `.claude\hooks\` (the refusal is final: "This session only shares the folder, so it can't edit them"). Everything under `.claude\` is therefore staged here and the orchestrator places it, byte for byte. Read each staged file in full before placing it.

| # | Staged file | Destination | Replaces | SHA-256 of the staged file (bytes) |
|---|---|---|---|---|
| 1 | `docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.mjs` | nothing (new file) | `C2F8D234B3DCDE793D84A33F0051A825C4839D9A1F4EA8D25FBD911BBC1356B5` (9976) |
| 2 | `docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.test.mjs` | nothing (new file) | `FBA2BFEB63B4326CAC83FB71958BDF22765B231296E9366BD92B32F13FEFD547` (18400) |
| 3 | `docs\plan\staged\settings.proposed.json` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` | the live file, SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF` (4103) | `E175FD809556E4CD617DCDA740614AF76817DB5D8A8DAFFE1E9FA6347E320E55` (4571) |

(The hashes of rows 1 and 2 are repeated, with any later change, in `docs\harness\HANDOVER-FEED.md` §6; if they differ, the record is the newer.)

## Order

1. Place rows 1 and 2 (the hook and its test). Check each SHA-256 after copying. Nothing runs yet: no settings entry names the hook.
2. Optionally run `node .claude\hooks\handover-feed.test.mjs` from the project folder (about 10 s, writes only to a temporary folder) to confirm the placed copy passes: expected `52 passed, 0 failed`.
3. Place row 3 (the settings file) and check its SHA-256. It adds only `hooks.SessionStart` (matcher `clear`) and `hooks.PostToolUse` (matcher `Write|Edit`); no existing key changes (`settings-merge-note.md`).
4. Hooks bind from the message after the settings change. Start session 10 (blind live check) as a fresh session afterwards.

## Rollback

- Settings: copy `docs\plan\staged\handover\settings.rollback.json` (SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF`, the file as it was before this placement) over `.claude\settings.json`.
- Hook files: delete `.claude\hooks\handover-feed.mjs` and `.claude\hooks\handover-feed.test.mjs` (only after the settings are rolled back, or the two hook entries fail on every Write and Edit).
- Logs created by the hook (`.claude\logs\handover-writes.jsonl`, `.claude\logs\handover-feed.jsonl`) may stay; they are the evidence session 10 reads.

## Not staged

`docs\harness\HANDOVER-TEMPLATE.md` and `docs\harness\HANDOVER-FEED.md` were written in place. `.harness\ORCHESTRATOR-STATE.md` is written by the orchestrator only (C10).
