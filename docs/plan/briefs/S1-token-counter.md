# Brief S1: token-counter (support session, not part of the 01-10 chain)

Start line for the orchestrator: kind `run`, model **Haiku**, effort **low**. Title: `run: token-counter`. The same brief serves the first run (write, prove, run) and every later re-run before a wave (run only; see section 6).

Deliverable: `C:\Users\User\OneDrive\Documents\My Driver\docs\harness\TOKEN-COUNT.md` (the table), produced by `C:\Users\User\OneDrive\Documents\My Driver\tools\count-tokens.mjs`.

**Talking to the user (the user's binding rule C19).** You never address the user:
- no question dialog (`AskUserQuestion`), and no next-step question or button aimed at the user;
- you never wait on the user.

If you are blocked or need a decision, end your turn with a closing message that begins `BLOCKED:`. Address it to the orchestrator and state exactly what you need. The orchestrator gets the answer from the user and sends it to you as a message. Every user decision you need is stated in this brief. The start message carries only the session list in section 3.

**User decisions settled on 2026-12-05** (they hold for you without any confirmation):
- C20: the user approved this counter ("Approve the counter"). That is the person's word for new code under RULES.md K18. It covers this one counting script and nothing else.
- C11: the job cap is 93 M tokens for sessions 01-10 together ("Raise to 93M", 2026-12-05; it was 77 M).
- C2: no session commits anything until the user says so.
- C3: `.claude\settings.json` is placed only by the orchestrator.

First run: token limit 2.6 M (expected about 1.4 M, basis hc1-0110: run helpers, median; limit from research-tree ORCHESTRATION.md §3). Re-run: token limit 0.5 M (expected about 0.15 M, basis hc1-0104: a fresh session's fixed load of 56-60 K plus one command). Your own spend counts against the 93 M cap (harness-kit ORCHESTRATION.md §3, "Price every step", t7-0602). When the orchestrator gives your own session id, count it as row `S1`.

## 1. Goal and context

You are a fresh session with no other context. `My Driver` (`C:\Users\User\OneDrive\Documents\My Driver`) is a Rust project whose setup runs as single-task Claude Code sessions under an orchestrator, with a job cap of 93 M tokens.

The orchestrator can see plan-window percentages but not tokens spent. The project's rule for counting is harness-kit ORCHESTRATION.md §3, line 67: "Count tokens as input + cache creation + cache read + output, once per message id, from the transcripts". The harness tools that count this way are not installed here.

Your one task: write a small counting script, prove it, and run it. It counts tokens spent per session from the Claude Code transcripts on this machine, writes one fixed table file, and puts the same table in your closing message. You never estimate: anything you cannot count, you say so.

## 2. Binding rules

1. One session, one task. No other new code: Node's standard library only, no packages, no installs.
2. Skills per role: load no skill under `.claude\skills\`.
3. Never estimate a number. A session or file you cannot count is listed as **not counted**, with the reason.
4. Read transcripts only; never modify, move or delete them.

## 3. Inputs

**The session list (the orchestrator supplies it in the start message).** One line per session, in this exact form:

```
<row name> <id> [<id> ...]
```

- `<row name>` is the setup session's number and name, for example `01 orch-doc-author`, `S1 token-counter` or `10 throwaway`.
- Each `<id>` is either a Claude Code session id, a UUID such as `21c30e0d-e00b-4cd2-a6b9-f609c2bf54ae`, or a desktop-app id of the form `local_<uuid>`.
- A row may carry several ids (for example, a session cleared with `/clear` or `clear_session` may continue under a new id); all are added to that row.
- Sessions that a setup session started itself (such as session 10's throwaway session and its child) need their own rows.

If the start message carries no list, end with `BLOCKED: token-counter needs the session list, one line per session: <row name> <id> [<id> ...]`.

**Where the transcripts are (locate and confirm; do not assume).** The planner saw this layout on 2026-12-05:
- main transcript: `C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\<session uuid>.jsonl`;
- helper (subagent) transcripts: `C:\Users\User\.claude\projects\C--Users-User-OneDrive-Documents-My-Driver\<session uuid>\subagents\agent-<id>.jsonl`.

The inventory's warning 3 (`docs\scout\harness-inventory.md` line 74) records the same layout and says a new app version may change it.

For each id:
1. Strip a `local_` prefix.
2. Look for `<uuid>.jsonl` in that folder.
3. If it is not there, search every folder under `C:\Users\User\.claude\projects\` for `<uuid>.jsonl`.

The script prints which file it used for each id. If the uuid is not found anywhere, the id is **not counted: transcript not found**. Report it so the orchestrator can supply the Claude Code session id instead. The `local_` id may not equal the transcript's uuid; do not guess a mapping.

**The line format (confirm before counting).** In the planner's sample:
- a counted line has `"type":"assistant"`, a `message.id` and `message.usage` with `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens` and `output_tokens`;
- the same `message.id` appears on several lines, one per content block, carrying the same usage: 12 assistant lines for 4 ids in the sample.

Before writing the script, check this on one real file with a short read. If the fields differ, end with `BLOCKED:` describing what you found.

## 4. The script (`tools\count-tokens.mjs`)

**Call:**
```
node tools\count-tokens.mjs --sessions <list file> --out docs\harness\TOKEN-COUNT.md --cap 93
```
The list file is the start message's list, saved by you as `tools\sessions.txt` and overwritten on each run.

**Counting rule** (harness-kit ORCHESTRATION.md §3):
- For every file of a session (the main transcript plus every `subagents\agent-*.jsonl`), take each line with `type` `assistant` and a `message.usage`.
- Count each `message.id` once per session, across all of that session's files. If an id appears in two files, count it once.
- tokens = `input_tokens + cache_creation_input_tokens + cache_read_input_tokens + output_tokens`. A missing field is 0 and is reported in the file's notes.
- Do not count other line types (for example `api-request`). Skip unparseable lines, but count them and report the number.

**Output** (`docs\harness\TOKEN-COUNT.md`, overwritten each run):
- first line: `Generated <date time copied from the clock>`;
- a table `| Row | Ids | Files counted | Tokens spent (M, 2 decimals) |`;
- a **Not counted** list, each item with its reason;
- the lines `Total counted: <n> M`, `Cap: 93 M`, `Remaining: <cap - total> M`;
- the line `Not counted rows are not in the total`.

**Tests** (`tools\count-tokens.test.mjs`) use small fixture files the test writes into a temporary folder, never real transcripts. They cover:
- duplicate ids counted once (also across two files);
- the four fields summed;
- a missing field counted as 0 and reported;
- a bad line skipped and counted;
- a missing transcript reported as not counted;
- `local_` prefix handling.

Run the tests in the background with a log, each call under 240 s.

## 5. Self-check against a transcript checked by hand (first run only)

Pick the smallest real transcript among the listed sessions' files that has between 2 and 10 distinct assistant message ids. Then:
1. List each id and its four numbers with a short read or `Select-String`.
2. Add them yourself in the record.
3. Compare with the script's figure for that file. Run the script on a one-line session list naming only that file's session, or use a `--file` mode if you add one.

They must be equal. If they differ, find out why before running on all sessions; if you cannot, end with `BLOCKED:`. Record the file path, the hand-made table and both totals in `docs\harness\TOKEN-COUNT-SELFCHECK.md`.

## 6. Re-runs (a later Haiku session with only this brief)

If `tools\count-tokens.mjs` and `docs\harness\TOKEN-COUNT-SELFCHECK.md` already exist:
1. Do not change the script.
2. Save the start message's list to `tools\sessions.txt`.
3. Run the command in section 4 once.
4. Report.

If the script fails, end with `BLOCKED:` and the error. Do not repair it in a re-run; a repair is a new task for the orchestrator to brief.

## 7. Where things live; git

- The script and test go in `C:\Users\User\OneDrive\Documents\My Driver\tools\` (not `.claude\`, whose writes may be refused to helper sessions). The table and self-check go in `docs\harness\`.
- They may be written before session 02's baseline commit exists. Never run `git add`, `git commit` or any git command that changes the index (C2). If session 02 later stages everything, these files may land in the baseline commit. That is harmless; the orchestrator should know, so say in your closing message which files you created.

## 8. Must not

- Never write anywhere except `tools\count-tokens.mjs`, `tools\count-tokens.test.mjs`, `tools\sessions.txt`, `docs\harness\TOKEN-COUNT.md` and `docs\harness\TOKEN-COUNT-SELFCHECK.md`.
- Never edit `.claude\`, `docs\plan\`, `docs\orchestration\`, or anything in `C:\Users\User\Documents\projects\` or `C:\Users\User\.claude\`.
- No helpers, no session starts, no installs, no git index changes. Shell calls under 240 s; no polling or `sleep`. Never name a file `report.md`.
- Never put prompt text or file contents from transcripts into any output: only ids, file paths and numbers.

## 9. Done criteria

- First run: tests pass, the self-check totals are equal, and the table file exists with its `Generated` line.
- Re-run: the table file was regenerated in this session.
- Every listed id is either counted or in **Not counted** with a reason.

## 10. Closing message

Under 2 K tokens. The first 400 characters:
- outcome (DONE / BLOCKED);
- `docs\harness\TOKEN-COUNT.md`;
- `Total counted <n> M of cap 93 M, remaining <n> M`;
- the count of rows not counted;
- any blocker.

Then the full table exactly as written to the file, the **Not counted** list, and (first run only) the self-check result and the files you created.
