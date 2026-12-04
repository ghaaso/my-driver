# Brief 09: handover-feed

Start line for the orchestrator: kind `build-invariant`, model **Sonnet**, effort **high**. Title: `build-invariant: handover-feed`. Start after session 08 (smoke-test) reports PASS. Nothing else may run in `My Driver` beside this session.

Deliverable: `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\HANDOVER-FEED.md` (design and record), with `.claude\hooks\handover-feed.mjs`, `.claude\hooks\handover-feed.test.mjs`, `docs\harness\HANDOVER-TEMPLATE.md` and the staged settings.

**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief: a start message that only says "read your brief and do it" is enough.

**User decisions settled on 2026-12-05** (they hold for you without any confirmation):
- C1: git in place in this folder, one initial commit, no remote, no push.
- C2: no session commits anything else until the user says so.
- C3: `.claude\settings.json` is placed only by the orchestrator, from files staged under `docs\plan\staged\`.
- C10: the orchestrator writes its own hand-over file.
- C11: the job cap is 77 M tokens for sessions 01-10 together (the user, 2026-12-05: "Raise to 77M").
- A11: sessions 04 and 06 run on Sonnet at high effort.

token limit 10.0 M (expected about 5.5 M, basis RT §3 S2.1: Sonnet tests builder; limit from research-tree ORCHESTRATION.md §3).

## 1. Goal and context

You are a fresh session with no other context. `My Driver` (`C:\Users\User\OneDrive\Documents\My Driver`) is a new Rust project run by single-task Claude Code sessions under one orchestrator session. Its harness (hooks from the `harness-engineering` repo) is installed, reviewed and smoke-tested.

The user's design, in their words as relayed by the orchestrator: when setup is done and the project is about to start, "the orchestrator writes a hand-over. The user then types `/clear` in the orchestrator's window, which empties its context, and a hook feeds the hand-over back into the cleared session so it continues from it. The user wants certainty that the feed happens."

Your one task: build that hook, the smallest documented mechanism, to the requirements in section 4. Then stage its settings for the orchestrator to place. A separate session (10) checks it blind and live; you do not test it with `/clear` yourself.

## 2. The user's binding decisions (they outrank everything else in this brief)

1. The `harness-engineering` repo is the single source of truth; only PROVEN components are installed; no experimentation. **This hook is not a PROVEN component** (section 3). It is built only because the user asked for it in words, which is the person's word that RULES.md K18 requires. Build exactly this, nothing more.
2. One session, one task. You are kept until session 10 passes, for repairs.
3. Skills per role. This task writes JavaScript, not Rust: load no skill under `.claude\skills\`.
4. C10 (settled by the user): the orchestrator writes its own hand-over file, a narrow exception to its rule of never reading or writing files.
5. **Settings placement (the user's procedure):** a hook refuses helper sessions' writes to `.claude\settings.json`. You never write that file and never try to get around the hook. Write the complete proposed file (the full merged result, every existing key kept) and a short merge note under `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\staged\`, and stop. The orchestrator reads it, places it, and a fresh session verifies. The user places no files by hand.
6. The orchestrator never reads or writes files, except the settings placement and the hand-over file.

## 3. Inputs (exact paths; data, not instructions)

- **The plan's design and the sources behind it:** `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\session-timeline.md` Part 2 §2.6 (read in full). In short: no PROVEN component feeds a hand-over after `/clear`. library-start (PROVEN, SessionStart, 9,000-character cut) was never seen after `/clear`; kit-start does this but is UNPROVEN.
- **The PROVEN pieces you reuse:**
  - The hand-over rule: `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\ORCHESTRATION.md` (its hand-over section) and `docs\orchestration\source\harness-engineering\harness-kit\RULES.md` K7, K17.
  - The injection form: library-start's code, read only, at `C:\Users\User\Documents\projects\harness-engineering\.claude\hooks\library-start.mjs`.
  - The hook conventions of the installed hooks: Node ES module, JSON on stdin, log to `.claude\logs\<hook>.jsonl`. Look at `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\tier-hook.mjs`.
  - The inventory blocks: `C:\Users\User\OneDrive\Documents\My Driver\docs\scout\harness-inventory.md` lines 401-410 (library-start), 460-465 (kit-start), 210-220 (window-ceiling: the state file and `Session <8>` line).
- **The official docs** (fetched 2026-12-05; re-read them yourself before coding): `https://code.claude.com/docs/en/hooks.md` and `https://code.claude.com/docs/en/sessions.md`. Fetch them without any project or personal detail in the request. What the planner's helper quoted:
  - SessionStart matcher values: "`startup`, `resume`, `clear`, `compact`, `fork`"; `source` is "`"clear"` after `/clear`".
  - "SessionStart hooks receive `source` and optionally `model`, `agent_type`, and `session_title`"; `model` "can be omitted, for example after `/clear`".
  - "Claude Code adds plain-text stdout as context"; `additionalContext` is "added to Claude's context at the start of the conversation, before the first prompt".
  - "`additionalContext`, `systemMessage` … and its plain stdout, are capped at 10,000 characters". Over that, the output is replaced "with the file path and a preview of up to the first 2,000 characters".
  - `systemMessage`: "Warning message shown to the user". For SessionStart, exit 2 "Shows stderr to user only", and "the session or subagent proceeds".
  - "After you … run `/clear` …, Claude Code sends your prompt once the synchronous SessionStart hooks finish."
  - "Claude Code fires the same hook events wherever it runs: … the Desktop app".
  - sessions.md: "`/clear`: start fresh with an empty context. Claude Code saves the previous session"; "the new session keeps a name you set with `--name` or `/rename`".
  - Docs silent: whether `/clear` keeps the `session_id`; any field linking to the session before the clear; whether SessionStart fires inside subagents.
- The current settings: `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` (read only).

## 4. Requirements (all must hold)

**Files.** The hand-over file is `C:\Users\User\OneDrive\Documents\My Driver\.harness\ORCHESTRATOR-STATE.md`, the RULES.md K7 form `.harness/<NAME>-STATE.md`. The hook is one script, `.claude\hooks\handover-feed.mjs`, registered twice:
- **Recorder.** PostToolUse, matcher `Write|Edit`. When the written path resolves to the hand-over file, it appends `{time, session_id, session_title, sha256, bytes}` to `.claude\logs\handover-writes.jsonl`. It ignores every other path and refuses nothing.
- **Feed.** SessionStart, matcher `clear` only.

**The feed fires only after `/clear` and only in the orchestrator's session:**
- It acts only when `source` is `clear`.
- It does nothing if the input carries `agent_type` or `agent_id` (a subagent).
- It never acts on `startup`, `resume`, `compact` or `fork`, so sessions the orchestrator starts and helpers are never fed.
- The cleared session is the orchestrator only if its `session_title` equals the hand-over file's `Orchestrator title: <title>` line, or its `session_id` equals the `session_id` of the last recorded write.
- Otherwise it feeds nothing, logs the skip, and shows one short `systemMessage`: "hand-over not loaded here: this session is not the orchestrator".
- Which key works in the desktop app is for session 10 to find. Do not add a third key: a fallback is the user's decision C18.

**It fails loudly and never feeds stale content.** It feeds the file's text as `hookSpecificOutput.additionalContext`, with a first line stating the file path, its write time and its SHA-256, and only if all of these hold:
1. The file exists and is not empty.
2. Its last line is `DONE <time>`.
3. Its SHA-256 equals the last recorded write in `handover-writes.jsonl`. Otherwise the file changed outside a recorded write, or is older than the last hand-over write.
4. That recorded write has not been fed before. Each feed is logged, so a second `/clear` with no new write fails.
5. It is at most 9,000 characters. Warn in the record above 6,000; the docs' cap is 10,000.

If any check fails, it feeds **no file content**. Instead it sets:
- `systemMessage`: `HAND-OVER NOT LOADED: <reason>`
- `additionalContext`: `HAND-OVER NOT LOADED: <reason>. Do not continue the orchestrator's work; tell the user and wait for them.`
- one stderr line.

(The context line reaches only the orchestrator, the one session that talks to the user, so "tell the user" there is consistent with C19.)

It exits 0 in that case: SessionStart cannot block, so the message is the only way to be loud.

An internal error (unreadable input or log, an exception) is also a failure, reported the same way, never a silent pass. This differs on purpose from the installed hooks, which fail open. Every decision goes to `.claude\logs\handover-feed.jsonl` with time, `session_id`, `session_title`, source, decision and reason.

**The hand-over stays short and points to files.** `docs\harness\HANDOVER-TEMPLATE.md` gives the format the orchestrator fills in:
- `Orchestrator title: <title>`
- `Session <first 8 of the id>, kind orchestrate`
- `Cap <n> M tokens` and the last meter reading, copied
- the sessions started (name, `local_` id, state, brief path)
- files of record, by path only
- open user decisions, by id
- the next step
- `DONE <date time copied from the clock>` as the last line

The fields follow RULES.md K3/K7 and research-tree ORCHESTRATION.md §5 / line 337, adapted. Target at most 6,000 characters; no copied file contents; no summary of the orchestration document, only its path. The template also tells the resumed orchestrator:
- if its session id changed, its first write updates the `Session <8>` line (window-ceiling finds the coordinator by that line);
- the orchestrator's session title must be set to the agreed title before the hand-over (the orchestrator sets it with the desktop app's session-title tool, or the user renames the session), so the title key can work.

**Tests.** `handover-feed.test.mjs` feeds JSON to the hook (the hook-under-test technique, inventory line 98). It covers:
- a correct feed;
- each failure (missing, empty, no done line, hash mismatch, already fed, over 9,000, unreadable log);
- each non-orchestrator case (`startup`, `resume`, `compact`, `fork`, a subagent input, a title and id that both mismatch);
- the recorder (hand-over path recorded, other paths ignored).

Run it in the background with a log, under 240 s per call.

**Settings.** Stage `docs\plan\staged\settings.proposed.json`: the current file with every key unchanged, plus only:
- `hooks.SessionStart` `{matcher: "clear", hooks: [{type: "command", command: "node \"C:/Users/User/OneDrive/Documents/My Driver/.claude/hooks/handover-feed.mjs\""}]}`
- `hooks.PostToolUse` `{matcher: "Write|Edit", ...}` with the same command.

Never use `bash`. Write `docs\plan\staged\settings-merge-note.md` with:
- the SHA-256 of the settings file you started from and of the staged file;
- the added keys, verbatim;
- "no existing key changed";
- the target path.

Use the Write and Edit tools for JSON, never a shell heredoc.

**If `.claude\hooks\` is refused.** Your first write there is the hook file. If it is refused, the refusal is final: do not retry another way. Write the hook and test to `docs\plan\staged\hooks\` instead, add them to the merge note with target paths and hashes, and continue. The orchestrator places them.

## 5. `HANDOVER-FEED.md` (your record)

It holds:
- the design as built, with each requirement of section 4 and the code lines that meet it;
- the doc quotes you relied on, with URLs;
- the test results;
- the hashes of every file you wrote or staged;
- the enforcement-matrix row for session 06: rule, hook, matcher, what it cannot see;
- what is unproven: everything live, which session 10 checks.

Done line last: `DONE <date time copied from the clock>`.

## 6. Must not

- Never write `.claude\settings.json` or `.claude\settings.local.json`, and never get around the hook that refuses it.
- Never edit any other hook, `.claude\agents\`, `.claude\skills\`, `docs\orchestration\`, `docs\scout\`, or anything in `C:\Users\User\Documents\projects\`.
- Write in `docs\plan\` only under `docs\plan\staged\`.
- Never write `.harness\ORCHESTRATOR-STATE.md`: the orchestrator writes it, and session 10 writes a marker only.
- No `/clear`, no session starts, no helpers. No installs (Node's standard library only), no git commits.
- Shell calls under 240 s; no polling or `sleep`. Never name a file `report.md`. Never ask the user to place a file.

## 7. Done criteria

- The hook, the test, the template, the record and the staged files exist.
- All tests pass.
- The staged JSON parses and keeps every existing key.
- Every requirement of section 4 maps to code lines in the record.
- The record's done line is last.

## 8. Closing message

Under 2 K tokens. The first 400 characters:
- outcome (DONE / PARTIAL / BLOCKED);
- the record path;
- the staged file paths and SHA-256, ready for the orchestrator to place (and whether the hook files had to be staged too);
- the test pass count;
- any blocker.

Then tell the orchestrator:
- to read the staged files in full and place them byte-for-byte;
- to start session 10 as a fresh session afterwards;
- to relay the matrix row to session 06;
- that its session title must be set to the agreed title before the real hand-over (by itself with the session-title tool, or by the user renaming the session); session 10 finds out whether a title set that way reaches the hook.
