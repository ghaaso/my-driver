# P40 h6: record index

Output: docs\orchestration\RECORD-INDEX.md (193 lines). Script: scratchpad p40h6\idx.mjs and gen.mjs (not in repo).

## Counts (117 distinct ids cited in 114 operative files)
- B (claim in basis.jsonl): 17 (the 18th basis id, t7-0111, is cited in no searched file)
- S (claim on a source-copy line): 58
- H (restated only in harness-inventory.md): 38
- N (no claim text anywhere): 4 (r57-0071, r57-0424, r57-9999: made-up ids in hook tests or the live check; r57-0107: cited at docs\harness\PARALLEL-AUDIT.md:88 as basis for autoCompactWindow, no claim)
- ORCHESTRATION.md cites 79 ids: B 17, S 50, H 12, N 0.

## Task 2 list (ORCHESTRATION relies on a figure stated nowhere in the repo)
Empty. Every figure is in ORCHESTRATION's own sentence or table. 12 ids there are class H (fp1-0003, hc1-0102, lf-0105, r57-0032, r57-0056, r57-0126, r58-0077, r58-0111, r58-0119, t7-0108, t8-0115, wk1-0001): the rule text is complete, the id adds no figure.

## Task 4 search (docs\scout\harness-inventory.md and rust-skills-evaluation.md)
Pattern: Users[\/]User\b, OneDrive[\/]Documents, AppData. Output: (none; grep exit 1). 12 lines of harness-inventory.md changed; rust-skills-evaluation.md had none and was not changed. Line count unchanged (1725).
Replacements: "REPO (C:\Users\...)" became "REPO (the harness-engineering repository on the planning PC; not in this repo)"; C:/Users/User/Documents/projects/harness-engineering became <REPO>; C:/Users/User/.claude and .fixflow-cache became <user home>/...

## Open points
1. Class S is mechanical: a source line citing the id counts, even when it lists several ids or only says a rule rests on the record. Claim text of basis records ends at 300 characters in the file.
2. harness-inventory.md still has HE machine paths that are not the user's profile: C:/rust-work/..., C:/model-build/repo (22 lines). Not in the brief's search patterns; left.
3. docs\architecture\**\work\ was included in the scan (brief excluded work only for product). Ids cited in only those files, if any, appear in the tables.
4. Scratchpad collision: another session's gen.mjs overwrote mine in the shared scratchpad folder, and I ran it by mistake three times (it printed md-c-ports 7 ... md-x-load 4 and rewrote .harness\build-plan\md-c-ports, md-c-wire, md-core-session, md-face-litert, md-ffi, md-mapbuild, md-push, md-store-sqlite, md-wire-codec, md-x-android-lib, md-x-load, md-x-size .json at about 21:13). The script printed the same counts each time, so it looks idempotent, but the owner of that script should re-check those 12 files.

DONE 2026-12-05 21:14 (shell clock)
