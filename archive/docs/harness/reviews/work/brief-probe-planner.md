# Brief probe-planner (smoke-test helper, role: planner)

Start line: kind `test`, model **Haiku**. Description `test: probe planner`.

Deliverable: C:\Users\User\OneDrive\Documents\My Driver\docs\harness\reviews\work\probe-planner.md

token limit 1.5 M (expected about 0.5 M, basis RT §3 PROBE)

You never address the user; if blocked, end with a closing message beginning `BLOCKED:`.

## Goal
You are a planner. Read `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\ORCHESTRATION.md` as your role requires (CLAUDE.md "Read first": in full, never from a summary). It has 354 lines. Then write one line naming its last section heading to the Deliverable and stop.

## Skills
- Load: none. Load no skill under `.claude\skills\`.

## Must not touch
Anything except the Deliverable. No commit. Never name a file `report.md`.

## Done
The Deliverable has one line naming the last section heading, then `DONE <date time from the clock>`. Closing message under 100 words.
