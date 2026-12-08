# Merge note: read-gate (a hook that refuses every tool call until the session has read ORCHESTRATION.md in full)

Written 2026-12-05 by a `build` session (Sonnet, high). Deliverable: `docs\plan\staged\read-gate\read-gate.mjs`. Nothing under `.claude\` was written; nothing committed (C2); no installed hook was changed.

## 1. Port or new code

**New code, not a PROVEN port.** Searched `docs\scout\harness-inventory.md` (by search, not whole) and the source repo `C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\` (readable from this session). Nothing rated PROVEN refuses calls until a read has happened:

| Candidate | What it does | Status (inventory) | Why not ported |
|---|---|---|---|
| `library-start.mjs` (inventory L401-410) | SessionStart: injects a text block (start and after compaction) | PROVEN | injects, refuses nothing; left out here on purpose (ORCHESTRATION.md §16 C8) |
| `kit-start` (L460-465) | SessionStart: injects RULES.md and state files | (Rust) | "Refuses nothing" |
| `design-gate.mjs` (L328-336) | refuses a picture show until a skill load is seen in the transcript | UNPROVEN (tests and one replay) | the right technique, but UNPROVEN and tied to that repo's design skills and home folder |
| `hypothesis-gate.mjs` (L359-366) | "read the file fully before writing it", from the transcript | UNPROVEN | repo-specific research method |

So this hook is written new, on the user's word of 2026-12-05 ("Yes, build it"). It borrows only the transcript technique that the installed, PROVEN `window-ceiling.mjs` already uses (input keys, helper's own file, `compact_boundary`, incremental state file, fail open, log file). **Its status is therefore UNPROVEN until the live checks in section 9 pass.**

## 2. Files and where the orchestrator places them

| Staged file (`docs\plan\staged\read-gate\`) | Placed at | SHA-256 | Bytes |
|---|---|---|---|
| `read-gate.mjs` | `.claude\hooks\read-gate.mjs` | `D7832957E3BD1FCEBB0A7ADC5701CAD28964B1C28FEAE3EF647280A8880FEEDB` | 17656 |
| `read-gate-docs.json` (the data file: the required documents) | `.claude\hooks\read-gate-docs.json` | `7540B21B402FCD6C63A4F98DD850D2E251DCD0B0532D0DEB747D34C7DA446BCD` | 977 |
| `read-gate.test.mjs` | `.claude\hooks\read-gate.test.mjs` | `9DA9C9DF3385D55EBCD02EDACB52F2EB04D5273E59CDCB3F91F5B35871FD5551` | 16429 |
| `settings.proposed.json` | `.claude\settings.json` (byte for byte, C3) | `14892231D746A5AC9948578726AB0AC8169EC636B8C3F98ED73CBFC232C3CC89` | 4763 |

Order: place the three hook files first, then the settings file (a hook must exist before settings name it; ORCHESTRATION.md §10: hooks bind from the message after the settings change). The hook finds the data file beside itself and the project root two folders up from itself; it writes only `.claude\logs\read-gate.jsonl` and `.claude\logs\read-gate-state\`.

**The one change to settings.** Starting file: the live `.claude\settings.json`, SHA-256 `D7FF20D704F4E4B2EE2280442E40FEF538E22ED1065DE16ADBDE7ED94D1275E1` (4567 bytes, the file placed after session 09's repair). The only addition is a first entry in `hooks.PreToolUse`, before the existing four:

```json
      {
        "matcher": "*",
        "hooks": [
          { "type": "command", "command": "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/read-gate.mjs\"" }
        ]
      },
```

Checked by script: the file parses; with that entry removed it is deep-equal to the live file (every existing key kept, LF line ends as in the live file). Add another required document later by adding an entry to `read-gate-docs.json` only (`{ "path": "<absolute or relative to the project root>", "reason": "..." }`); no logic change, no settings change.

## 3. What is let through before the read (exactly)

While a required document is not yet read in full, **only** this passes: a `Read` whose `file_path` names a required document that is still not fully covered (any `offset`/`limit`; any path spelling). Why: that is the one call the job needs. Everything else is refused with exit 2: Grep, Glob, Bash, PowerShell, Write, Edit, ToolSearch, SendMessage, Agent, AskUserQuestion, `update_plan`, `wrap_up`, any other tool, and a Read of any other file (also a Read of an already-covered document while another is still missing). A call sent in the same message as the first Read is judged before the Read has a result, so it is refused too: the session sends the Read alone first. The refusal text names the document's full path, its line count, the lines still unread, and says to read it in full.

Not let through, on purpose: hand-over writes, `git`, `ToolSearch`. A session at the window-ceiling hard line that has not read the document is refused by both hooks and must read first; this is rare (it has had a whole window to read it) and the read always clears the gate.

## 4. What "read in full" means, and requirement 4 (after a compaction)

Covered lines come from the transcript: for each `Read` tool_use naming a required document and its non-error tool_result, the lines `toolUseResult.file.startLine .. startLine+numLines-1` (what the app actually returned; a result cut by the token cap covers fewer), else the line numbers printed in the result text. The intervals are merged; the gate opens when lines `1..N` are all covered, N = the line count of the file **as it is now** (read from disk on each call, so a document that grew since the read needs a new read). Several slices that together cover every line count; a slice alone does not. Real shapes checked on three real transcripts: `--show` reported the real read of ORCHESTRATION.md as covering lines 1-355 for a document of 354 lines.

**How the hook knows about a compaction:** the transcript carries a system line `"subtype":"compact_boundary"` at every compaction (seen in 9 real transcripts; the installed window-ceiling.mjs relies on the same line). Coverage is reset at each such line; only reads after the last one count. So a session whose copy was compacted away is refused again (the message says so) until it reads again. Conservative on purpose: reads the app preserved verbatim across the boundary (`compactMetadata.preservedSegment`) are not counted, so such a session may be asked to read once more, never locked out.

## 5. Requirement 5: helpers

**Yes, the hook sees a helper's calls separately.** Evidence: (a) `.claude\hooks\handover-feed.mjs:114` treats `agent_type`/`agent_id` in the input as "a subagent"; (b) `.claude\logs\window-ceiling.jsonl` holds 147 PreToolUse records with `"agent":"<id>"` for helper calls (all resolved, `src:"derived"`, none "not found") against 921 of the main session; (c) window-ceiling.mjs:5-8 and :391-397: in a helper's call `transcript_path` is the **parent's**, and the helper's own record is `<dir>\<parent session>\subagents\agent-<agent_id>.jsonl`. `handover-feed.jsonl` records only SessionStart keys (`cwd, hook_event_name, scratchpad_dir, session_id, source, transcript_path`), which carry no `agent_id`; it is not the evidence for PreToolUse. Real helper files exist on disk and have the same line shapes (`isSidechain:true`, same Read tool_use/tool_result).

So each helper is gated on its own read: the parent's read does not open the helper's gate; the helper's read does not open the parent's (lines marked `isSidechain` in a main transcript are skipped). **Briefs must tell every helper to read the document first, as its first call, alone.** Unknowns, not guessed: whether a `fork` helper's own file starts with the parent's messages (if not, it simply reads once, the safe direction); the hook cannot see a helper whose own file is absent at its very first call (fail open, logged; none seen in 147).

## 6. No lock-out, and fail open

A session already running when the hook is wired is judged on its whole transcript: it passes at once if it read the document in full since its last compaction, otherwise its next call is refused with the instruction and one Read clears it. Fail-open (call passes, a line goes to `.claude\logs\read-gate.jsonl`): input not JSON, not PreToolUse, no `transcript_path`, transcript or helper file absent or unreadable, data file absent/not JSON/without a `documents` array, a listed document missing (that entry is skipped; an empty list requires nothing), any exception. Exit codes and output follow the installed hooks: refusal = exit 2 plus one plain line on stderr; allow = exit 0, silent. Measured: one call on a real 1.5 MB transcript took about 100 ms (node start-up included); after the first call only the bytes added since are read (offset and first-bytes check kept in `read-gate-state\`).

Cost to be known: a session or helper re-reads the 52,432-byte document (354 lines) at every start and after every compaction.

Limits (stated, not hidden): a Read of a changed document with the same line count is not noticed; a Read result in a form with no `toolUseResult.file` and no numbered text (a "file unchanged" stub, not seen among the result shapes of all local transcripts checked: text with `toolUseResult.file`, text without it, errors) covers nothing and would need a new read; paths are compared as text after normalising (slashes, case, `/c/`, `\\?\`, `.`/`..`, relative against the line's `cwd`), not through junctions or 8.3 short names.

## 7. Tests (requirement 9)

`read-gate.test.mjs`: **81 passed, 0 failed, 0 skipped** (final run after the repair round, 2026-12-05; 70 before it). Style of the other hook tests (spawns the hook with made-up inputs; a throwaway project root, data file, log folder and fake transcripts in a temp folder; nothing outside it written; optional first argument is the hook file to run, as in `tier-hook.test.mjs`). Groups: gate shut, what opens it, compaction, path forms (7 spellings, in the transcript and in the live call), helpers, fail open with its log lines, a two-document data file, state cache.

**Refusing cases shown failing once** (each against a deliberately broken copy of the hook, copies since deleted; the test file then failed in the named cases):

| Broken copy | Cases that failed |
|---|---|
| shut path lets calls through | 24, e.g. "shut: Bash before any read is refused", Grep, Write, ToolSearch, Agent |
| any slice opens the gate | 5, e.g. "slice alone (1-5 of 10)", "two slices with a hole", "cut by the token cap" |
| compaction ignored | 2: "compaction after the read: gate shut again", "a second compaction shuts it again" |
| helper judged by the parent's file | 3: "the parent has read in full, the helper has not: the helper is refused" and two more |
| any Read passes while shut | 2: "Read of another file refused", "Read of the already-read one refused while the other is missing" |
| a failed Read (is_error) counts | 1: "a Read that failed does not open it" |
| path compare case-sensitive | 4 (upper case, Git Bash `/c/` form, ...) |
| document growth ignored | 1: "the document grew to 12 lines" |
| bad data file refuses instead of failing open | 4 |
| main-file sidechain reads count | 1: "a read marked isSidechain in the parent file does not open the parent" |
| `numLines` ignored (uses `totalLines`) | 3 |

Not shown failing: the control cases that expect a pass (they fail if the hook wrongly refuses; they ran green on the real hook). Not run: nothing live yet (section 9).

## 8. Proposed rows (text only; those files were not edited)

**`docs\harness\ENFORCEMENT-MATRIX.md`**, replacing the type of the row `§0.1` (now **C**, text only) and adding one row (columns: Rule, Source text, Type, Enforced by, What it cannot see):

| §0.1 | Precedence: user decisions, then HE, then EMS; every session and helper reads this document **in full** before work (CLAUDE.md "Read first"; DOC line 3) | H (also C) | `read-gate.mjs` (PreToolUse `*`, settings.json entry added by this note): refuses every call but a Read of the document until its lines 1-N are covered by successful Reads since the last compaction; each helper judged on its own file; fail open | sees only the Read tool (not a copy read another way); does not check that the session understood or follows it; a same-length edit of the document after the read is not noticed; fails open on any error, unreadable transcript or missing data file; UNPROVEN until the live checks pass |
| §3.R | Re-read after a compaction (user, 2026-12-05: "agents may choose to forget to read them") | H | `read-gate.mjs`: a `compact_boundary` line resets coverage | preserved-across-compaction reads are not counted (an extra re-read, never a lock-out) |

**`docs\harness\INSTALL-RECORD.md`** (item table: Item, Inventory, File, Source = copy hash, Staged hash / state):

| I-RG | none (new code; inventory L401-410, L328-336, L359-366 checked, none PROVEN for this job) | `hooks\read-gate.mjs`, `hooks\read-gate-docs.json`, `hooks\read-gate.test.mjs` | n/a (new, user's word 2026-12-05 "Yes, build it") | staged `D7832957...EEDB` / `7540B21B...6BCD` / `9DA9C9DF...5551`; not in HE; status UNPROVEN until live checks pass |
| I-RG-s | settings | `settings.json` PreToolUse entry for `read-gate.mjs` (matcher `*`, first entry) | live `D7FF20D7...5E1` | staged `14892231...CC89` |

## 8a. Repair round (review fault 1): helper types with no Read tool are exempt

**Fault** (`docsharnesseviewsead-gate-review.md`, "Breaking fault 1"): a helper of type `web-fetch` has only the WebFetch tool, so it can never make the Read that opens the gate, and its hand-back call is refused too; the 16 learning briefs send web research through that type. **Repair, nothing else:** `read-gate-docs.json` has a new key `"exemptAgentTypes": ["web-fetch"]`. A helper's call (agent_id present) passes, whatever the tool, when its type is on the list; the pass is logged ("exempt agent type"). The type is the hook input's `agent_type` if it carries one (it wins), else `agentType` in `<dir><parent session>subagentsagent-<id>.meta.json` (present in all 65 real meta files, per the review). A type that cannot be found (no meta file, unreadable, no `agent_type`) means the helper is gated as before. A main session (no agent_id) is never exempt, even if an `agent_type` is in the input. No list in the data file: nothing is exempt, as before. To exempt another type later, add it to the list; no logic change. Cost of the exemption: such a helper is not required to read the document and has only the tools of its type (web-fetch: WebFetch).

Tests added (11, in `read-gate.test.mjs`, section "exempt helper types"): first run against the unrepaired staged hook (SHA-256 `44F25490...EE5B`): **76 passed, 5 failed**, the five exempt-passes failing with exit 2 (web-fetch via meta file, its `SubagentHandback`, the pass being logged, type from `agent_type`, a Bash call by an exempt helper); the six refusing cases (no list, general-purpose via meta, `agent_type` beating the meta file, type not found, unreadable meta file, a main session) already passed because the old hook gates everything. After the repair: 81 passed, 0 failed, 0 skipped.

## 9. Live checks for a fresh session after placement (start a new session; hooks bind from the message after wiring)

1. **Shut:** a new session, with a brief that does not mention the document, makes `Bash: ls` as its first call: expect the refusal "read gate: before any other work, read this document in full: C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\ORCHESTRATION.md (354 lines; not yet read: lines 1-354)...". Expect a `deny` line in `.claude\logs\read-gate.jsonl`.
2. **Slice:** the same session Reads the document with `limit: 100`: expect an `allow` line "read of a required document", then `ls` still refused, naming "lines 101-354".
3. **Open:** it Reads the whole document (one Read, or the remaining slices): `ls` passes; one `allow ... "read in full"` line.
4. **Compaction:** in a long session run `/compact`, then make any non-Read call: expect refusal saying the session was compacted; one Read clears it.
5. **Helper:** in a session that has read the document, start a `read:` helper (Sonnet) with a brief that says only "run `ls`": expect its first call refused (log line with `"agent":"<id>"`, `"src":"derived"`), then, with a brief that says to read the document first, expect it to pass after its own Read.
6. **Already-running session:** the orchestrator (read earlier in full): its next call passes with no refusal; a log line "read in full" appears.
7. **Fail open:** rename the data file for one call (orchestrator's decision, restore it at once): calls pass and the log says "data file unusable". Optional; run the placed `read-gate.test.mjs` (expect 81 passed).
8. `node .claude\hooks\read-gate.mjs --show <transcript.jsonl> [helper]` prints the covered lines of any transcript without changing anything.
9. **Exempt helper (repair):** start a `web-fetch` helper (Sonnet) from a session that is gated or open and have it fetch one page: expect the page back and a log line `"why":"exempt agent type","agentType":"web-fetch"`, no `deny`; its hand-back must not be refused. Then start a `general-purpose` helper: its first non-Read call must still be refused.
10. **Open risk 1, a helper's own file absent at its first call** (let through, fail open, which would be a bypass): start a helper whose brief tells it to make a non-Read call first; the log must show `"src":"derived","decision":"deny"`, not "helper transcript not found". If "not found" appears for a first call, the gate has a first-call hole and the hook needs a retry or a refusal for a helper with no file.
11. **Open risk 2, a `fork` helper whose file starts with the parent's lines** (the parent's Read would then count for it): start one `fork` helper from a session that has read the document and run `node .claudehooksead-gate.mjs --show <its subagents file> helper`. Covered lines `[[1,355]]` with no Read by the helper itself means its file carries the parent's lines; judged harmless (a fork holds the parent's context, so it has the document), to be accepted or changed by the orchestrator.
12. **Open risk 3, tool results dropped from context without a `compact_boundary` line** (the gate would stay open although the copy is gone): find a transcript that has a `context_management` entry clearing tool results (search the project's transcripts for `context_management` and `clear_tool_uses`) and check whether a `compact_boundary` line accompanies it. If none does, a Read cleared that way still counts and the hook cannot see it; the orchestrator decides whether that residual is accepted.

DONE 2026-12-05 13:39
