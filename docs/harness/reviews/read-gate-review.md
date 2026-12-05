# Review: read-gate (staged, blind, refute)

PASS after repair (the original verdict was FAIL: 1 breaking fault; the fault is closed, see "Repair check")

Reviewer: `refute: read-gate`, Opus, high, one blind review (ORCHESTRATION.md §8). Read ORCHESTRATION.md in full first. No helpers used. Nothing placed under `.claude\`, no staged file edited, nothing committed. Started 2026-12-05 13:30:48 +05:00.

## Files read (SHA-256 checked before reading; all match the brief)

| File (`docs\plan\staged\read-gate\`) | SHA-256 |
|---|---|
| `read-gate.mjs` | 44F2549009C41D6250857071AB291DECF9F2BF5B5109A650C9AEA0619BB5EE5B |
| `read-gate-docs.json` | AC4F7E8F9CAD480A7B697E55E9FA3D41AF725F581A982788BF901F1CEB2C488D |
| `read-gate.test.mjs` | B849F08A531453D1DE0E847BE2223AEC6A9C100ED41AE4535C7D600D29EA68C8 |
| `settings.proposed.json` | 14892231D746A5AC9948578726AB0AC8169EC636B8C3F98ED73CBFC232C3CC89 |
| `merge-note.md` | 99C2CD4F3710D8D0386E4F6783DD6FD4CF0538306F33E2BAC809E44B8A78ACD6 |

Also read: live `.claude\settings.json` (D7FF20D7...75E1), `.claude\hooks\count-gate.mjs` (lines 50-189, 296-345), greps of `window-ceiling.mjs` and `creep-gate.mjs`, `.claude\logs\window-ceiling.jsonl`, real transcripts and helper meta files under `C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\` (read-only), `docs\plan\briefs\P21-learn-location-presence.md` lines 49 and 77 (by search).

## Breaking fault 1 — CONFIRMED: a `web-fetch` helper is refused for good (lock-out, requirement 6)

- **Input.** A helper of type `web-fetch`. Its only tool is WebFetch (agent listing: "web-fetch: ... (Tools: WebFetch)"); it has no Read. Two real ones exist in this project: `7581b9f8.../subagents/agent-a479246073fb9b855` and `f1a6946f.../subagents/agent-ad70c024d608314c4` (meta `"agentType":"web-fetch"`). Their tool calls were 10 and 12 WebFetch plus one `SubagentHandback` each, and nothing else.
- **What the hook did (run).** The staged hook was fed a PreToolUse input with each helper's real `agent_id`, the parent's real `transcript_path` and `tool_name: "WebFetch"` (READ_GATE_ROOT = project root, log in the scratchpad). Both runs gave **exit 2**, "read gate: before any other work, read this document in full: C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\ORCHESTRATION.md (354 lines; not yet read: lines 1-354)...", with log `"src":"derived","decision":"deny"`. The helper cannot make the one call that opens the gate, so every later call is refused the same way. That includes `SubagentHandback`, which passes through PreToolUse hooks: `window-ceiling.jsonl` holds 21 `"tool":"SubagentHandback"` records carrying `"agent"`.
- **Traced path.** `read-gate.mjs:255-260` judges the helper by its own file. `:265-266` finds no Read there, so `missing` is non-empty. `:273` lets only `rec.tool === 'Read'` through. `:280-282` refuses everything else with exit 2. Nothing in the hook or the data file exempts a helper that has no Read tool.
- **What the requirement says.** Requirement 6 says "No lock-out", and the brief's attack list includes a helper that cannot read the document. This is a planned path, not a corner case. All 16 learn briefs `P21`-`P36` direct web research through this helper, for example `P21-learn-location-presence.md:49`: "If WebFetch is not loaded, use the `web-fetch` helper type". The main sessions here have no WebFetch tool. Once the hook is placed, every learn session gets no web page back.
- **Smallest repair.**
  1. Add `"exemptAgentTypes": ["web-fetch"]` to `read-gate-docs.json`. This keeps it data, in line with requirement 3.
  2. In `hook()`, before the transcript is read, let the call through when the helper's type is in that list. Take the type from `j.agent_type` if the input carries it. Otherwise read `agentType` from `<dir(tp)>/<session>/subagents/agent-<agent_id>.meta.json`; that field is verified present in all 65 real meta files.
  3. Log the pass. On an unreadable meta file, fail open as the hook already does.
  4. Add one test: a helper of type `web-fetch` with a WebFetch call passes, and a `general-purpose` helper still gets exit 2. Show the test failing on the current hook.

## Checks run, with results

| Check | Result |
|---|---|
| Hashes of the 5 staged files | all match the brief |
| `node read-gate.test.mjs` (staged) | **70 passed, 0 failed**, exit 0, 3 s |
| Mutant: refusal exit 2 → 0 | 24 failed (refusing cases bite) |
| Mutant: `is_error` ignored (`:172` removed) | 1 failed |
| Mutant: compaction ignored (`:149` reset removed) | 2 failed |
| Mutant: main-file `isSidechain` filter removed (`:156`) | 1 failed |
| Hook on every real main transcript (45 files, cache off, log in scratchpad) | 0.7-10.1 MB, **50-77 ms** each. Opens only where the doc was read in full after the last boundary (incl. the orchestrator `6602ff4f` and this session `e383a1f9`). Sessions refused were checked by grep: 0 Reads of the doc, or Reads only of the similar-path source copies (`docs\orchestration\source\...\ORCHESTRATION.md`, correctly not counted: `21c30e0d`, `b2ef41a1`, `38a306ca`), or reads before a compaction (`5d7caf40`). No false refusal found. |
| 60 MB synthetic transcript (6 copies of a real 10 MB one), no cache | exit 2 in **246 ms**: far under any hook time allowance |
| Real Read result shape | `toolUseResult.file {numLines:355, startLine:1, totalLines:355}` for the doc: the hook counts 354 lines, so a full read covers it |
| "File unchanged" stub (would cover nothing and lock out a re-read after compaction) | 0 occurrences in all real transcripts. A second Read of an unchanged file in this session returned full numbered content. |
| A refused call's result (count-gate/creep-gate interplay) | a hook-refused Agent call is recorded `is_error: true` (`60d3f2d9`). count-gate `refusedStarts` (`count-gate.mjs:317-339`) and creep-gate (`s.err`, `creep-gate.mjs:244`) both discount such starts, so a read-gate refusal does not use up a count or a review slot. |
| Settings | `settings.proposed.json` minus its first PreToolUse entry is `deepStrictEqual` to the live file. LF in both, 4567 → 4763 bytes. Hooks in one event run in parallel, so first position cannot stop the installed hooks from running. |
| Helper input | `window-ceiling.jsonl`: 147 helper records, all `src:"derived"`, 0 "not found" (merge note §5 claim holds) |

## Merge-note claims checked

- 70/0 tests: holds.
- About 100 ms per call: holds (50-77 ms measured).
- Settings is the live file plus one entry: holds.
- 147 helper calls resolved: holds.
- "file unchanged" stub not seen: holds.
- "Only a Read passes": holds, and is the cause of fault 1.

## Open risks (UNVERIFIABLE here; what settles each)

1. **A helper's own file absent at its first call** is let through (fail open, `:262`), which would be a bypass. Settled by live check 5 of the merge note: the log must show `src:"derived"` deny, not "helper transcript not found".
2. **A `fork` helper's own file may start with the parent's lines**, in which case the parent's Read would count for it. Settled by one live fork helper: run `--show <its file> helper`. Arguably harmless, since a fork has the document in context.
3. **Context clearing without a `compact_boundary` line** (old tool results dropped from context) would leave the gate open although the copy is gone. Settled by finding such a transcript (a `context_management` entry that clears tool results) and checking that no boundary line accompanies it.

## Non-breaking remarks

- Every helper, including one that only answers and calls `SubagentHandback`, must first read the 52 KB document. That costs tokens per helper, not a lock-out.
- `/rewind` past the Read leaves the old Read lines in the file, so the gate stays open.
- 8.3 short paths and junctions are not normalised (stated in the note).
- `--show` run from the staged folder reports `"documents":[]` because ROOT is derived from the hook's folder. Once placed it is correct.
- The refusal text cites `docs\orchestration\ORCHESTRATION.md line 3` as a relative path; the full path is in the same message.

First pass DONE 2026-12-05 13:36:24 +05:00

## Repair check (diff since the reviewed version only; not a second review)

**Hashes now.** All match the orchestrator's message.

| File | SHA-256 |
|---|---|
| `read-gate.mjs` | D7832957E3BD1FCEBB0A7ADC5701CAD28964B1C28FEAE3EF647280A8880FEEDB |
| `read-gate-docs.json` | 7540B21B402FCD6C63A4F98DD850D2E251DCD0B0532D0DEB747D34C7DA446BCD |
| `read-gate.test.mjs` | 9DA9C9DF3385D55EBCD02EDACB52F2EB04D5273E59CDCB3F91F5B35871FD5551 |
| `settings.proposed.json` | 14892231D746A5AC9948578726AB0AC8169EC636B8C3F98ED73CBFC232C3CC89 (unchanged) |
| `merge-note.md` | 75B7EC31B4388A240CBBEE3671AD85AB94A2A72E9A756C2FB7684C804EA8E6A4 |

**Diff.** I rebuilt the reviewed hook from my scratchpad copy and confirmed it hashes to 44F2549009C4...EE5B. Compared with it, the repaired `read-gate.mjs` differs only at:
- lines 91-106: `loadDocs` returns `exempt`, and a new `helperType()` is added;
- line 264: destructures `exempt`;
- lines 269-272: the exemption check, which runs only when `rec.agent` is set.

Nothing else changed. The data file gained `"exemptAgentTypes": ["web-fetch"]` and a longer `note`.

**Fault 1 reproduction, on the real helper transcripts.** Both `web-fetch` helpers now pass:
- `7581b9f8.../agent-a479246073fb9b855`: WebFetch exit 0, SubagentHandback exit 0.
- `f1a6946f.../agent-ad70c024d608314c4`: WebFetch exit 0, SubagentHandback exit 0.

**Fault 1: CLOSED.**

**Nothing else opened (all runs as expected):**
- Real `general-purpose` helper `21c30e0d.../agent-a222243c01687f49c`: exit 2, both with and without `agent_type` in the input.
- Main session with `agent_type: "web-fetch"` and no `agent_id`: exit 2.
- Helper with no meta file and no `agent_type`: exit 2. Helper with a malformed meta file: exit 2.
- Helper whose `agentType` is `web-fetch-x`: exit 2. Helper whose `agentType` is `"Web-Fetch "`: exit 0 (matched after trimming and lower-casing).
- Exempt list missing, a string, a number, an object, `[null,3,{}]`, `[""]`, `["*"]` or `["  "]`, each with the real document:
  - the web-fetch helper, the general helper and an unread main session each give exit 2;
  - a main session that has read in full (this one) gives exit 0.
  
  So none of these forms exempts everyone, and none refuses a session that has read the document.

**Tests.**
- `node read-gate.test.mjs` on the staged hook: **81 passed, 0 failed**.
- The same test file against the reviewed (pre-repair) hook: 76 passed, 5 failed, all 5 of them the new exempt cases. The new tests bite.

**New remark, not breaking.**
- If the exempt list is missing or malformed, `web-fetch` helpers fall back to the pre-repair lock-out. Every other session is unaffected, and the staged data file is well-formed.
- An exempt type passes every tool, not only WebFetch. That is harmless for `web-fetch`, which has only WebFetch.

DONE 2026-12-05 13:40:51 +05:00
