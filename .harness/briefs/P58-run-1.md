# Brief P58-run-1: disk room for the emulator runs

Start line for the orchestrator: kind `run`, model **Haiku**, effort **low**. Title: `run: P58-run-1 disk room for the emulator runs`.

Deliverable: .harness/units/P58-run-1.md

token limit 1 M (expected about 0.5 M, basis hc1-0110)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Make room on C: so that emulator runs start with at least 20 GB free (PLAN §11 O1). Delete ONLY the folders that the orchestrator's start message names as confirmed; nothing else, even if it looks unused.

## Steps
1. Record C: free (`df -h /c` or `Get-PSDrive C`) and copy the reading.
2. For each confirmed folder: check that no process holds it (no running cargo/rustc/emulator/java with that path in `tasklist /v` or `Get-Process | Select Path`), then delete it; record its size before deletion if `du -sh` returns within 60 s, else "size not measured".
3. Record C: free after. If still under 20 GB, say so in the first line of the closing message with the figure.

## Done criteria
1. Deliverable lists each folder: deleted / skipped (why), and C: free before and after, copied.
2. Nothing outside the confirmed list touched. `DONE <clock time>` last line.
Skills: none. Helpers: none.
