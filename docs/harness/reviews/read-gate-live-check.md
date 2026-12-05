# read-gate live check

PASS

Tester: run (judged), Sonnet, session `745eb711` (log id). Clock 2026-12-05 13:52-13:53 (+05:00). Document read: `docs\orchestration\ORCHESTRATION.md`, 354 lines (the Read tool shows 355 numbered lines; the gate counts 354).

## Steps

| Step | Call | Expected | What happened | Result |
|---|---|---|---|---|
| A1 | Glob `CLAUDE.md`, alone, first call | refused | refused, "not yet read: lines 1-354" (log deny, gaps [[1,354]]) | pass |
| A2 | Read ORCHESTRATION.md `limit: 40` | runs | ran (lines 1-40); log allow "read of a required document" | pass |
| A3 | same Glob, alone | refused, names unread lines | refused, "not yet read: lines 41-354" | pass |
| A4 | Read full + same Glob, one message | Read runs, Glob refused | Read ran (354 lines); Glob refused, "not yet read: lines 41-354" (the Read had not finished when the hook ran) | pass |
| A5 | same Glob, alone | runs | ran; returned 3 paths; log allow "read in full" | pass |
| B1 | merge-note §9 and §8a checks | see below | see below | pass |
| B2 | `node --test ".claude/hooks/read-gate.test.mjs"` (13:52:26) | 81 passed | `81 passed, 0 failed`; node: tests 1, pass 1, fail 0, skipped 0 | pass |
| B3 | helper `test: read-gate probe`, haiku, agent id `a765951720e1d9424` | refused, then allowed | first Glob refused (text below); Read ran; second Glob ran and returned 3 paths | pass |
| B4 | helper `collect: read-gate exempt probe`, type `web-fetch`, sonnet, id `a3f0396afe4fd04ea` | returns title | returned "Example Domain" | pass |
| B5 | log lines (`.claude\logs\read-gate.jsonl`) | decisions match | all match, see below | pass |
| B6 | three open risks | see below | see below | n/a |

## Refusal texts, word for word

A1 (and A3/A4 with a different last clause, below):

> read gate: before any other work, read this document in full: C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\ORCHESTRATION.md (354 lines; not yet read: lines 1-354). In full means every line, in one Read or in several that together cover all of them; a Read that stops short does not open the gate. Only a Read of it is allowed until then; a call sent in the same message as that Read is refused too, so send the Read on its own. Why: CLAUDE.md "Read first" and docs\orchestration\ORCHESTRATION.md line 3.

A3 and A4: the same text with `(354 lines; not yet read: lines 41-354)`. B3 helper's first Glob: identical to A1 (lines 1-354), as the helper reported it.

## B1: merge-note §9 and §8a

| §9 item | Done? |
|---|---|
| 1 Shut | covered by A1 (a Glob instead of `Bash: ls`; same refusal) |
| 2 Slice | covered by A2 and A3 (limit 40 instead of 100; "lines 41-354" named) |
| 3 Open | covered by A4 and A5 |
| 4 Compaction | skipped: needs `/compact` in a long session; this run is not one |
| 5 Helper | done by B3 (refused, then passes after its own Read; log `"src":"derived"`, agent id). Not run: the brief variant that says only "run ls" |
| 6 Already-running orchestrator | skipped: not my session |
| 7 Fail open | skipped: renames the data file under `.claude\hooks`; the optional test run is B2 |
| 8 `--show` | run on this session's transcript: `covered [[1,355]]`, `unreadGaps []` |
| 9 Exempt helper | web-fetch part done by B4 (log `"why":"exempt agent type","agentType":"web-fetch"`, no deny, hand-back allowed). The `general-purpose` half is covered only in part: B3 was run with the `general-purpose` type on model haiku and was refused on its first call |
| 10 Risk 1 | done through B3 (see B6) |
| 11 Risk 2 | skipped: needs a `fork` helper, not asked for (no new experiments) |
| 12 Risk 3 | searched read-only, see B6 |

## B5: log lines (session `745eb711`)

| Call | Log line |
|---|---|
| A1 Glob | deny, agent null, src own, gaps [[1,354]] |
| A2 Read | allow, "read of a required document" |
| A3 Glob | deny, gaps [[41,354]] |
| A4 Read | allow, "read of a required document" |
| A4 Glob | deny, gaps [[41,354]] |
| A5 Glob | allow, "read in full" |
| B4 helper `a3f0396afe4fd04ea` WebFetch | allow, "exempt agent type", agentType web-fetch |
| B3 helper `a765951720e1d9424` Glob | deny, src derived, gaps [[1,354]] |
| B3 helper Read | allow, "read of a required document", src derived |
| B4 helper SubagentHandback | allow, "exempt agent type" |
| B3 helper Glob (2nd) | allow, "read in full", src derived |

Note: running the placed test file (B2) wrote many `allow` lines for other session ids (`d8b475e7`, `004c1e76`, ...) into the real log, interleaved with this session's lines; the test file's cases write to the live `.claude\logs\read-gate.jsonl`. Not a failure of the gate; a pollution of the log (the tester does not repair it).

## B6: the three open risks

1. **Helper whose own file is absent at its first call: settled for these two helpers.** B3's first call logged `"src":"derived","decision":"deny"`, not "helper transcript not found". One helper, one trial; the wording of "not found" never appeared.
2. **`fork` helper whose file starts with the parent's lines: not settled.** No `fork` helper ran (B3 was `general-purpose`, B4 `web-fetch`). Would settle it: one `fork` helper from a read session, then `node .claude\hooks\read-gate.mjs --show <its subagents file> helper`.
3. **Tool results dropped without a `compact_boundary` line: not settled.** The project transcripts hold 130 files; `clear_tool_uses` text occurs in 2 (`37c39381...`, `745eb711...` = this session) and `"subtype":"compact_boundary"` in neither. This session's hit is probably the text of merge-note §9 that I read, so it does not show an actual clearing; the other file was not inspected line by line. Would settle it: a transcript where a `context_management` entry really clears tool results (not just mentions the word), and whether a `compact_boundary` line sits beside it.

## Skipped, and why

§9 items 4, 6, 7, 11 (reasons above). Item 7 would rename a file under `.claude\`; the rest need a long session, another session, or a new experiment.

## Matrix and install record

Every step passed, so the rows of merge-note §8 were added to `docs\harness\ENFORCEMENT-MATRIX.md` (§0.1 row replaced, §3.R added) and `docs\harness\INSTALL-RECORD.md` (I-RG, I-RG-s), the status cell citing this file at 2026-12-05 13:53.

DONE 2026-12-05 13:53
