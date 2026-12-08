Deliverable: prototype\owner-ui\CHECK.md
token limit 2.6 M (expected about 1.4 M, basis hc1-0110)

# Brief P45-check: owner-UI prototype, check

**Title:** `run: p45-check`. Kind run (judged), model Sonnet (`claude-sonnet-5-5`), effort medium. Helper of session P42b; you start no helpers.

**The user's words (they outrank this brief):** "I'm expecting that it will be done in this 5-hour usage limit." And ruling UR-A5: the prototype is a browser prototype at phone size, on stand-in data that copies the `md-ffi` names; nothing is installed; it proves structure and flow; the real app stays Kotlin and Swift.

**C19:** you never address the user and never wait on one. When blocked, end with a closing message that begins `BLOCKED:`, addressed to the orchestrator, saying exactly what you need.

## Start condition
You start only after the seven build pieces (shell, data, home, setup, day, money, household) have reported done. If any of their files is missing, end with `BLOCKED:` naming it.

## Goal
Check the finished prototype and report. You fix nothing.

## Files you own
Only `prototype\owner-ui\CHECK.md`. You edit no other file. You may read every file under `prototype\owner-ui/`.

## Read (by path and section)
- `docs\orchestration\ORCHESTRATION.md` in full first (a hook requires it).
- `docs\design\UI-PLAN.md` section B0, B1, B2, B3, B4 (B4.3 "Done for check" is your criterion).

## Done looks like (UI-PLAN B4.3 "Done for check")
- You open `prototype\owner-ui\index.html` in the built-in browser (the preview tools) at 360 x 780.
- You click every page in B2 in each of the five states, and in Urdu once.
- `CHECK.md` lists: pages reached per state, errors from the console, taps from home per feature against B2, and anything not clickable. You fix nothing. The done line `DONE <date time copied from the clock>` is written last.

## Rules
- No network, no package install, no build step. Loads no skills. No review sessions. No commit, no push, never switch branches. Shell calls under 240 s.

## Closing message
Under 2 K tokens. The first 400 characters: outcome (DONE / PARTIAL / BLOCKED), the output path, any blocker.
