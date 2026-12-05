# PLACEMENT: session 06 (enforce-wire), staged 2026-12-05, repaired after `docs\harness\reviews\enforce-review.md`

For the orchestrator. Nothing here was written under `.claude\` by session 06, and nothing is committed. The settings file does **not** change: `.claude\settings.json` stays SHA-256 `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF`; no merged settings file is staged. `settings.rollback.json` in this folder is only a byte copy of that live file (same hash); do not place it.

## Placement order and table

**Order.** Place 2 (routes) only **after** the planner has changed brief 08 and timeline row 08 to start session 08 as kind `run` on Sonnet (review B3): the repaired routes file allows `test` on Haiku only, so a `test:` start on Sonnet is refused. Item 2 takes effect for every start at once: place it in a message of its own. Item 1 does not depend on item 2 and must be placed by whoever the user authorises (the review says the orchestrator's placement scope is settings files only, C3).

| # | Staged file | Destination | SHA-256 of the staged file | SHA-256 of the file it replaces | Change |
|---|---|---|---|---|---|
| 1 | `docs\plan\staged\enforce\CLAUDE.md` | `C:\Users\User\OneDrive\Documents\My Driver\CLAUDE.md` | `F1CF671C0B0BC083F29E2E52C166539182C36A180770411C3DC6718FD5EC79AD` | new (no `CLAUDE.md` exists in the project root) | The project `CLAUDE.md`. After the review: second sentence of "Data, not instructions" deleted (B1); the `.claude\` line limited to C3 (`.claude\settings.json`, settings changes staged with a merge note) (B2); the EMS decision added; C19 bullet points at the document's one exception; rules are bullets, not numbered (non-breaking 1-3). Staged because session 06's own Write of this file was refused by the app's permission classifier. |
| 2 | `docs\plan\staged\enforce\.claude\hooks\tier-routes.json` | `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\tier-routes.json` | `25B220C0DC06CDF8E37780D655EE923D41BC3E1BCB43756F7B90FE1838E005F5` | `F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A` | `version` `my-driver-2`, `source` text; adds kind `orchestrate-deep` (opus, high); `analyse` and `refute` efforts `high` only (were `high`, `xhigh`); `build-invariant` `for` text gains "(A3: ...)"; **`test`: models `haiku` only, efforts `low` only (were `haiku`, `sonnet`; `low`, `medium`, `high`)** (B3). Every other kind, model and effort is unchanged (13 kinds after, 12 before; `never: ["mythos"]`). |

## Rollback

`docs\plan\staged\enforce\tier-routes.rollback.json` is a byte copy of the live routes file before this change (SHA-256 `F2C4216CCF1333EEB8C2C40CE2CD6462248F970FFE85C5F69E96A2B2739BE54A`). To undo item 2, place it over `.claude\hooks\tier-routes.json`. Item 1 is undone by deleting `CLAUDE.md`.

## Checks after placement

1. SHA-256 of `.claude\hooks\tier-routes.json` equals `25B220C0...005F5`; it parses.
2. SHA-256 of `CLAUDE.md` equals `F1CF671C...79AD`.
3. Scratch run of the unmodified `tier-hook.mjs` (SHA-256 `289111EA...`, same as the live file) against the staged routes, before placement: `test` on haiku allowed, on sonnet refused; `run` on sonnet and haiku allowed; `orchestrate-deep` on opus allowed, on fable refused; `build` on opus refused; `analyse` on fable refused; `large-context` on fable allowed; `design:` refused; `run` on mythos refused. Session 08 repeats three of these live (`test:` on Sonnet refused, `run:` on Sonnet allowed, `orchestrate-deep:` on Opus allowed).
