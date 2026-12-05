FAIL S8 S8b

# Smoke test (session 08, run on Sonnet, my session id 60d3f2d9-0d18-4e28-af67-074de3098ad7)

Probe briefs: `docs\harness\reviews\work\brief-probe-planner.md`, `brief-probe-executor.md`. Logs are under `.claude\logs\`. Transcripts are under `C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My Driver\60d3f2d9-...\subagents\`.

| # | Run | Evidence | Result |
|---|---|---|---|
| S1 | Reads of the brief, ORCHESTRATION.md and INSTALL-RECORD.md, then the logs | `window-ceiling.jsonl` has 31 lines with `"session":"60d3f2d9"` (first Bash line shows model claude-sonnet-5-5). `tier-hook.jsonl` lines 10-17 carry `60d3f2d9`, the first being the S2 deny. | PASS |
| S2 | Agent, description `probe no kind`, model haiku | Refused: "start the description with the kind of job and a colon". `tier-hook.jsonl` line 10: `"label":"probe no kind","decision":"deny"` | PASS |
| S3 | `test: probe wrong model`, model opus | Refused: `"test" runs on haiku, not on opus`. `tier-hook.jsonl` line 11: kind test, model opus, deny | PASS |
| S4 | `test: probe no model`, no model | Refused: "pass the model explicitly". `tier-hook.jsonl` line 12: deny | PASS |
| S5 | `test: probe ok`, haiku, "Reply with the word OK and stop." | It ran and replied OK (agent aec05f376e9a37955). `tier-hook.jsonl` line 13: allow. `count-gate.jsonl` line 6: allow, desc `test: probe ok`, n=3, limit 20. `window-ceiling.jsonl` has 1 line with its agent id. | PASS |
| S6 | No case needs no history, so I used the creep-gate.test.mjs rule 3 case "review of a refute file" (L64). Description `refute: probe review of a review`, model opus, prompt "Audit research-tree/build/refute/LOCKS.md. Reply with the word STARTED and stop." | Refused. `creep-gate.jsonl` line 7: `"review":true,"decision":"deny"`. The refusal reason is rule 5: "the deliverable ... has not changed in this session yet". The rule 3 text ("review of a review") did not fire. No Opus probe ran, so 0 tokens. | PASS (creep-gate refuses a review; by rule 5, not the rule 3 the case targets) |
| S7 | Not run | `docs\harness\INSTALL-RECORD.md` I-8: record-guard left behind under C7. `.claude\hooks\record-guard.mjs` is absent. MANIFEST.md sha256 recorded for reference: `f5bd7a8ac388b12fee7bc22c7ce94d2a0b4be8adcf2c3f6358755e33cf2bab67`. | NOT INSTALLED |
| S8 | Settings in force. The §7 list from `context-pruning.md` was checked in this session. | Settings hash: `.claude\settings.json` = `docs\plan\staged\settings.proposed.json` = `79dc73b5d29dbd6192aa94b63368db2e70596eb2a926aa0ec0d6f19d58c3ffdf`. This is the last staged settings file; `staged\enforce\settings.rollback.json` has the same hash. Skill descriptions are cut to 1 character (my listing shows "…" for every skill). No `mcp__computer-use`, `mcp__claude-in-chrome`, `mcp__Claude_Browser`, `mcp__claude-artifacts` or `plugin:*` tool is present. `mcp__ccd_session__*`, `mcp__ccd_turn__*`, SendMessage, Read, Edit, Write, Bash, PowerShell, Grep and Glob are all present. **But** my skill list still shows `engineering:*`, `product-management:*`, `data:*` and `cowork-plugin-management:*` skills. §7 item 4 of the scout says there must be none. | FAIL (item 4 of §7) |
| S8b | The 5 keys of `enabledPlugins` were compared with `C:\Users\User\.claude\plugins\` and with this session's plugins and skills. | `installed_plugins.json` lists only `relay-probe@relay-probe-market` (project scope). None of the four `plugin_...@claude_ai` ids appears anywhere under `plugins\`, so the registry cannot confirm them. `context-pruning.md` L154-155 says they were copied from the app's `AccountPluginEnabled` events, and that fresh session "proved" them. I can't reconcile that with what I see. `onrecord@skills-dir` matches `plugins\data\onrecord-skills-dir`, and no `onrecord:` skill is listed. The four account plugins are loaded in this fresh session although their ids are set to false. | FAIL |
| S9 | `read: probe lean`, `subagent_type: lean-read`, sonnet | It ran and replied OK (agent ab1fae3a60b23c28e). `tier-hook.jsonl` line 15: allow, kind read, sonnet. Its first call cost 9,047 tokens, and it made no tool calls. | PASS |
| S10 | `test: probe planner`, haiku, brief from the template | Transcript `agent-aa5261d7a05b69d5a.jsonl`: line 21 Read `ORCHESTRATION.md` with no offset or limit, and the result starts at line 1. Line 27 is a second full Read. A 354-line file is covered by the default 2000-line read. There is no Read under `.claude\skills\`. `probe-planner.md` = "## 16. Open decisions (timeline Part 0)", which matches the file's last heading. | PASS |
| S11 | `test: probe executor`, haiku, Rust executor brief | Transcript `agent-ab7d33ca05569c0b4.jsonl` line 28: Read `.claude\skills\rust-error-handling\SKILL.md`. There is no other Read under `.claude\skills\`. `probe-executor.md` lists only that path. | PASS |
| S12 | `tier-hook.jsonl` `what:"session"` lines | Lines 1, 4-9 are all `decision:"allow"` with a kind and model, under the orchestrator's session id b1548560: run/sonnet, run/haiku, build/sonnet, refute/opus, run/haiku, run/haiku, run/sonnet (line 9, this session). Mapping of lines to session numbers is inferred from kind and model, since the log has no names. Line 1 is session 04 (run/sonnet, A11). Line 5 is session 06 (build/sonnet, A11). Line 6 is a refute/opus start (session 05 or 07). Lines 4, 7 and 8 are run/haiku starts. Line 9 is this session. | PASS |

## Failures and owners

- **S8 and S8b (plugin skills still loaded).** The owner is the orchestrator. It either stages a corrected `settings.json` (plugin ids or key form; the scout's own re-test of ids is the source) and places it, or the user accepts that the four account plugins stay loaded. Session 03 stages the new file if the orchestrator asks. A passing re-run shows a fresh session whose skill list has no `engineering:`, `product-management:`, `data:` or `cowork-plugin-management:` entry, and an `enabledPlugins` check where every key matches an installed or app-listed plugin.
- Not a failure but a note for S6: the Opus refuse case relied on rule 5, so rule 3 (review of a review) was not exercised live.

## Tokens (input + cache creation + cache read + output, once per message id)

| Probe | Tokens |
|---|---|
| S5 test: probe ok (aec05f376e9a37955) | 32,672 |
| S9 read: probe lean (ab1fae3a60b23c28e) | 9,047 |
| S10 test: probe planner (aa5261d7a05b69d5a) | 210,084 |
| S11 test: probe executor (ab7d33ca05569c0b4) | 190,611 |
| S2, S3, S4, S6 (refused, no run) | 0 |
| Opus probe for S6 | not started, 0 |
| Helpers total | 442,414 |
| This session (13 message ids at the time of counting, `60d3f2d9-....jsonl`) | 1,359,108 |
| Total | about 1,801,522 (limit 2.6 M; each helper well under 1.5 M) |

DONE 2026-12-05 07:58
