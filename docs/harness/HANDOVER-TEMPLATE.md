# Hand-over template (the orchestrator fills it in)

Target file: `.harness\ORCHESTRATOR-STATE.md`. Write it with the **Write or Edit tool** (the recorder hook sees only those two tools; a write through a shell is not recorded, and the feed then refuses). Make the file complete, then stop writing: the last line must be the `DONE` line, copied from the clock, and no later edit may follow it without writing the file again to the end.

Rules for the file (design: `docs\harness\HANDOVER-FEED.md`; sources: RULES K3, K7, K17, in `docs\orchestration\source\harness-engineering\harness-kit\RULES.md`; ORCHESTRATION §5, §7):
- At most 6,000 characters (the feed refuses above 9,000; the docs cap an injection at 10,000).
- A pointer file: paths and ids, never copied file contents, never a summary of the orchestration document (only its path).
- Times and meter readings are copied from the clock or the reading, never estimated.

## Before the hand-over is written

1. **Set the session title** to the agreed title, and use that exact text in the `Orchestrator title:` line below. The orchestrator sets it with the desktop app's session-title tool, or the user renames the session. The feed identifies the orchestrator by this title, or else by the session id of the last recorded write. Without a title that matches, only the id key can work.
2. Reach a quiet point: no helper and no background command running.
3. Copy the time from the clock and the last usage reading; do not estimate either.

## Operating rule after the write (version 2 of the hook)

In the desktop app a clear starts a new session (source `startup`, no `session_title`), so the hook takes the first `startup` in this project folder, within 30 minutes of the last recorded hand-over write, as the cleared orchestrator (key `armed-write`). Therefore: **after writing the hand-over, the orchestrator starts no session and sends no message** until the user has cleared, and the user clears **within 30 minutes of the write**; otherwise the orchestrator writes the hand-over again (a new write re-arms it). A session that starts in the folder in between would be fed instead.

## The file (replace every `<...>`; keep the line labels)

```
# Orchestrator hand-over
Guard: this text is the orchestrator's hand-over. A session that was started with a brief is a helper and ignores it.
Orchestrator title: <the session title, exactly as set>
Session <first 8 characters of this session's id>, kind orchestrate
Cap <n> M tokens
Meter (copied): <the last usage reading as read, with the time it was read>

## Work in hand
<one or two lines: the task of the job now, and the phase>

## Sessions started
| name | local_ id | state | brief path |
|---|---|---|---|
| <name> | <local_...> | <idle / running / archived> | <path to its brief> |

## Files of record (paths only)
- <path>

## Open user decisions (ids only)
- <id, e.g. C18>

## Next step
<one concrete action, and who does it>

DONE <date time copied from the clock>
```

## What the resumed orchestrator does first

- The first line the feed shows names the file path, its write time and its SHA-256. If instead you see `HAND-OVER NOT LOADED: <reason>`, do not continue the orchestrator's work: tell the user and wait.
- In the desktop app a clear starts a new Claude Code session with a **new session id** and keeps the title (blind check F2), so the title key is the one that works: set the title first. The feed also acts on `startup`, and a session with no match is skipped silently. Version 1 of the hook is registered for every SessionStart source; a project `CLAUDE.md` section ("After a clear") is the second route if no hook output arrives: read this file in full.
- **If your session id changed after `/clear`**, your first write of the hand-over file updates the `Session <8>` line to the new id (window-ceiling finds the coordinator by that line). Your first write is the exception C10 allows.
- Read `docs\orchestration\ORCHESTRATION.md` in full again; this file points to it and does not repeat it.
- A second `/clear` with no new hand-over write is refused by the feed. Write a new hand-over (ending in a new `DONE` line) before every `/clear`.
- Never edit the hand-over file after it is fed and before the next full rewrite: the hash would no longer match the recorded write.
