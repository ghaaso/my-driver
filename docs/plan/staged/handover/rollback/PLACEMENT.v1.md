# Placement manifest: handover-feed, repair round (version 1)

Replaces the round-one manifest (kept as `rollback\PLACEMENT.v0.md`). The app refuses session 09's writes under `.claude\`, so everything below is staged and the orchestrator places it byte for byte. Read each staged file in full before placing it. Repairs follow the blind check `docs\harness\reviews\handover-check.md` (REPAIR T6) and the orchestrator's rulings 1-7 (see `docs\harness\HANDOVER-FEED.md` §8).

| # | Staged file | Destination | Replaces (live now) | SHA-256 of the staged file (bytes) |
|---|---|---|---|---|
| 1 | `docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.mjs` | version 0, `C2F8D234B3DCDE793D84A33F0051A825C4839D9A1F4EA8D25FBD911BBC1356B5` | `3CD2997DAC70181552F5D22F1436C667269DAD52406E975A8335CBF9D871CBBE` (12949) |
| 2 | `docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.test.mjs` | version 0, `FBA2BFEB63B4326CAC83FB71958BDF22765B231296E9366BD92B32F13FEFD547` | `C06486B3BDA23817F7ACC498FA3A7C29551CDA981318E6B89E03D6294A307C85` (26610) |
| 3 | `docs\plan\staged\settings.proposed.json` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` | `E175FD809556E4CD617DCDA740614AF76817DB5D8A8DAFFE1E9FA6347E320E55` | `D7FF20D704F4E4B2EE2280442E40FEF538E22ED1065DE16ADBDE7ED94D1275E1` (4567) |
| 4 | `docs\plan\staged\handover\CLAUDE.md` | `C:\Users\User\OneDrive\Documents\My Driver\CLAUDE.md` | `F1CF671C0B0BC083F29E2E52C166539182C36A180770411C3DC6718FD5EC79AD` (3816) | `E09C357F35B363A0930BA7A35DC18BAE0C424C13E3DB2322EF2BAC8DC7463238` (4273) |

Row 3 differs from the live settings in one value only: `hooks.SessionStart[0].matcher` `"clear"` becomes `"*"` (`docs\plan\staged\settings-merge-note.md`). Row 4 differs from the live `CLAUDE.md` only by one appended section, "After a clear" (68 words; checked with `diff`).

## Order

1. Place rows 1 and 2 (hook and test). Check each SHA-256 after copying. Until row 3 is placed the old matcher `clear` still limits when the hook runs, so nothing changes yet.
2. Optional: from the project folder run `node .claude\hooks\handover-feed.test.mjs` (about 20 s, writes only to a temporary folder). Expected: `75 passed, 0 failed`.
3. Place row 3 (settings). Check its SHA-256. Hooks bind from the message after the settings change.
4. Place row 4 (`CLAUDE.md`) at any point; it is independent of the hook (the orchestrator's ruling 6 asked for it as a second route). Check its SHA-256.
5. Session 10 re-runs its live cases afterwards.

## Rollback

All version 0 files are kept under `docs\plan\staged\handover\rollback\`:
- `settings.v0.json` (SHA-256 `E175FD80...0E55`) over `.claude\settings.json`;
- `handover-feed.v0.mjs` (`C2F8D234...56B5`) over `.claude\hooks\handover-feed.mjs`;
- `handover-feed.test.v0.mjs` (`FBA2BFEB...D547`) over `.claude\hooks\handover-feed.test.mjs`;
- `CLAUDE.md`: copy the live file's bytes back by removing the appended "After a clear" section (the original SHA-256 is `F1CF671C...79AD`); the original is the staged file minus its last 5 lines (blank line, heading, blank line, paragraph) and its previous last line has no trailing newline.
- Before round one: `docs\plan\staged\handover\settings.rollback.json` (`79DC73B5...FFDF`, no handover entries).
Place the old settings first if the hook files are to be removed (a settings entry naming a missing hook fails on every Write and Edit).

## Not staged

`docs\harness\HANDOVER-TEMPLATE.md` and `docs\harness\HANDOVER-FEED.md` are written in place. `.harness\ORCHESTRATOR-STATE.md` is written by the orchestrator only (C10). Logs `.claude\logs\handover-writes.jsonl` and `handover-feed.jsonl` may stay.
