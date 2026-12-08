# Hand-over feed: design and record (session 09, build-invariant)

Written 2026-12-05 by session 09 (Sonnet, high). Brief: `archive\docs\plan\briefs\09-handover-feed.md`. Design source: `docs\plan\session-timeline.md` Part 2 §2.6. **This hook is not a PROVEN component**: it is built only because the user asked for it in words (RULES K18). Nothing in it has run live; session 10 checks it blind and live.

## 1. What was built, and where it is

| File | State |
|---|---|
| `.claude\hooks\handover-feed.mjs` (hook) | **Staged, not placed.** The app refused session 09's first write under `.claude\hooks\` ("This session only shares the folder, so it can't edit them"); the refusal was final and nothing was retried another way. Staged at `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.mjs`. |
| `.claude\hooks\handover-feed.test.mjs` (test) | Staged beside it. |
| `docs\harness\HANDOVER-TEMPLATE.md` | Written in place. |
| `archive\docs\plan\staged\settings.proposed.json` + `settings-merge-note.md` | Staged (session 03's merge note kept as `settings-merge-note.session03.md`). |
| `archive\docs\plan\staged\handover\PLACEMENT.md`, `settings.rollback.json` | Staged: manifest with order and rollback; the live settings as they were. |
| `docs\harness\HANDOVER-FEED.md` | This record. |

One Node ES module (standard library only), registered twice: PostToolUse `Write|Edit` (recorder) and SessionStart `clear` (feed). Root is derived from the script's own location (`..\..`), so a placed copy finds `.harness\ORCHESTRATOR-STATE.md` and `.claude\logs\`; the test copies the hook into a temporary project for the same reason.

## 2. Each requirement of section 4 and the code lines that meet it

Line numbers are in `handover-feed.mjs` as hashed in §6.

| Requirement (brief §4) | Code |
|---|---|
| Hand-over file is `.harness\ORCHESTRATOR-STATE.md`; logs `handover-writes.jsonl`, `handover-feed.jsonl` | L21-24 |
| Recorder: PostToolUse `Write\|Edit`; when the path resolves to the hand-over file, append `{time, session_id, session_title, sha256, bytes}`; ignore every other path; refuse nothing | `recorder` L73-93: tool check L74, path resolved (relative against `cwd`) L77-78, compared by normalised string and by real path L68-72 and L79, record L80-88 (exactly five keys, the hash is of the file's bytes), always exit 0 (a failed record goes to stderr and the feed log L89-93, never a block). Registered by the staged settings (matcher `Write\|Edit`) |
| Feed fires only for SessionStart `clear` | matcher `clear` in the staged settings; the code checks `source` itself, L104 |
| Acts only when `source` is `clear`; never on `startup`, `resume`, `compact`, `fork` | L104 (logs a skip, prints nothing) |
| Does nothing if the input carries `agent_type` or `agent_id` | L105 |
| Orchestrator = title key (`session_title` equals the file's `Orchestrator title:` line) or id key (`session_id` equals the last recorded write's); no third key | L113-117 (`byTitle`, `byId`; the title line is read from the file, L114-115) |
| Otherwise feeds nothing, logs the skip, shows one short `systemMessage` "hand-over not loaded here: this session is not the orchestrator" | L118-123, constant L27 |
| Feeds the file text as `hookSpecificOutput.additionalContext` with a first line stating path, write time and SHA-256 | L141 (header), L144-147 |
| Check 1: file exists and is not empty | L127-128 |
| Check 2: last line is `DONE <time>` | L129-130 (last non-empty line, `DONE` then at least one non-blank character) |
| Check 3: SHA-256 equals the last recorded write | L131-135 (no record at all: L133) |
| Check 4: that recorded write was not fed before (each feed is logged) | L136-137; the feed is logged **before** it is emitted, L143, so a log that cannot be written is a failure, not a feed |
| Check 5: at most 9,000 characters; warn in the record above 6,000 | L138 (hard stop), L140 and L143 (warning field in the record and in `systemMessage`); constants L25-26 |
| On any failed check: no file content; `systemMessage` `HAND-OVER NOT LOADED: <reason>`; `additionalContext` `HAND-OVER NOT LOADED: <reason>. Do not continue the orchestrator's work; tell the user and wait for them.`; one stderr line; exit 0 | `failLoud` L54-66 (stderr written once, L57; `process.exitCode = 0` in `emit` L51) |
| An internal error (unreadable input or log, an exception) is a failure, never a silent pass; differs on purpose from the installed hooks, which fail open | input: L152-158; exceptions inside the feed: L164 (`readJsonl` throws on an unreadable log or a line that is not JSON, L38-49); a log that cannot be written adds the reason to the same single stderr line, L55 |
| Every decision logged to `handover-feed.jsonl` with time, `session_id`, `session_title`, source, decision, reason | `rec` L98-103; skips L104-105, L119; not-loaded L55; fed L143 |
| Template: `docs\harness\HANDOVER-TEMPLATE.md` (fields, at most 6,000 characters, no copied contents, `Session <8>` line update, title set before the hand-over) | the template file |
| Tests: correct feed, each failure, each non-orchestrator case, the recorder | `handover-feed.test.mjs`, §4 |
| Settings staged: exact two entries, no `bash`, JSON by Write/Edit, SHA-256 of both files in the merge note | `archive\docs\plan\staged\settings.proposed.json`, `settings-merge-note.md` |

### Choices the brief left open (all within "build exactly this, nothing more")

1. **A success `systemMessage`** ("hand-over loaded from ... N characters, SHA-256 ..., written ...") is shown after a good feed. The brief asks for certainty that the feed happens; this shows the user that it did, and carries the over-6,000 warning. It adds no behaviour beyond a visible line. Remove it if unwanted.
2. **Non-orchestrator skips are silent for `startup`/`resume`/`compact`/`fork` and for subagents**, and show the one-line notice only for a `clear` whose two keys both mismatch, as the brief says. A `clear` that reaches identification with a missing file and no recorded write is therefore also told only "not the orchestrator" (nothing identifies it). The reason is in the log line.
3. **Unreadable stdin** cannot tell which event it was, so it is reported with the SessionStart output form (`systemMessage` + `additionalContext` + stderr). If it ever happened on a PostToolUse call the app may reject the JSON; that is still loud, which is the intent.
4. **A line in either log that is not JSON** makes every feed fail until the log is repaired (strict, on purpose: a corrupted record of what was fed or written must not be guessed around).
5. **A recorded write is identified by its `time` plus the file's SHA-256.** Writing identical text again creates a new record and can be fed once more.
6. The title comparison trims the input title and the file's title line, and is otherwise exact (case-sensitive).
7. The hook text follows the brief's wording for the loud failure ("Do not continue ... tell the user and wait"). The docs advise factual statements over imperatives in `additionalContext` (hooks.md, around the `<system-reminder>` paragraph: "Text framed as out-of-band system commands can trigger Claude's prompt-injection defenses"). Whether the orchestrator obeys or surfaces that line is part of what session 10 sees.

## 3. Documentation relied on (fetched 2026-12-05 09:35 by this session with no project detail in the request; re-read before coding)

From `https://code.claude.com/docs/en/hooks.md`:
- SessionStart matchers: "`startup` New session; `resume` `--resume`, `--continue`, or `/resume`; `clear` `/clear`; `compact` Auto or manual compaction; `fork` A new session forked from an existing one".
- "In addition to the common input fields, SessionStart hooks receive `source` and optionally `model`, `agent_type`, and `session_title`." `source`: "`"clear"` after `/clear`". `model`: "It can be omitted, for example after `/clear`". `agent_type`: "The agent name, present when you start Claude Code with `claude --agent <name>`". `session_title`: "The session's custom title, present when one is set, for example with `--name`, `/rename`, a hook's `sessionTitle` output ... A session you haven't named can still have a generated title. That title isn't a custom title and doesn't appear in `session_title`."
- "After you start a terminal session or run `/clear` in one, Claude Code sends your prompt once the synchronous SessionStart hooks finish, so Claude has their context."
- "`hookSpecificOutput.additionalContext` adds context for Claude ... No blocking or decision control" (the SessionStart row of the decision-control table).
- "Claude Code adds plain-text stdout as context"; additionalContext appears "at the start of the conversation, before the first prompt".
- "A hook's `additionalContext`, `systemMessage`, and `initialUserMessage` strings, and its plain stdout, are capped at 10,000 characters ... Claude Code measures each string on its own ... Over the limit ... saves the output to a file in the session directory. It replaces the output with the file path and a preview of up to the first 2,000 characters. The 10,000-character cap has no setting or environment variable to raise it." and "Claude Code doesn't ask Claude to read the file, so keep anything Claude must always see within the cap."
- Exit code 2 on SessionStart: "Shows stderr to user only"; "If a `SessionStart`, ... hook exits with code 2, the session or subagent proceeds."
- "Hooks from settings files ... also run inside subagents. When a subagent calls a tool, tool events such as `PreToolUse` and `PostToolUse` fire the same configured hooks as in the main conversation, and the input carries the `agent_id` and `agent_type` common input fields" (so a subagent's Write of the hand-over path would also reach the recorder, with its own `session_id`; the recorder does not filter on `agent_id`).
- PostToolUse input carries `tool_input` ("the arguments sent to the tool") and `tool_response`; UserPromptSubmit also receives `session_title`. **PostToolUse is not documented to carry `session_title`**, so the recorder's `session_title` is `null` unless the app sends it; the id key does not depend on it.

From `https://code.claude.com/docs/en/sessions.md`:
- "`/clear`: start fresh with an empty context. Claude Code saves the previous session ... With no argument, the new session keeps a name you set with `--name` or `/rename`, but not an AI-generated session title. To name the session you're leaving instead, pass the name, as in `/clear release-prep`; the new session then starts unnamed". **A typed `/clear <name>` therefore leaves the new session unnamed and breaks the title key**; the user should type plain `/clear`. This goes into the closing message.

Docs silent (unchanged from the brief): whether `/clear` keeps `session_id`; any field linking the cleared session to the earlier one; whether SessionStart fires inside subagents.

## 4. Test results

`node handover-feed.test.mjs` (staged folder, run in the background with a log, about 15 s): **52 passed, 0 failed, exit 0.** Log: `test1.log` in the session's scratch folder on the original PC (scratch, not a project file, not in this repo).

Covered: correct feed by title+id, title alone, id alone (two forms), 6,500 and exactly 6,000 and exactly 9,000 characters, a CRLF file; failures: missing, empty, whitespace-only, no DONE line, `DONE` without a time, DONE not last, hash mismatch, no recorded write, file newer than the last record, already fed (then fed again after a new write; same text written again; failing again after), 9,001 characters, feed log unreadable (directory), writes log unreadable (directory), a non-JSON line in each log, unreadable and empty input; not the orchestrator: `startup`, `resume`, `compact`, `fork`, missing source, a subagent by `agent_id` and by `agent_type`, title and id both mismatching, no title and another id, a stranger with no file and no record, a helper that neither wrote nor is titled, another event name; recorder: Write, Edit, relative path, forward slashes and different case (Windows), other paths (four forms), other tools on the hand-over path, a record that cannot be read, a writes log that cannot be written, a missing title recorded as null. Every failure case checks: exit 0, `systemMessage` starts `HAND-OVER NOT LOADED: `, `additionalContext` ends with the tell-the-user sentence, no file content in the output, exactly one stderr line, and a `not-loaded` log line.

**The checks were shown failing** (ORCHESTRATION §8): eight mutated copies of the hook, each run through the same test file (scratch script `mutate.mjs` and log `mutants.log` in the session's scratch folder on the original PC; not in this repo): no hash check (2 tests fail), no already-fed check (2), no subagent check (2), feeds any source (5), no DONE check (3), no size limit (1), unreadable input passes silently (2), no identity check (4). All eight were caught.

Not tested here: any real app behaviour (see §7).

## 5. Enforcement-matrix row for session 06

| Rule | Hook | Matcher | What it cannot see |
|---|---|---|---|
| C10: after the user's `/clear` in the orchestrator's window, the hand-over file is fed back, only if complete, fresh, unfed and under 9,000 characters; otherwise the failure is loud (K7, K17; user decision 2026-12-05) | `handover-feed.mjs` (recorder: PostToolUse; feed: SessionStart), logs `handover-writes.jsonl` and `handover-feed.jsonl` | PostToolUse `Write\|Edit`; SessionStart `clear` | A hand-over written through Bash or PowerShell (not recorded, so the feed refuses); who typed `/clear`; whether `systemMessage` is visible to the user in the desktop app; whether the orchestrator acts on the "tell the user" line; a SessionStart that never fires, or fires with a `session_id` or `session_title` that matches neither key (then it refuses, or, if it never fires at all, nothing at all is shown); the content of the hand-over (only its shape: DONE line, hash, size); a write by a subagent to the same path (recorded under the subagent's `session_id`, which would hide the orchestrator's id key until the title key is used); any `/clear <name>` (leaves the new session unnamed, so only the id key can work). Not PROVEN: never run live. |

## 6. Hashes (SHA-256, taken 2026-12-05 09:39)

| File | SHA-256 | Bytes |
|---|---|---|
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` | `C2F8D234B3DCDE793D84A33F0051A825C4839D9A1F4EA8D25FBD911BBC1356B5` | 9976 |
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `FBA2BFEB63B4326CAC83FB71958BDF22765B231296E9366BD92B32F13FEFD547` | 18400 |
| `docs\harness\HANDOVER-TEMPLATE.md` | `5B4FB07D2FF4BC33EA20801C9E8C2F5C9E9B9AE94152583808FA3A52656F3BE8` | 3067 |
| `archive\docs\plan\staged\settings.proposed.json` (staged for `.claude\settings.json`) | `E175FD809556E4CD617DCDA740614AF76817DB5D8A8DAFFE1E9FA6347E320E55` | 4571 |
| `.claude\settings.json` (live; the file I started from; not written by me) | `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF` | 4103 |
| `archive\docs\plan\staged\handover\settings.rollback.json` (copy of the live file) | `79DC73B5D29DBD6192AA94B63368DB2E70596EB2A926AA0EC0D6F19D58C3FFDF` | 4103 |
| `archive\docs\plan\staged\settings-merge-note.md` | `E24FDF6F5B4819FF40334079C8A3F1910179B4069CAD3ECDF6F6A54C40E63AA4` | 1959 |
| `archive\docs\plan\staged\settings-merge-note.session03.md` (session 03's note, unchanged) | `721B41685B30C72FA508D52F12C35F2D8F744AF8C750CE5BC3FA85E4B1F4C815` | 2022 |
| `archive\docs\plan\staged\handover\PLACEMENT.md` | `6621246987A618D13341C9108BEE9661293DA87063A8E167DEE3F0C36A8F8E29` | 2844 |

The staged settings were checked by script: valid JSON; top-level keys unchanged; with `hooks.SessionStart` and `hooks.PostToolUse` removed it is deep-equal to the live file.

Files read besides the brief's list: the staged `settings-merge-note.md` and `settings.proposed.json` of session 03 (to preserve the note and to confirm that the staged settings equalled the live ones before I changed them), `.claude\hooks\tier-hook.test.mjs` lines 1-60 (test conventions), and the docs in §3 (fetched copies in the scratchpad). Not touched: any other hook, `.claude\agents\`, `.claude\skills\`, `docs\orchestration\`, `docs\scout\`, the HE and EMS repositories (not in this repo), `.harness\` (it does not exist yet). No helper, no session start, no `/clear`, no commit, no install, no skill loaded.

## 7. What is unproven (session 10 checks it live)

Everything live. Specifically:
1. That SessionStart with source `clear` fires in the desktop app for the orchestrator's `/clear` (and for the throwaway session's `clear_session`, finding F1 in timeline §2.6).
2. Which key works: whether `session_title` reaches the hook after the title is set with the app's session-title tool or a rename, and whether `/clear` keeps `session_id`. No third key was added (C18 is the user's).
3. That the user sees the `systemMessage`, and that `additionalContext` reaches the cleared orchestrator before its first prompt.
4. That the PostToolUse recorder fires for the orchestrator's Write and Edit of `.harness\ORCHESTRATOR-STATE.md` and records the expected path form (the app's `file_path`), and that PostToolUse carries `session_id` (and whether it carries `session_title`).
5. That the app accepts the hook's JSON and that exit 0 with a stderr line is shown or at least harmless.
6. How the orchestrator reacts to the "tell the user and wait" line and to the file text.
7. Whether the window-ceiling hook lets the orchestrator's hand-over Write through when the window is past its line (not changed here; the existing hand-over exceptions are unchanged).

## 8. Repair round (version 1, after the blind check REPAIR T6)

Sections 1-7 describe version 0, which was placed and checked live. Where §8 disagrees, §8 holds. Source: `archive\docs\harness\reviews\handover-check.md` and the orchestrator's rulings 1-7 for the user's requirement that the hand-over comes back "with surety". The line "never acts on `startup`" in brief 09 §4 was the planner's wording and is lifted by ruling 2. The repaired files are **staged, not placed** (the app refuses writes under `.claude\`); `archive\docs\plan\staged\handover\PLACEMENT.md` is the manifest.

### 8.1 What the check found, and what version 1 does about it

| Finding | Version 1 |
|---|---|
| F1: in the desktop app a clear starts a NEW Claude Code session; the hook under matcher `clear` never ran (2 of 2) | Ruling 1: the SessionStart entry has matcher `*` (every source). The hook logs every SessionStart line with `source` and `input_keys` (the sorted names of the keys in the input, never values; test checks no value leaks) so the next live run shows what the app really sends (settles R2). Evidence from older session transcripts kept in the original PC's user-level Claude folder (history; not in this repo): the SessionStart attachments recorded there are `SessionStart:startup` 208, `SessionStart:compact` 54, `SessionStart:resume` 37, and **none `SessionStart:clear`** (counted with grep on `hookName":"SessionStart:`), consistent with F1: after a desktop clear the app most likely fires `startup`. |
| Ruling 2: feed on `clear` OR `startup`, never `resume`/`compact`/`fork`, never with `agent_type`/`agent_id` | `feed()` L108-111 (`clear`, `startup`; other sources are a silent logged skip; subagents likewise) |
| F2: `session_id` changes across a clear, so the id key cannot identify the orchestrator after a desktop clear | The id key stays (it costs nothing and holds if an app keeps the id), but the **title key is the working one**: the template already says to set the title first. |
| Ruling 3: a third key from the new transcript's `derived-from ... "via":"clear"` line naming the last recorded writer | **Left out.** What the transcripts show: a clear-derived session's transcript has `derived-from` as its line 1 or 2 (`b9ce8e4f`, `56a3b2c1`), with `{"id": <previous session>, "via":"clear"}`, and in sessions where a SessionStart hook did run, the `derived-from` line stands before the hook's own attachment (line 1 against line 4 in `fbc1b653`, `adc047fe`, `89d4645c`; line 571 against 590 for a compaction). But the hook's own attachment is written after the hook exits, so this order does not show that the line exists when the hook starts and reads `transcript_path`; and no hook ever ran in a cleared session, so no run shows the line available then. The ruling allows the key only if that can be shown; it cannot. Settle with the next live run: the new `input_keys` plus a hook that could read the line (session 10 may add it only if the user decides). |
| B1: with no file and no record, a cleared session got only the quiet notice | `feed()` L124-141: on `clear`, if no key matches, only a title present in the input AND in the file that differs gives the quiet notice (a stranger). Anything else means no key could be checked (no file, no title line, no `session_title` in the input, no record): **loud** `HAND-OVER NOT LOADED: this session cannot be matched to the hand-over (<reasons>)`, with the context line, logged `not-loaded`. This also covers an input with no `session_title`, which the check's repair text did not name: a desktop session whose input lacks a title is not declared a stranger. |
| Ruling 4, `startup` | L126: no key matches, silent logged skip (every helper session starts this way). A key matches: the same checks, failures loud with the context line (the context line goes only to a session a key matched), **except "already fed", a silent logged skip** (L157). On `clear` "already fed" stays loud (L158). An exception before a startup was identified is reported with a `systemMessage` only (no context line), so no helper is told to stop (L189). |
| N1: unreadable input produced SessionStart-shaped output for any event | L178: `failLoud(..., false)`: `systemMessage` and the one stderr line only, no `hookSpecificOutput`. |
| Ruling 6: a second route that needs no hook | `archive\docs\plan\staged\handover\CLAUDE.md`: the live `CLAUDE.md` (`F1CF671C...79AD`) plus one section, "After a clear", 68 words; `diff` shows only the added lines. |
| Template | `HANDOVER-TEMPLATE.md` notes that a desktop clear gives a new session id and keeps the title, and that the `CLAUDE.md` section is the second route. |

Open and unchanged: a single clear could possibly fire both `clear` and `startup`. The first feed wins; the second would find "already fed": silent on `startup`, loud on `clear` (a false alarm after a good feed, visible in the log). Whether this happens is shown by the logs of the next live run. The id of a session after a typed `/clear` is shown by `input_keys` plus `session_id` in the log.

### 8.2 Tests (version 1)

`node handover-feed.test.mjs`: **75 passed, 0 failed**, exit 0 (log in the scratchpad, `logs\test2.log`; run in the background). The test rewrite was done by a Sonnet `build` helper to the requirement list in the orchestrator's ruling 7; I read the cases and ran the file and the broken copies myself. New or changed: startup (stranger, no file, by title, by id, second startup silent, clear after a startup feed loud, matched failure loud, matched with an unreadable feed log loud with context, stranger with an unreadable writes log: `systemMessage` only); B1 (three loud cases; quiet notice kept for a title that differs on both sides); unreadable and empty input (no `hookSpecificOutput`); `input_keys` (skip line, fed line, no values); source loop `resume`, `compact`, `fork`, missing source, subagent with `startup`.

**Broken copies still caught:** 15 mutants of the version 1 hook, each run through the same tests, all failing at least one test (log `logs\mutants2.log`, script `mutate.mjs` in the scratchpad): no hash check (2 failing tests), no already-fed check (3), startup "already fed" made loud (1), no subagent check (4), feeds `resume` (9), `startup` not fed (12), startup stranger made loud (2), the B1 quiet notice restored (3), no DONE check (4), no size limit (1), unreadable input with a context line (2), no identity check (9), no `input_keys` (2), values logged in `input_keys` (3), a startup error before identification with a context line (1).

### 8.3 Identity keys that exist now

Two: the title key (input `session_title` equals the file's `Orchestrator title:` line) and the id key (input `session_id` equals the last recorded write's). The id key is not expected to work after a desktop clear (F2). No third key (§8.1).

### 8.4 Hashes after the repair (SHA-256, taken 2026-12-05 10:05)

| File | SHA-256 | Bytes |
|---|---|---|
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` (version 1) | `3CD2997DAC70181552F5D22F1436C667269DAD52406E975A8335CBF9D871CBBE` | 12949 |
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `C06486B3BDA23817F7ACC498FA3A7C29551CDA981318E6B89E03D6294A307C85` | 26610 |
| `archive\docs\plan\staged\settings.proposed.json` (SessionStart matcher `*`) | `D7FF20D704F4E4B2EE2280442E40FEF538E22ED1065DE16ADBDE7ED94D1275E1` | 4567 |
| `archive\docs\plan\staged\handover\CLAUDE.md` (live plus "After a clear") | `E09C357F35B363A0930BA7A35DC18BAE0C424C13E3DB2322EF2BAC8DC7463238` | 4273 |
| `archive\docs\plan\staged\settings-merge-note.md` | `1A5B7F940ED17288C856FC4ED0BA27541D8A985C715B45F500D5E1715849B672` | 1771 |
| `archive\docs\plan\staged\handover\PLACEMENT.md` | `42D1BF86618F824C4FA20DACEB18FF15F966178523841139970E96A09DE8A960` | 3816 |
| `docs\harness\HANDOVER-TEMPLATE.md` | `2E790F79B41BAE7E647A9053A8F4A4A68E15B4F47BC7D8C71FB49103672E047C` | 3522 |
| Version 0 originals, kept in `archive\docs\plan\staged\handover\rollback\` | hook `C2F8D234...56B5`, test `FBA2BFEB...D547`, settings `E175FD80...0E55`, round-one PLACEMENT `66212469...8E29` | |

Live files at the start of the round matched the orchestrator's figures: hook `C2F8D234...`, test `FBA2BFEB...`, settings `E175FD80...`, `CLAUDE.md` `F1CF671C...`.

### 8.5 Matrix row (replaces §5)

| Rule | Hook | Matcher | What it cannot see |
|---|---|---|---|
| C10: after the user's `/clear` in the orchestrator's window, the hand-over file is fed back, only if complete, fresh, unfed and under 9,000 characters; otherwise loud; the same text is in project `CLAUDE.md` ("After a clear") as a second route | `handover-feed.mjs` v1 (recorder: PostToolUse; feed: SessionStart), logs `handover-writes.jsonl`, `handover-feed.jsonl` (with `input_keys`) | PostToolUse `Write\|Edit`; SessionStart `*` (acts on `clear` and `startup` only) | A hand-over written through Bash or PowerShell (not recorded, so the feed refuses); whether the app fires SessionStart at all for a desktop clear, and with which source; whether `session_title` reaches the input (then only the id key remains, which a new session id breaks, and the feed is loud on `clear` but silent on `startup`); whether `systemMessage` is visible to the user; whether the orchestrator acts on the "tell the user" line or on the `CLAUDE.md` section; the content of the hand-over (only DONE line, hash, size); a subagent's write to the same path; a double fire of `clear` and `startup` (second reported loud on `clear`). Not PROVEN: nothing has run live. |

### 8.6 What session 10 should re-run

Everything in §7, plus: (a) the first SessionStart line in `handover-feed.jsonl` of a cleared session: its `source` and `input_keys` (does `session_title` appear?); (b) a clear with the hand-over written and the title set: fed or loud; (c) a clear with no hand-over file: the loud failure now (B1); (d) a second clear with no new write; (e) a helper session started after the feed: silent skip on `startup`; (f) the `CLAUDE.md` section: that a cleared orchestrator with no fed context reads the file.

## 9. Second repair (version 2): the armed-write key

Sections 1-8 stand; where §9 disagrees, §9 holds. Source: the re-check of version 1 (`archive\docs\harness\reviews\handover-check.md`, "Re-check of version 1") and the orchestrator's ruling for the user ("with surety"); the brief's "no third key" line (C18) is lifted for exactly this key. The files are **staged, not placed**; manifest `archive\docs\plan\staged\handover\PLACEMENT.md`.

### 9.1 What the re-check measured

A desktop clear starts a new session with source `startup` (4 of 4), never `clear`. The SessionStart and PostToolUse inputs have only `cwd`, `hook_event_name`, `scratchpad_dir`, `session_id`, `source`, `transcript_path` (no `session_title`). The session id changes on every clear; the transcript's `derived-from` line is written after the hook runs. The recorder works live. So neither the title key nor the id key can match after a clear, and version 1 skipped silently.

### 9.2 What version 2 does

New key `armed-write`, in `feed()` (`handover-feed.mjs` L127-146, `matched_by` at L164, constants L36-37):
- only on source `startup`, only with no `agent_type`/`agent_id` (L110-111 return first), and only when neither the title nor the id key matched;
- the write is **armed** when the last line of `handover-writes.jsonl` has no `fed` line in `handover-feed.jsonl` (same `write_time` and SHA-256), its `time` is less than `ARMED_MINUTES` = 30 minutes before now (and not more than a minute in the future), and the input's `cwd` is the project root (the recorder's path comparison, `samePath`);
- then `matched_by: "armed-write"`, `armed_age_s` is logged, checks 1-5 run unchanged: all pass, one feed logged `fed`; any failure is loud with the context line (the session is identified);
- not armed (none recorded, already fed, no readable time, older than 30 minutes, a different cwd): silent logged skip, and the reason text names which one (`no armed write: <why>`). The `clear` branch, the title and id keys and everything else of version 1 are unchanged; the key never applies to `clear`, `resume`, `compact` or `fork`.
- The hook has no clock input (no env variable, no field in the input).

**The risk this key carries, stated plainly.** Within 30 minutes of a hand-over write, the first `startup` in the project folder is taken as the orchestrator, whoever it is: a helper session, or a session the user opens in that folder, would be fed the hand-over instead, and would use up the single feed. That is why the template now carries the operating rule: after writing the hand-over the orchestrator starts no session and sends no message until the user has cleared, and the user clears within 30 minutes of the write, or the orchestrator writes it again. A session started by the app with an `agent_id` is excluded, but nothing else distinguishes a helper session from the cleared orchestrator in the input. A matching helper whose checks fail would also be told "HAND-OVER NOT LOADED ... Do not continue the orchestrator's work; tell the user" (a conflict with C19 that the ruling accepts).

### 9.3 Template

`HANDOVER-TEMPLATE.md` (SHA-256 `3DBDF0BB5EF3BBA16EED3FBCA12E803EBF816C351056A861B2C54472274A8C3E`, 4288 bytes): the file block starts with `Guard: this text is the orchestrator's hand-over. A session that was started with a brief is a helper and ignores it.`; a new section "Operating rule after the write" states the 30-minute rule above.

### 9.4 Tests

`node handover-feed.test.mjs`: **105 passed, 0 failed**, exit 0 (log `logs\test3.log` in the scratchpad; the 30 new check lines were written by a Sonnet `build` helper to my case list, and I ran the file and the mutants myself). New cases: armed and fresh fed (`matched_by` armed-write); a 29-minute-old write fed; a 31-minute-old write silent skip; already fed (first startup feeds, the second is a silent skip); a different cwd and no cwd silent skips; armed without a DONE line loud; armed with a hash mismatch loud; a subagent input (`agent_id`, `agent_type`) with an armed write skipped; no recorded write silent skip; `clear` with an armed-looking input is the loud B1 failure and is not fed; `resume`, `compact`, `fork` with an armed write skipped; the title key and the id key still win when they match. **Times do not use the clock the hook reads**: the hook has no clock input, so the old writes are written with a `time` computed as 29 or 31 minutes before the test runs, a full minute either side of the line.

**Broken copies for the new branch are caught** (mutation script in the scratchpad, log `logs\mutants3.log`): armed key forced off (8 tests fail), age check removed (2), already-fed check removed (1), cwd check removed (6), key allowed on `clear` (8), key allowed on every source (15). All earlier mutants are still caught (the "no identity check" mutant's pattern no longer exists after the edit, and its effect is covered by the other identity mutants).

### 9.5 Hashes (SHA-256, taken 2026-12-05 10:18)

| File | SHA-256 | Bytes |
|---|---|---|
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.mjs` (version 2) | `E29AFC3E755E2B4F6806B7FF66C012FA8BF82AE2C5AAF1364F67B5F9322E7139` | 14933 |
| `archive\docs\plan\staged\handover\.claude\hooks\handover-feed.test.mjs` | `3F38507DAB122E9D2076B86DBE1FE5A19DACC8F78A5954FD0352EEA078608E0A` | 33567 |
| `docs\harness\HANDOVER-TEMPLATE.md` | `3DBDF0BB5EF3BBA16EED3FBCA12E803EBF816C351056A861B2C54472274A8C3E` | 4288 |
| Live at the start of this round (matched the orchestrator's figures) | hook `3CD2997D...1CBBE`, test `C06486B3...7C85`, settings `D7FF20D7...75E1` (unchanged, none staged) | |
| Version 1 copies for rollback, `rollback\` | `handover-feed.v1.mjs` `3CD2997D...1CBBE`, `handover-feed.test.v1.mjs` `C06486B3...7C85`, `PLACEMENT.v1.md` `42D1BF86...A960` | |

### 9.6 Identity keys that exist now

Three: title, session id, and `armed-write` (startup only). In the desktop app only `armed-write` can match.

### 9.7 Matrix row addendum (adds to §8.5)

Cannot see: whether a helper or user-opened session starts in the folder within 30 minutes of a hand-over write (it would be fed in the orchestrator's place; only the operating rule prevents it); a double fire of `clear` and `startup`; a typed `/clear` that behaves differently from `clear_session` (every measurement so far is from `clear_session`); whether the user sees `systemMessage`.

### 9.8 What the check should re-run

(a) Write a marker hand-over (Write tool), then within 30 minutes `clear_session`: the first startup line in `handover-feed.jsonl` should have `matched_by: "armed-write"`, `decision: "fed"`, and the cleared session should hold the text; (b) a second clear with no new write: silent skip, reason "already fed"; (c) a hand-over written more than 30 minutes before the clear: silent skip naming the age; (d) a helper started after the feed: no feed; (e) a session started in the folder after the write and before the user's clear is fed instead: confirm this and the operating rule; (f) a typed `/clear` in a real window, when the user does it.

DONE 2026-12-05 10:18:32 PST
