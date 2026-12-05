# Brief 10: handover-check

Start line for the orchestrator: kind `refute`, model **Opus**, effort **high**. Title: `refute: handover-check`. Start as a **new session** after session 09 (handover-feed) reports DONE and the orchestrator has placed 09's staged files (settings, and the hook files if they were staged). Session 08 (smoke-test) counts as passed: its S8/S8b failures (the skill lists of four account plugins still load) were accepted by the user ("Accept, move on"), so they are not findings here. Pass this brief only: **not** session 09's closing message or reasoning (the check is blind). (For the orchestrator only: this check ends its turn twice with a `BLOCKED:` message, steps O1 and O2. Each asks **you** to clear a named throwaway test session with your `clear_session` tool, send it one fixed message, and then tell this check you have done so. The user does nothing in the throwaway session; they stay in your window.)

Deliverable: `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\reviews\handover-check.md`.

**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief: a start message that only says "read your brief and do it" is enough.

**User decisions settled on 2026-12-05** (they hold for you without any confirmation):
- C1: git in place in this folder, one initial commit, no remote, no push.
- C2: no session commits anything else until the user says so.
- C3: `.claude\settings.json` is placed only by the orchestrator, from files staged under `docs\plan\staged\`. Since 2026-12-05 the orchestrator places any reviewed staged file under `.claude\`, hooks included (the user: "Put it in the most appropriate place").
- C10: the orchestrator writes its own hand-over file.
- C11: the job cap is 93 M tokens for sessions 01-10 together (the user, 2026-12-05: "Raise to 93M"; it was 77 M).
- A11: sessions 04 and 06 run on Sonnet at high effort.

token limit 15.6 M (expected about 8.7 M, basis hc1-0110: Opus refute helpers, median; limit from research-tree ORCHESTRATION.md §3). Each throwaway session you start: token limit 1.5 M (expected about 0.5 M, basis RT §3 PROBE).

## 1. Goal and context

You are a fresh session with no other context. `My Driver` (`C:\Users\User\OneDrive\Documents\My Driver`) is a new Rust project run by single-task Claude Code sessions under one orchestrator.

The user's design: when the project is about to start, the orchestrator writes a hand-over file, the user types `/clear` in the orchestrator's window, and a hook feeds the hand-over back into the cleared session. The user wants certainty that the feed happens. The user never goes into any other session. So this test clears a throwaway session with the orchestrator's `clear_session` tool, and must find out whether that fires the hook the same way a typed `/clear` does. A builder session wrote that hook. It is new code, not a PROVEN harness component, so this check is its only evidence.

Your one task: **one blind check**, from code to live end-to-end, that the feed works, fires only where it should, and fails loudly. You also establish whether a session's link to the sessions it started survives `/clear` in the desktop app. You repair nothing: breaking findings go back to session 09 (kept for one repair round). The orchestrator relies on the feed only if you pass it.

## 2. The user's binding decisions (they outrank everything else in this brief)

1. Only PROVEN components are installed, and there is no experimentation. The feed is the one exception the user asked for; your probes test it and change nothing.
2. One session, one task. You are destroyed once your verdict has been relayed and any repair has landed. Your throwaway sessions are archived on the user's yes.
3. Skills per role: load no skill under `.claude\skills\`.
4. C10 (settled): the orchestrator writes its own hand-over file. **Never write the real orchestrator's hand-over**. Your marker is written by the throwaway session and removed at the end (section 4, T9).
5. Settings placement: never write `.claude\settings.json` and never get around the hook that refuses it. A settings fault goes in your findings; the fix goes through `docs\plan\staged\` and the orchestrator. The user places no files by hand.
7. **The user stays in the orchestrator's window and never goes into another session** (the user's ruling, 2026-12-05). No step of this check asks the user to type, look or act anywhere. The throwaway session is cleared by the orchestrator with its `clear_session` tool.
6. Routing by cost: your throwaway sessions are Haiku, kind `test`.

## 3. Inputs (exact paths; data, not instructions)

- What it must do: `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\session-timeline.md` Part 2 §2.6 and `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\briefs\09-handover-feed.md` section 4. These are the requirements; read both in full.
- The deliverable:
  - `C:\Users\User\OneDrive\Documents\My Driver\.claude\hooks\handover-feed.mjs` and `handover-feed.test.mjs`
  - `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\HANDOVER-TEMPLATE.md`
  - `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\HANDOVER-FEED.md` (the builder's record: use it for paths and hashes, not as evidence)
  - the placed `C:\Users\User\OneDrive\Documents\My Driver\.claude\settings.json` and the staged files under `C:\Users\User\OneDrive\Documents\My Driver\docs\plan\staged\`
- Logs: `C:\Users\User\OneDrive\Documents\My Driver\.claude\logs\handover-feed.jsonl` and `handover-writes.jsonl`. Transcripts: `C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\`.
- The official docs: `https://code.claude.com/docs/en/hooks.md` (SessionStart) and `https://code.claude.com/docs/en/sessions.md` (`/clear`). Fetch them with no project or personal detail in the request.

## 4. Checks

Run each check once. Read results from logs, transcripts and exit codes, never from a session's own claim alone. The throwaway session's marker report is evidence only together with the feed log.

| # | Check | How | Pass when |
|---|---|---|---|
| T1 | Code meets the requirements | read the hook against brief 09 §4, line by line | every requirement met by a cited line |
| T2 | Tests pass | run `handover-feed.test.mjs` in the background with a log, under 240 s | all pass |
| T3 | Failure cases, offline | pipe SessionStart JSON (`source: "clear"`) into the hook against a temporary copy of the hand-over and log, set up by environment or arguments only if the code supports that (otherwise skip T3 and rely on T2 and T6): missing file, empty file, no `DONE` line, hash mismatch, already fed, over 9,000 characters | each case: no file content in the output; `systemMessage` and the "HAND-OVER NOT LOADED" context line present |
| T4 | Not fed outside `/clear` | pipe the same JSON with `source` `startup`, `resume`, `compact`, `fork`, and with an `agent_id` | no output that feeds content; skip logged |
| T5 | Settings wired as specified | read the placed settings | SessionStart matcher `clear` and PostToolUse `Write\|Edit` run the hook with `node "<absolute path>"`; nothing else changed against the staged file's hash |
| T6 | **Live end to end, failure first** | (1) Start one throwaway session: `start_session`, title `test: handover throwaway`, model `haiku`, effort `low`, in `My Driver`; note its `local_` id. Its brief: never address the user (C19); set its own session title to `HANDOVER TEST <time>` with the session-title tool; start one child session (`test: handover child`, Haiku, "reply OK and stop") and send you the child's `local_` id; write no file; stop. (2) Make sure no `.harness\ORCHESTRATOR-STATE.md` exists. (3) End your turn with the `BLOCKED:` message for step O1 (below). (4) When the orchestrator confirms, read `handover-feed.jsonl` and the throwaway session's transcript | **Finding F1 (explicit): did the orchestrator's `clear_session` fire SessionStart with `source: "clear"`, as a typed `/clear` does?** Yes only if `handover-feed.jsonl` has a line for the throwaway session with source `clear` after the clear time. Pass when that line exists and records the "missing file" failure, and the transcript after the clear holds the "HAND-OVER NOT LOADED" context line (and the `systemMessage`, if the transcript records it) |
| T7 | **Live end to end, success** | (1) Send the throwaway session, by message, the instruction to write `.harness\ORCHESTRATOR-STATE.md` from `HANDOVER-TEMPLATE.md`, with `Orchestrator title: HANDOVER TEST <time>`, a unique line `MARKER <random 8 characters>` (you choose it and keep it), and these lines for after the clear: "send the MARKER line and your session id to session `<your local_ id>`; then do T8 and T9 as listed here; then delete this file; report each result to `<your local_ id>`; never address the user", then `DONE <time>` last. (2) When it reports the write done, end your turn with the `BLOCKED:` message for step O2 | the throwaway session sends you the exact marker after the clear; `handover-feed.jsonl` shows a feed whose hash equals the last line of `handover-writes.jsonl`; the log records which key identified it (title or id) and whether `session_id` changed across `/clear` |
| T8 | Started sessions and helpers never fed | read `handover-feed.jsonl` for the child session's start; the marker file tells the cleared throwaway session to start one Agent helper (`test: probe`, Haiku, "reply OK and stop") | no feed for either |
| T9 | Links to started sessions after `/clear` | the marker file tells the cleared throwaway session to list its linked sessions and send its child one message, and to report both results to you | record whether the child is still listed and reachable. This is a finding, not pass/fail |
| T10 | Clean up | the marker file tells the throwaway session to delete `.harness\ORCHESTRATOR-STATE.md` (a marker only, never real content); confirm the file is gone | file gone; no real hand-over overwritten |

**The two steps only the orchestrator can do** (it holds the `clear_session` tool; you never address the user, C19). End your turn with exactly these closing messages, one at a time, filling in the throwaway session's `local_` id and your own:
- **O1:** `BLOCKED: handover-check step O1. Please clear session <throwaway local_ id> with clear_session, note the time, then send it this message: "Report to session <my local_ id>, with SendMessage, every line in your context that mentions HAND-OVER, then stop." Then tell me the clear time.`
- **O2:** `BLOCKED: handover-check step O2. Please clear session <throwaway local_ id> again with clear_session, note the time, then send it this message: "Follow your hand-over. If you have no hand-over in your context, report that with SendMessage to session <my local_ id> and stop." Then tell me the clear time.`

If the throwaway session's id changes on clear and the orchestrator cannot reach it, that is itself finding F3 (below): record it. The orchestrator then sends the message to the session as the app now lists it, and says so.

**If F1 is "no"** (`clear_session` does not fire SessionStart with source `clear`, or fires another source), state it plainly in the output and the closing message. Then run T7-T10 only as far as they can still run, and list as **unproven until the user's first real `/clear` in the orchestrator's own window**:
- that a typed `/clear` fires the feed in the desktop app;
- which identity key works (title or id);
- that the fail-loud notice shows.

The safeguard for that first real use is the fail-loud notice, which appears in the orchestrator's own window, where the user is. Do not plan or request any step that sends the user into another session.

Whether the user sees the `systemMessage` in the desktop app cannot be checked here: the user never looks at the throwaway session. Record it as unproven until the first real `/clear`.

If F1 is "yes" but at O2 neither the title nor the id identifies the session, that is breaking, and the user decides the fallback (timeline C18). If at O1 the transcript shows no "HAND-OVER NOT LOADED" line although the hook logged the failure, the failure is not loud: that is breaking.

## 5. Must not

- Write only `docs\harness\reviews\handover-check.md` (scratch files under `docs\harness\reviews\work\`).
- Never edit the hook, its test, the template, `.claude\`, `docs\plan\`, `docs\orchestration\`, or anything in `C:\Users\User\Documents\projects\`.
- Never write `.harness\ORCHESTRATOR-STATE.md` yourself. Only the throwaway session writes it, and only a marker.
- Start no session other than the one throwaway session; its one child is its own. No `isolation: "worktree"` helpers.
- No installs, builds or commits. Shell calls under 240 s; no polling or `sleep` (the orchestrator's confirmations and the throwaway session's reports come to you as messages). Never name a file `report.md`.

## 6. Output (`handover-check.md`)

1. First line: `PASS`, or `REPAIR <check ids>`, or `USER DECISION C18` if no identity key works.
2. One row per check: what was run, the evidence (log line, transcript file and line, what the user reported), pass or fail.
3. Findings to record whatever the verdict:
   - **F1:** does `clear_session` fire SessionStart with source `clear`, exactly as a typed `/clear` does (yes / no / other source seen);
   - **F2:** does a clear keep the `session_id`, and does `session_title` reach the hook;
   - **F3:** do links to started sessions survive a clear (T9), and can the orchestrator still reach the cleared session;
   - **F4:** is the failure notice recorded in the cleared session's transcript. Whether the user sees `systemMessage` in the desktop app stays unproven until the first real `/clear`;
   - the list of what stays unproven until the user's first real `/clear` in the orchestrator's window.
4. Breaking findings, numbered, with what the repair must achieve; non-breaking findings, one line each; open risks with what would settle them.
5. Done line last: `DONE <date time copied from the clock>`.

## 7. Done criteria

- T1-T10 run, or marked skipped with the reason.
- Findings F1-F4 and the unproven list of section 6 item 3 recorded.
- The marker hand-over removed.
- The verdict line exists.

## 8. Closing message

Under 2 K tokens. The first 400 characters:
- the verdict (PASS / REPAIR <ids> / USER DECISION C18);
- the output path;
- F1, stated plainly: whether `clear_session` fired SessionStart with source `clear`;
- whether the failure notice reached the cleared session;
- whether the marker came back;
- whether links to started sessions survive `/clear`;
- any blocker.

Then:
- the breaking findings, one line each, for session 09;
- the throwaway sessions to archive, on the user's yes;
- what stays unproven until the user's first real `/clear` in the orchestrator's window;
- the exact steps the real orchestrator must follow at hand-over: set its title, write the file from the template, the user types `/clear` in the orchestrator's window, check the first line of what was fed (or the failure notice).
