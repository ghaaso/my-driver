# Placement manifest: handover-feed, second repair (version 2)

Replaces the version 1 manifest (kept as `rollback\PLACEMENT.v1.md`). The app refuses session 09's writes under `.claude\`, so the two hook files are staged and the orchestrator places them byte for byte. Read each in full first. Reason: the re-check of version 1 (`docs\harness\reviews\handover-check.md`, "Re-check of version 1") found that no identity key reaches the hook after a desktop clear; the orchestrator's ruling adds the key `armed-write` (`docs\harness\HANDOVER-FEED.md` §9).

| # | Staged file | Destination | Replaces (live now) | SHA-256 of the staged file (bytes) |
|---|---|---|---|---|
| 1 | `docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.mjs` | version 1, `3CD2997DAC70181552F5D22F1436C667269DAD52406E975A8335CBF9D871CBBE` | `E29AFC3E755E2B4F6806B7FF66C012FA8BF82AE2C5AAF1364F67B5F9322E7139` (14933) |
| 2 | `docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.test.mjs` | version 1, `C06486B3BDA23817F7ACC498FA3A7C29551CDA981318E6B89E03D6294A307C85` | `3F38507DAB122E9D2076B86DBE1FE5A19DACC8F78A5954FD0352EEA078608E0A` (33567) |

**Settings: no change, none staged.** The hook's registration is unchanged (SessionStart matcher `*`, PostToolUse `Write|Edit`; live settings `D7FF20D704F4E4B2EE2280442E40FEF538E22ED1065DE16ADBDE7ED94D1275E1` stay). **`CLAUDE.md`: no change.** `docs\harness\HANDOVER-TEMPLATE.md` was edited in place (new SHA-256 `3DBDF0BB5EF3BBA16EED3FBCA12E803EBF816C351056A861B2C54472274A8C3E`, 4288 bytes; it gains the guard line and the operating rule).

## Order

1. Place rows 1 and 2. Check each SHA-256 after copying. The settings already run the hook on every SessionStart, so version 2 acts from the next session start; hooks bind from the message after the change.
2. Optional: from the project folder run `node .claude\hooks\handover-feed.test.mjs` (about 25 s, temporary folder only). Expected: `105 passed, 0 failed`.
3. The orchestrator's operating rule from now on (template): after writing the hand-over it starts no session and sends no message until the user has cleared, and the user clears within 30 minutes of the write, or the orchestrator writes it again.
4. Session 10 re-runs its live cases.

## Rollback

`docs\plan\staged\handover\rollback\`: `handover-feed.v1.mjs` (SHA-256 `3CD2997D...1CBBE`) over `.claude\hooks\handover-feed.mjs`; `handover-feed.test.v1.mjs` (`C06486B3...7C85`) over `.claude\hooks\handover-feed.test.mjs`. Older versions: `handover-feed.v0.mjs`, `handover-feed.test.v0.mjs`, `settings.v0.json`. The template edit is additive (two inserted blocks); no copy of its previous text is kept.

## Not staged

`docs\harness\HANDOVER-TEMPLATE.md` and `docs\harness\HANDOVER-FEED.md` are written in place. `.harness\ORCHESTRATOR-STATE.md` is written by the orchestrator only (C10).
