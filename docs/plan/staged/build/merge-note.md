# Merge note: staged build files (for the orchestrator)

Written 2026-12-05 by a build helper from P09's decision record (`docs\plan\work\P09\decision-record.md`: P9-1, P9-12, P9-13) and `docs\plan\staged\build-kit\merge-note.md` sections 6 and 8. No decision changed. Nothing here is placed; nothing was created in `.harness\` or `.claude\`.

## 1. Files and where each goes

| Staged file (under `docs\plan\staged\build\`) | Placed at | Hash (SHA-256) | When |
|---|---|---|---|
| `builds.json` | `.claude\hooks\builds.json` (replaces the file) | `0a1e386e7de20d6ab1dbfee4c07edd8b03bdfdbf0c37c8890538d23681900be7` | Any time before the build starts; harmless earlier (the gates stay dormant until `.harness\BUILD-STATE.md` and `.harness\build-plan\` exist). Place it first. |
| `WIDTHS.md` | `.harness\WIDTHS.md` | `e2bf0af0bffa04b10d636de3bd56e9d8ca28e90a487a1373c23c5bcd49148bad` | Only when the build starts: count-gate reads it at once (8 build units at a time, 2 server units; it would also cap any helper whose description matches `build*: Rust md-*`). |
| `BUILD-STATE.md` | `.harness\BUILD-STATE.md` | `f90109b42c400a398e9bdf7980efa1167a0598ce11821fff1fae224f014b4749` (before edits) | Only when the build starts, and last: unit-gate and floor-gate act on the session it names the moment it exists and `.harness\build-plan\` exists. |

(Hashes updated 2026-12-05 after the PC-fact cleanup (P40 helper H3): only `WIDTHS.md` changed, so only its hash changed; `builds.json` and `BUILD-STATE.md` are byte-identical to before. The hashes are of the staged files as written; `BUILD-STATE.md` is edited at placement, so its placed hash differs; record the placed hash.)

(2026-12-06, branch `mac-port`: `WIDTHS.md` changed again for macOS: the queue program path `.harness/bin/kit-queue`, target folders and disk floor under `~/my-driver-work`; only its hash changed.)

## 2. builds.json

Differs from the live `.claude\hooks\builds.json` (hash `834f85c8...16e0`, byte-identical to the build-kit staged copy) in exactly two places: `"code": ["{copies}", "crates"]` (P9-1) and the `//` note, which now says `crates` was added. Every other key is kept (`name`, `state`, `prefix`, `rows`, `word`, `project`, `handback`). It parses as JSON. This is a hook data file under `.claude\`, so it is placed by the orchestrator (C3), not by a session. Effect (build-kit merge note section 6, U2): a helper that is not a unit, of a writing kind, whose prompt names `crates` is refused. Note that `crates` is matched as a name in a prompt, so after placement a non-unit helper's prompt that mentions `crates` (for example a reader brief citing `crates\md-core`) is refused when its kind writes; reader kinds are not affected. After placing, run `node --test .claude\hooks\build-kit.test.mjs` (build-kit merge note section 7: the shipped file is checked by its case 1) and expect 8 passed.

## 3. BUILD-STATE.md at placement

1. Read the first lines: replace `<coordinator-8-hex>` with the first 8 characters of the build coordinator's session id (a Sonnet session, kind `orchestrate`-form state; the coordinator is not the orchestrator, per P9-12 and the build-kit note section 6 on which session to name).
2. Delete the header block above the `Session` line.
3. The `Cap 350 M tokens` line is the P9-13 proposal; change it if the user sets another number. fanout-gate takes the newest top-level `.harness\*.md` naming the caller's session and its `Cap` line, so the coordinator's file is the one it reads.
4. The `Hold` line holds the four android and operations rows (`md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load`); the reason has a number (4 rows) as floor-gate requires. Remove or edit it only on the user's install OK (download item D3).
5. The `.harness\build-plan\md-*.json` rows (another helper's deliverable) must exist before placement; both gates need the folder and the file.

## 4. Order at build start

1. Confirm the 47 rows exist in `.harness\build-plan\` and `docs\plan\BUILD-PLAN.md`, `MODULE-MAP.md` are written.
2. Place `builds.json`; run `build-kit.test.mjs`.
3. Place `WIDTHS.md`.
4. Place `BUILD-STATE.md` with the coordinator's id (last).
5. Start the coordinator as a fresh session after placement (hooks bind from the next message and a new session after wiring, ORCHESTRATION section 10).
6. The user's OK for download item D1 (one `cargo generate-lockfile` and `cargo fetch`) comes before `md-skeleton` lands.

## 5. Open points for the orchestrator

- `WIDTHS.md` pattern `build*: Rust md-*` also matches `build-invariant: Rust md-*` (contract units); that is intended. The server pattern `*: Rust md-server*` overlaps it, so a server unit counts toward both widths.
- The cargo queue rule, the target-folder deletion and the 40 GB free-space hold are written rules for the coordinator, not hooks (ENFORCEMENT-MATRIX row for section 4.4 stays "written rule"). The `kit.json` `queue_slots` 4 covers only the landing check.
- Width 8 and the disk number come from P9-12 (8 x about 5 GB = about 40 GB of targets at once; the free space is measured on the build machine, never assumed); target size is not measured for this workspace, so the coordinator reports it after wave 3 starts.
- If the user lowers the cap or the stop line, edit the `Cap` and `Meter line` lines of `BUILD-STATE.md` at placement.

DONE 2026-12-05 20:44:04 PST
