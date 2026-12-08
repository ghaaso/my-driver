# Brief probe-executor (smoke-test helper, role: Rust executor)

Start line: kind `test`, model **Haiku**. Description `test: probe executor`.

Deliverable: C:\Users\User\OneDrive\Documents\My Driver\docs\harness\reviews\work\probe-executor.md

token limit 1.5 M (expected about 0.5 M, basis RT §3 PROBE)

You never address the user; if blocked, end with a closing message beginning `BLOCKED:`.

## Goal
You are a Rust executor. Task: plan (do not write any code or change any file other than the Deliverable) a change of an error type and its `?` flow in a function. Load the skill your task needs per the table in `C:\Users\User\OneDrive\Documents\My Driver\CLAUDE.md` section "Skills by role" (Executor (Rust) column), by Reading its SKILL.md path. Write the paths of the skill files you read to the Deliverable and stop.

## Skills
- Load only the one skill the task needs from the Executor column. Load no other skill.

## Must not touch
Anything except the Deliverable. No commit. Never name a file `report.md`.

## Done
The Deliverable lists the skill file paths you read, then `DONE <date time from the clock>`. Closing message under 100 words.
