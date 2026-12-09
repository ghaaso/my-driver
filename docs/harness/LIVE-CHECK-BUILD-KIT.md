# Live check of the harness, the build kit and the Rust skills

Run 2026-12-05 about 17:23-17:35 (+05:00), kind run (judged), Sonnet medium. Session b36c13ea. Nothing committed; no file edited except this one; `.claude\settings.json` not written (SHA-256 `E9F4D426...ACBD12`). Created nothing else (the one probe helper wrote no file).

**Overall: READY**, with three caveats (none blocks coding): the toolchain is complete but the build work folder outside OneDrive (`C:\my-driver-work\` on the original PC; a teammate picks their own, outside OneDrive) did not exist yet at the time of this check; no `build` branch yet; count-gate, creep-gate, unit-gate and floor-gate were shown firing/passing but not shown refusing (nothing harmless provokes them; see B).

## A. Merge note §9 (items 1, 2, 3, 6, 7)

| Item | Result | Evidence |
|---|---|---|
| 1 fanout-gate, no meter | PASS | Call: `Agent` (lean-run, sonnet, "run: gate probe") with no earlier `get_usage`. Refused: `fanout gate: read the meter (get_usage) in a message before this start, then start in a later message (rule 5, r57-0615).` Then `get_usage` in its own message, next message start: passed (probe helper below ran and returned `ok`). A second start after that wave, with no fresh reading, was refused: `fanout gate: the last meter reading came before the previous wave of starts: read it again before this wave (rule 5).` |
| 2 fanout-gate, basis | PASS | basis `archive\docs\harness\PARALLEL-AUDIT.md`: refused `fanout gate (r57-0038, r57-0617): the limit in the prompt cites no record for its expected figure; ...`. basis `r57-9999`: refused `fanout gate (r57-0038): r57-9999 cited in the prompt is not in .harness/journal; cite an existing record.` basis `r58-0104` (`token limit 0.5 M (expected about 0.2 M, basis r58-0104)`): passed, helper returned `ok`. "Same message as the reading is refused" not separately run (case 1 already shows a read-then-start-in-the-same-wave is covered by the "earlier message" rule). |
| 3 unit-gate dormant | PASS | `.harness\BUILD-STATE.md` and `.harness\build-plan\` both absent (Test-Path False, False). Unrelated helper start passed, PowerShell calls passed, and the Write of this file passed. Direct run: `'{...Bash echo hi...}' \| node .claude\hooks\unit-gate.mjs` exit 0, no output. |
| 6 lean-build | PASS | `Agent` subagent_type `lean-build`, model `sonnet`, description `build: gate probe pass`: tier hook passed it; helper replied `ok`. First-call size: 34,761 tokens, 1 tool use, 9.8 s (task notification). |
| 7 tests green / logs appear | PASS with a note | I did not re-run the five test files (per brief). After the first calls: `.claude\logs\fanout-gate.jsonl` (1,661 bytes, 17:24) and `.claude\logs\builds-last-good.json` (1,408 bytes, 17:23) exist. `unit-gate.jsonl` does **not** exist: `unit-gate.mjs:534` is its only `append` and it runs only when a unit start is allowed, so a dormant gate writes no log. The merge note's expectation that it appears after the first calls is inaccurate; the gate itself is fine (item 3). Floor-gate logs to `.claude\logs\floor-gate\log.jsonl`, also absent while dormant. |

## B. Hooks wired in `.claude\settings.json` (9 distinct files)

All nine files exist in `.claude\hooks\`. Settings carries them as: PreToolUse `*`: read-gate, window-ceiling, tier-hook; `Agent|Task|SendMessage`: count-gate; `Agent|Task`: creep-gate, fanout-gate; `Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell`: unit-gate; SessionStart `*` and PostToolUse `Write|Edit`: handover-feed; PostToolUse `Agent|Task`: unit-gate; Stop: floor-gate.

| Hook | File | Fires live | Evidence |
|---|---|---|---|
| read-gate | yes | PASS, shown refusing | `ORCHESTRATION.md` changed during the run (354 -> 356 lines); `Grep`/`Read` refused: `read gate: before any other work, read this document in full: ...ORCHESTRATION.md (356 lines; not yet read: lines 356). ...` Reading the rest reopened it. Also refused my first call at start (354 lines). Log `read-gate.jsonl` 17:24:01. |
| window-ceiling | yes | PASS (log) | `window-ceiling.jsonl` grew 1,144,506 -> 1,149,046 bytes during the run (17:23:33 -> 17:24:08). Refusal not provoked (needs a context past the ceiling; this session ~100 K of 1 M). |
| tier-hook | yes | PASS, shown refusing | `Agent` description `gate probe no kind`, model opus: `tier hook: start the description with the kind of job and a colon, for example "extract: ...". Kinds and their models: orchestrate: opus; ... large-context: fable.` Logged in `tier-hook.jsonl` (decision deny). Allows `run:`/`build:` with sonnet (probes above). |
| count-gate | yes | PASS (log), refusal not shown | `count-gate.jsonl` lines `"ev":"allow",... "n":1,"limit":20` at the probe starts. A refusal needs 20 live helpers: not provoked. |
| creep-gate | yes | PASS (fires), refusal not shown | Added context on every `Agent` call: `creep gate: 1 helpers started in this session, 0 of them reviews; ...`. `creep-gate.jsonl` `"decision":"allow","why":"not a review"`. A refusal needs a second review of the same deliverable: not provoked. |
| fanout-gate | yes | PASS, shown refusing | see A1, A2 (5 refusals, 1 pass). `fanout-gate.jsonl` has `"decision":"deny"` / `"allow"` lines. |
| unit-gate | yes | PASS dormant | Passed on Agent, PowerShell, Write; direct run exit 0. By design it refuses nothing without `BUILD-STATE.md` + `build-plan\`; refusal behaviour (U1-U6) is covered by its tests (32/32, not re-run) and was not made live here (merge note §9 item 4 is out of scope). No log while dormant. |
| handover-feed | yes | PASS | SessionStart injected the orchestrator hand-over into this session (the "Hand-over file ... SHA-256 f923e08d..." text); `handover-feed.jsonl` 17:23:20 `"armed-write"... "identified":true`, plus a `skip` line for another session. Not a refusing hook. |
| floor-gate | yes | NOT RUN live | Stop hook; no refusal possible while dormant, and no stop has occurred yet before this file was written. Direct run `'{"hook_event_name":"Stop",...}' \| node .claude\hooks\floor-gate.mjs`: exit 0, no output, no log. Whether it fires live on this session's closing turn is not observed; settings wiring is present (`"timeout": 30`). |

## C. Rust skills (`.claude\skills\`)

| Skill | SKILL.md exists | `disable-model-invocation: true` | Read returns content |
|---|---|---|---|
| rust-ownership | yes | `disable-model-invocation: true` (line 4) | yes (frontmatter + provenance, lines 1-8 read) |
| rust-error-handling | yes | yes (line 4) | yes |
| rust-async-concurrency | yes | yes (line 4) | yes |
| rust-type-design | yes | yes (line 4) | yes |
| rust-unsafe-ffi | yes | yes (line 4) | yes |
| rust-security-audit | yes | yes (line 4) | yes |

Verdict C: PASS (6/6). `skillListingMaxDescChars` is set to `1` in `.claude\settings.json` line 53 (project settings). Not in `.claude\settings.local.json` (file does not exist); the user-level Claude settings file of the original PC was not checked beyond the project (search returned nothing). A teammate gets the setting from the project settings.

## D. Toolchain (read-only)

| Command | Output |
|---|---|
| `rustc --version` | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| `cargo --version` | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| `cargo clippy --version` | `clippy 0.1.100 (0ef1bc3860 2026-11-09)` |
| `rustup show` | host `x86_64-pc-windows-msvc`; toolchain `1.100.0-x86_64-pc-windows-msvc (active, default)`; targets `wasm32-unknown-unknown`, `x86_64-pc-windows-msvc` |
| `node --version` | `v24.22.1` |
| `git --version` | `git version 2.56.0.windows.4` |
| build work folder (`C:\my-driver-work\` on the original PC) | **did not exist** (Test-Path False) |

Missing: only the build work folder (kit-unit copies and target folders need it; the orchestrator creates it before the first build wave). Nothing installed or downloaded.

## E. Git

`git branch --show-current` -> `main`. `git branch --list build` -> empty; `git branch -a` -> only `* main`. No `build` branch (not created, per brief).

## Not covered (by brief or nothing harmless to provoke)

Merge note §9 items 4 and 5 (no Rust code yet). Refusals of count-gate, creep-gate, window-ceiling, unit-gate (U1-U6) and floor-gate were not made live; their tests passed at placement. Remaining risk before the first build wave: create the build work folder, the `build` branch, `BUILD-STATE.md` and `build-plan\` rows, then run item 4.
