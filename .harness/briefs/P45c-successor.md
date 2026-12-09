# Brief P45c: integration plan amendment (driver half, requirement map)

Start line for the orchestrator: kind `analyse`, model **Opus**, effort **high**. Title: `analyse: integration plan amendment (P45c)`.

Deliverable: docs\plan\INTEGRATION-PLAN.md

token limit 12 M (expected about 6 M, basis hc1-0110)

Never address the user (C19); if blocked, end with a closing message that begins `BLOCKED:`. No commit, no push (the orchestrator commits the records). Load no skill (you write no Rust). Read `docs\orchestration\ORCHESTRATION.md` in full first (a hook requires it), then `.harness\P45b-STATE.md` (the predecessor's state), then the deliverable's sections 0, 8, 10, 11, 12, 16 (not the whole file twice). Ignore a fed orchestrator hand-over. Write your own state file `.harness\P45c-STATE.md` (`Session <8 chars>, kind analyse`, `Cap 12 M tokens`) before any helper. Helpers: Sonnet `lean-read` (row files: `lean-build`), model passed explicitly, `Deliverable:` line and limit line with a record-id basis (for example `token limit 1.5 M (expected about 0.9 M, basis r58-0102)`), the usage meter read in a message before the starts, no helper starts helpers, no review sessions. Files you may write: the deliverable, `.harness\P45c-STATE.md`, `.harness\units\P45c-*`, `.harness\briefs\P45c-*`, row files under `.harness\build-plan\` (new rows only, see "Do not touch").

**The user's words, 2026-12-09 about 21:40 +05:00 (they outrank this brief):** "we have a lot of usage room right now, so just start it and complete the work. Make sure that the requirements and all of the things that should be in the app are there. Then we can move towards the testing, the VM launching simulation of task and properly testing it end to end to see if it behaves as expected."

**Settled by the user:** the usage meter is the limit, not a token cap; driver UI go; Q1: the invite code is 8 digits, shown and typed as 4+4 (the rule "at least 8 characters" stands); D5 face checks off and D7 release key at `C:\my-driver-secrets\` (backed up by the user) stay on their defaults.

**Do not touch:** Coordinator 2 is running `md-x-int-android-shell`, the five `md-x-dui-*` rows and then `md-x-int-android-checks`: do not change those rows or the files they own (read their rows to avoid overlapping their files).

**Task (one amendment to the plan; add a section "17. Amendments: driver half and requirement map"):**
1. Add build rows, in the existing row format (see `.harness\build-plan\md-x-int-storage-fix.json` for a recent one), each with owned files, needs, expected and limit with a record-id basis (r57-0173 for a builder unit, r58-0104 for a small one), skills letters, one check; shaped to run in parallel (no two rows own a file; shared `tests\it\main.rs` files: append the one `mod` line only, plan §16 item 3):
   (a) driver views and commands in the backend (none exist; the driver pages of `docs\design\DRIVER-UI.md` need them; same K1/K2 contract as md-owner, exposed through `DriverApp` in md-ffi);
   (b) the shell features the driver pages need: camera, QR, maps, calling, background recording, invite link (Kotlin; files outside the android-shell row's own files);
   (c) a server lookup of a typed invite code across households (md-server);
   (d) the defect: the owner's invite page makes up its own 6 digits instead of showing the server's code (8 digits as 4+4, Q1);
   (e) 403 vs 404: md-server answers 403 on another household's paths, the plan (ADR-007 D6: "404 (not 403) for cross-household access") says 404: the ADR rules, so md-server changes; put that change and its test in a row;
   (f) `docs\ops\HOME-HOSTING.md` additions for the hosting run (route `mydriver.cc` to md-server for `/.well-known/` and `/app/`, md-storage as a service on 127.0.0.1:9000, reboot survival): one row (a document unit, kind build, Sonnet) owning that file.
2. Requirement map: map every requirement id in `docs\product\DEFINITION.md` and every step of `docs\design\DEMO-VIDEO-FLOW.md` to a landed unit (`.harness\landings.jsonl`, `git log build`) or a plan row; add a row for each gap. Delegate the reading to Sonnet `lean-read` helpers (for example split DEFINITION.md by section across 3-4 helpers, plus one on DEMO-VIDEO-FLOW.md), each writing a fixed table `id | text (short) | covered by unit/row | gap?` under `.harness\units\P45c-map-*.md`; put the merged map (or its path plus the gap list) into the plan.
3. Reconcile two figures: `md-face-litert` is 7 / 11 M in plan §10 (around line 318) but 4 / 10 M in its row; `md-x-size` is 1.4 / 2.6 M in §10 (around line 317) but 4 / 10 M in its row. Make the plan and the rows agree (the row's basis decides; say which).
4. Run `kit-unit start` in a scratch copy on every new row, as `.harness\P45b-STATE.md` and plan §15 describe (scratch git repo with a copy of `.harness\build-plan` and `kit.json` with its own `copies_dir`), and the row reader; delete the scratch afterwards.

**Return:** one closing message under 2 K tokens: outcome in the first 400 characters, then the rows added (id, needs, limit), the gaps found and the path; then the six phase-close answers (ORCHESTRATION §7).
