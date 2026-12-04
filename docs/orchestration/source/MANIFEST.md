# Orchestration source manifest

Date: 2026-12-05.

The files under `docs\orchestration\source\` are unmodified, byte-for-byte copies of the source files listed below. They must not be edited; adapted documents belong elsewhere.

- Copy method: `Copy-Item` (binary). Nothing was opened and written back as text.
- Hashes: `Get-FileHash -Algorithm SHA256`, computed twice (after the copy, and again in this manifest pass). Bytes: file length. Lines: count of LF bytes.
- MATCH requires equal SHA-256, equal byte size and equal line count. "Source vs scout" compares the source against the SHA-256 and byte size recorded in `docs\scout\orchestration-doc-sources.md`.
- Source branches at copy time: harness-engineering `bilal/build`; EMS_workshop1 `docs/orchestration-design-2026-10`.
- Result: 12 files copied for harness-engineering, 2 for ems-workshop-1. Copy vs source: 14 MATCH, 0 MISMATCH. Source vs scout: 14 MATCH, 0 MISMATCH.
- Glob check: `.claude\agents\lean-*.md` in harness-engineering matches 8 files; all are copied.

## Copied files

| # | Source (absolute) | Destination (absolute) | Bytes | Lines | SHA-256 of source | SHA-256 of copy | SHA-256 recorded by scout | Copy vs source | Source vs scout | Role |
|---|---|---|---:|---:|---|---|---|---|---|---|
| 1 | `C:\Users\User\Documents\projects\harness-engineering\harness-kit\ORCHESTRATION.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\harness-kit\ORCHESTRATION.md` | 12274 | 131 | 61703eb0b2e989fdd9f4b8aadea86b691c88b44a61f3795eed3f63ce3b21809c | 61703eb0b2e989fdd9f4b8aadea86b691c88b44a61f3795eed3f63ce3b21809c | 61703eb0b2e989fdd9f4b8aadea86b691c88b44a61f3795eed3f63ce3b21809c | MATCH | MATCH | canonical document |
| 2 | `C:\Users\User\Documents\projects\harness-engineering\harness-kit\RULES.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\harness-kit\RULES.md` | 5995 | 36 | c4bf763a244752006a906fd36814d98927d2114efe6c24b0e7d3c97767ca99c2 | c4bf763a244752006a906fd36814d98927d2114efe6c24b0e7d3c97767ca99c2 | c4bf763a244752006a906fd36814d98927d2114efe6c24b0e7d3c97767ca99c2 | MATCH | MATCH | companion listed as pulled in (scout 7.2) |
| 3 | `C:\Users\User\Documents\projects\harness-engineering\harness-kit\basis.json` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\harness-kit\basis.json` | 6600 | 110 | 52157e9ed1386d2e34c9f4d6ff603c5a953da24a3523f8f04c8ee3b32f43e829 | 52157e9ed1386d2e34c9f4d6ff603c5a953da24a3523f8f04c8ee3b32f43e829 | 52157e9ed1386d2e34c9f4d6ff603c5a953da24a3523f8f04c8ee3b32f43e829 | MATCH | MATCH | data the canonical doc names (basis records) |
| 4 | `C:\Users\User\Documents\projects\harness-engineering\research-tree\ORCHESTRATION.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\research-tree\ORCHESTRATION.md` | 59380 | 428 | acfa9a36a0df8d55b308f2fc2d96dd56fca379481eca72b58b05115ea7708a41 | acfa9a36a0df8d55b308f2fc2d96dd56fca379481eca72b58b05115ea7708a41 | acfa9a36a0df8d55b308f2fc2d96dd56fca379481eca72b58b05115ea7708a41 | MATCH | MATCH | build plan; canonical doc cites its section 13 |
| 5 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-analyse.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-analyse.md` | 402 | 8 | 6452d5b77de7d2b434ecb9a2a90d548c45b7c5f5ec1c17938ade2ef49e53598d | 6452d5b77de7d2b434ecb9a2a90d548c45b7c5f5ec1c17938ade2ef49e53598d | 6452d5b77de7d2b434ecb9a2a90d548c45b7c5f5ec1c17938ade2ef49e53598d | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 6 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-build.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-build.md` | 418 | 8 | 1c4e235f8faa864c9bd362de86adcfa645e2e978f583456cefea0ce960a86f9e | 1c4e235f8faa864c9bd362de86adcfa645e2e978f583456cefea0ce960a86f9e | 1c4e235f8faa864c9bd362de86adcfa645e2e978f583456cefea0ce960a86f9e | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 7 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-collect.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-collect.md` | 504 | 8 | 6bd377ca59810e104b23361ab35a7476c4bfcf63018553a9979227523e173782 | 6bd377ca59810e104b23361ab35a7476c4bfcf63018553a9979227523e173782 | 6bd377ca59810e104b23361ab35a7476c4bfcf63018553a9979227523e173782 | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 8 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-extract.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-extract.md` | 428 | 8 | 375eab485ef109e7a1b1e54d64afb9aa757de5372a6d9b4e852b4718888d2a20 | 375eab485ef109e7a1b1e54d64afb9aa757de5372a6d9b4e852b4718888d2a20 | 375eab485ef109e7a1b1e54d64afb9aa757de5372a6d9b4e852b4718888d2a20 | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 9 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-locate.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-locate.md` | 440 | 8 | 8ed530b75bb4858787eb2e022e9169a42fe84e615c44d0ba1b4fd6f80206fe56 | 8ed530b75bb4858787eb2e022e9169a42fe84e615c44d0ba1b4fd6f80206fe56 | 8ed530b75bb4858787eb2e022e9169a42fe84e615c44d0ba1b4fd6f80206fe56 | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 10 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-read.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-read.md` | 464 | 8 | 421efb09600a5265b98eb7d66d312e867855dc841a57beab00b327b9d164e7dd | 421efb09600a5265b98eb7d66d312e867855dc841a57beab00b327b9d164e7dd | 421efb09600a5265b98eb7d66d312e867855dc841a57beab00b327b9d164e7dd | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 11 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-refute.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-refute.md` | 442 | 8 | d3a2ba75fc6b5571767788fa5129799d0095368cfc7b353418462d4d9146b75e | d3a2ba75fc6b5571767788fa5129799d0095368cfc7b353418462d4d9146b75e | d3a2ba75fc6b5571767788fa5129799d0095368cfc7b353418462d4d9146b75e | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 12 | `C:\Users\User\Documents\projects\harness-engineering\.claude\agents\lean-run.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\harness-engineering\.claude\agents\lean-run.md` | 435 | 8 | 4cce2da4168a5b6959ddfba31b3347f68ea59c240a065f29843af1996fb74024 | 4cce2da4168a5b6959ddfba31b3347f68ea59c240a065f29843af1996fb74024 | 4cce2da4168a5b6959ddfba31b3347f68ea59c240a065f29843af1996fb74024 | MATCH | MATCH | helper agent definition (canonical doc cites lean-*.md) |
| 13 | `C:\Users\User\Documents\projects\EMS_workshop1\docs\ORCHESTRATION-DESIGN-2026-10.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\ems-workshop-1\docs\ORCHESTRATION-DESIGN-2026-10.md` | 81710 | 825 | 3b141affc5ca7ecd277df6c622ba5c63e5f5667fdcfc78b28bf3de640ab97c59 | 3b141affc5ca7ecd277df6c622ba5c63e5f5667fdcfc78b28bf3de640ab97c59 | 3b141affc5ca7ecd277df6c622ba5c63e5f5667fdcfc78b28bf3de640ab97c59 | MATCH | MATCH | canonical document |
| 14 | `C:\Users\User\Documents\projects\EMS_workshop1\docs\program\SHIP-PLAN-2026-11.md` | `C:\Users\User\OneDrive\Documents\My Driver\docs\orchestration\source\ems-workshop-1\docs\program\SHIP-PLAN-2026-11.md` | 358496 | 2354 | 99a5c6f87e92221b51000bc4e05647aa80c3e9798cedec7a7ef0c9d18160dc77 | 99a5c6f87e92221b51000bc4e05647aa80c3e9798cedec7a7ef0c9d18160dc77 | 99a5c6f87e92221b51000bc4e05647aa80c3e9798cedec7a7ef0c9d18160dc77 | MATCH | MATCH | operative amendments, sections 0 and 7 (whole file copied) |

## Not copied (excluded on purpose)

| Source file | Reason |
|---|---|
| `harness-engineering\.claude\hooks\tier-routes.json` | Enforcement data read by the tier hook; excluded under the rule on hooks, guards and settings. The canonical document names it as the source of its model table (its line 31). |
| `harness-engineering\.claude\settings.json`, `.claude\hooks\*` (hook scripts, `builds.json`, `design-skills.json`), `tools\check-*.mjs`, `tools\git-hooks\*` | Enforcement hooks, guards and settings. |
| `harness-engineering\CLAUDE.md` | Named several times by the canonical document (rules 2 and 5), but not in the scout's pulled-in list. Modified against HEAD. |
| `harness-engineering\handover\context-tree-build-2026-12-02\02-orchestration\ORCHESTRATION.md` and `...\06-kit-v1\harness-kit\ORCHESTRATION.md` | Stale snapshots (130 lines, lack one bullet). |
| `harness-engineering\docs\ORCHESTRATION-DESIGN-2026-10.md` | Byte-identical to the EMS design (same SHA-256); the EMS original is the copy made. |
| `harness-engineering\.claude\skills\fixflow-orchestration\*` | Copy of the EMS skill, a derived digest. |
| `EMS_workshop1\.claude\skills\fixflow-orchestration\SKILL.md` and its three `references\*.md` | Derived digest and reference copies; the scout marks them partly stale. |
| `EMS_workshop1\.claude\worktrees\*\.claude\skills\fixflow-orchestration\SKILL.md` (11 files) | Duplicates of the skill inside worktrees. |
| `EMS_workshop1\.claude\agents\fixflow-*.md` (12 files) | Agent definitions; the scout marks them informational only, not to be ported. |
| `EMS_workshop1\docs\program\*` other than `SHIP-PLAN-2026-11.md` | Reviews, gate records and run state, not the method. |

## Flags and ambiguities

1. `harness-kit\RULES.md` and `docs\program\SHIP-PLAN-2026-11.md` are copied because the scout report lists them as pulled in (its section 7.2). A search of the canonical texts finds no reference to RULES.md, and the EMS design does not name SHIP-PLAN-2026-11.md. Their inclusion follows the scout report, not the canonical text.
2. The excluded `tier-routes.json` is the file the canonical document cites for its model table. Without it, the copied document points to a table this import does not contain. Decision for the adapting session.
3. Scout conflict C8 (inside harness-engineering): the canonical prose says `analyse` runs on Opus; the working-tree `tier-routes.json` also allows Fable. Not resolved here.
4. The copies name paths that do not exist in My Driver, for example `library/lookup.sh` (harness-engineering) and `docs/program/...` and `docs/RUNBOOK-BACKUPS.md` (EMS). They are left as written.
5. No source was changed, and nothing was committed.

